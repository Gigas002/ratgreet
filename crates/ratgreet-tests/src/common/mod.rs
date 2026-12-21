mod backend;
mod output;

use std::{
    panic,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use libgreetd_stub::SessionOptions;
use ratatui::buffer::Buffer;
use ratgreet_core::key::{Key, KeyCode, Modifiers};
use tempfile::NamedTempFile;
use tokio::{
    sync::{
        RwLock,
        mpsc::{Receiver, Sender},
    },
    task::{JoinError, JoinHandle},
};

use ratatui::Terminal;
use ratgreet::{
    app::init_greeter,
    screens::greeter::Options,
    settings::{CliOverrides, Settings},
    ui::{self, Console, Ports},
};
use ratgreet_core::{
    clock::SystemClock, event::Event, greeter::Greeter, model::sessions::SessionSource,
};

/// A console with caps lock off whose modes change nothing.
struct FakeConsole;

impl Console for FakeConsole {
    fn caps_lock(&self) -> bool {
        false
    }

    fn clear_screen(&mut self) {}

    fn leave_alternate_screen(&mut self) -> std::io::Result<()> {
        Ok(())
    }

    fn disable_raw_mode(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

pub(super) use self::{
    backend::{TestBackend, output},
    output::*,
};

pub(super) struct IntegrationRunner(Arc<RwLock<_IntegrationRunner>>);

struct _IntegrationRunner {
    server: Option<JoinHandle<()>>,
    client: Option<JoinHandle<()>>,

    pub buffer: Arc<Mutex<Buffer>>,
    pub sender: Sender<Event>,
    pub tick: Receiver<bool>,
}

impl Clone for IntegrationRunner {
    fn clone(&self) -> Self {
        IntegrationRunner(Arc::clone(&self.0))
    }
}

impl IntegrationRunner {
    pub async fn new(opts: SessionOptions, builder: Option<fn(&mut Greeter)>) -> IntegrationRunner {
        Self::new_with_config(opts, builder, None, None, (200, 40)).await
    }

    pub async fn new_with_size(
        opts: SessionOptions,
        builder: Option<fn(&mut Greeter)>,
        size: (u16, u16),
    ) -> IntegrationRunner {
        Self::new_with_config(opts, builder, None, None, size).await
    }

    pub async fn new_with_config(
        opts: SessionOptions,
        builder: Option<fn(&mut Greeter)>,
        config: Option<PathBuf>,
        theme: Option<PathBuf>,
        size: (u16, u16),
    ) -> IntegrationRunner {
        let socket = NamedTempFile::new().unwrap().into_temp_path().to_path_buf();

        let (backend, buffer, tick) = TestBackend::new(size.0, size.1);
        let (sender, inbox) = tokio::sync::mpsc::channel(10);

        // The key reader's redraw, every frame; the keys come from the tests.
        tokio::task::spawn({
            let sender = sender.clone();

            async move {
                let mut frames = tokio::time::interval(Duration::from_secs_f64(1.0 / 2.0));
                loop {
                    frames.tick().await;
                    if sender.send(Event::Render).await.is_err() {
                        return;
                    }
                }
            }
        });

        let server = tokio::task::spawn({
            let socket = socket.clone();

            async move {
                libgreetd_stub::start(&socket, &opts).await;
            }
        });

        // Missing files rather than `None`, so the host's /etc/ratgreet and
        // ~/.config/ratgreet files never reach a test.
        let missing = |name: &str| PathBuf::from("/nonexistent/ratgreet").join(name);
        let settings = Settings::load(&CliOverrides {
            config: Some(config.unwrap_or_else(|| missing("config.toml"))),
            theme: Some(theme.unwrap_or_else(|| missing("theme.toml"))),
            ..CliOverrides::default()
        })
        .expect("integration config must load");
        let palette = settings.palette.clone();
        let options = Options::from_settings(&settings);
        let events = sender.clone();

        let client = tokio::task::spawn(async move {
            let mut greeter = init_greeter(events.clone(), &settings, None)
                .await
                .expect("greeter starts");
            greeter.session_source = SessionSource::Command("uname".to_string());

            if let Some(builder) = builder {
                builder(&mut greeter);
            }

            greeter.logfile = "/tmp/ratgreet.log".to_string();
            greeter.socket = socket.to_str().unwrap().to_string();
            greeter.events = Some(events);
            greeter.connect().await.expect("greetd stub listens");

            let mut terminal = Terminal::new(backend).expect("the test terminal");
            let clock = SystemClock;
            let ports = Ports {
                inbox,
                terminal: &mut terminal,
                clock: &clock,
                console: &mut FakeConsole,
            };
            let _ = ui::run(greeter, &options, &palette, ports).await;
        });

        IntegrationRunner(Arc::new(RwLock::new(_IntegrationRunner {
            server: Some(server),
            client: Some(client),
            buffer,
            sender,
            tick,
        })))
    }

    pub async fn join_until_client_exit(&mut self, mut events: JoinHandle<()>) {
        let (mut server, mut client) = {
            let mut runner = self.0.write().await;

            (runner.server.take().unwrap(), runner.client.take().unwrap())
        };

        let mut exited = false;

        while !exited {
            tokio::select! {
              _ = tokio::time::sleep(Duration::from_secs(5)) => break,
              _ = (&mut server) => {}
              _ = (&mut client) => { exited = true; },
              ret = (&mut events), if !events.is_finished() => rethrow(ret),
            }
        }

        assert!(exited, "ratgreet did not exit");
    }

    pub async fn join_until_end(&mut self, events: JoinHandle<()>) {
        let (server, client) = {
            let mut runner = self.0.write().await;

            (runner.server.take().unwrap(), runner.client.take().unwrap())
        };

        tokio::select! {
          _ = tokio::time::sleep(Duration::from_secs(5)) => panic!("the test's keys and checks did not finish in 5 seconds"),
          _ = server => {}
          _ = client => {},
          ret = events => rethrow(ret),
        }
    }

    #[allow(unused)]
    pub async fn wait_until_buffer_contains(&mut self, needle: &str) {
        loop {
            if output(&self.0.read().await.buffer).contains(needle) {
                return;
            }

            self.wait_for_render().await;
        }
    }

    /// Waits until `needle` is on screen; panics with the screen if it isn't within a
    /// few frames. The loop handles keys and greetd's answers between redraws, so the
    /// next frame may not show them yet.
    #[allow(unused)]
    pub async fn expect_on_screen(&mut self, needle: &str) {
        for _ in 0..FRAMES {
            if output(&self.0.read().await.buffer).contains(needle) {
                return;
            }

            self.wait_for_render().await;
        }

        let screen = output(&self.0.read().await.buffer);
        assert!(
            screen.contains(needle),
            "{needle:?} is not on screen:\n{screen}"
        );
    }

    #[allow(unused, unused_must_use)]
    pub async fn send_key(&self, key: KeyCode) {
        self.0
            .write()
            .await
            .sender
            .send(Event::Key(Key::new(key)))
            .await;
    }

    #[allow(unused, unused_must_use)]
    pub async fn send_modified_key(&self, key: KeyCode, modifiers: Modifiers) {
        self.0
            .write()
            .await
            .sender
            .send(Event::Key(Key::with(key, modifiers)))
            .await;
    }

    #[allow(unused, unused_must_use)]
    pub async fn send_text(&self, text: &str) {
        for char in text.chars() {
            self.0
                .write()
                .await
                .sender
                .send(Event::Key(Key::new(KeyCode::Char(char))))
                .await;
        }

        self.0
            .write()
            .await
            .sender
            .send(Event::Key(Key::new(KeyCode::Enter)))
            .await;
    }

    #[allow(unused)]
    pub async fn wait_for_render(&mut self) {
        self.0.write().await.tick.recv().await;
    }

    pub async fn output(&self) -> Output {
        Output(output(&self.0.read().await.buffer))
    }
}

/// How many frames [`IntegrationRunner::expect_on_screen`] waits: about 3 seconds at the
/// redraw rate, within the 5 seconds a test runs.
const FRAMES: usize = 6;

fn rethrow(result: Result<(), JoinError>) {
    if let Err(err) = result
        && let Ok(panick) = err.try_into_panic()
    {
        panic::resume_unwind(panick);
    }
}
