use ratatui::{Terminal, backend::TestBackend};
use ratgreet_core::{Mode, event::Event, greeter::AuthStatus};
use ratgreet_tui_ui::tokens::palette::Palette;
use tokio::sync::mpsc;

use super::*;
use crate::screens::greeter::Options;
use crate::testing::{FakeConsole, clock, greeter};

fn text(terminal: &Terminal<TestBackend>) -> String {
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect()
}

#[test]
fn draw_reads_the_time_and_caps_lock_from_its_ports() {
    let options = Options {
        show_time: true,
        time_format: Some("%H:%M".into()),
        ..Options::default()
    };
    let console = FakeConsole {
        caps_lock: true,
        ..FakeConsole::default()
    };
    let mut terminal = Terminal::new(TestBackend::new(80, 25)).unwrap();

    draw(
        &mut terminal,
        &greeter(Mode::Username, false),
        &options,
        &Palette::default(),
        &clock(),
        &console,
    )
    .unwrap();

    let text = text(&terminal);
    assert!(text[..80].contains("21:03"), "{text}");
    assert!(text.trim_end().ends_with("CAPS LOCK"), "{text}");
}

#[tokio::test]
async fn the_loop_draws_on_a_redraw_and_ends_on_an_exit() {
    let (events, inbox) = mpsc::channel(10);
    let mut terminal = Terminal::new(TestBackend::new(80, 25)).unwrap();
    let mut console = FakeConsole::default();
    let clock = clock();
    events.send(Event::Render).await.unwrap();
    events.send(Event::Exit(AuthStatus::Success)).await.unwrap();

    let ports = Ports {
        inbox,
        terminal: &mut terminal,
        clock: &clock,
        console: &mut console,
    };
    let result = run(
        greeter(Mode::Username, false),
        &Options::default(),
        &Palette::default(),
        ports,
    )
    .await;

    let status = result.expect_err("an exit ends the loop with its status");
    assert!(matches!(
        status.downcast_ref::<AuthStatus>(),
        Some(AuthStatus::Success)
    ));
    assert!(text(&terminal).contains("Username: grace"));
    assert_eq!(
        console.calls,
        ["clear_screen", "leave_alternate_screen", "disable_raw_mode"]
    );
}
