use ratgreet_core::power::PowerOption;
use tokio::sync::mpsc;

use super::*;
use crate::testing::settings;

#[tokio::test]
async fn the_greeter_takes_the_settings_without_connecting() {
    let (events, _inbox) = mpsc::channel(1);
    let greeter = init_greeter(events, &settings(), None)
        .await
        .expect("no socket, no connection to fail");

    assert!(greeter.stream.is_none());
    assert_eq!(greeter.powers.title, "Power options");
    let actions: Vec<_> = greeter.powers.options.iter().map(|p| p.action).collect();
    assert!(actions == [PowerOption::Shutdown, PowerOption::Reboot]);
    assert_eq!(
        (greeter.kb_command, greeter.kb_sessions, greeter.kb_power),
        (2, 3, 12)
    );
}

#[tokio::test]
async fn a_socket_nobody_listens_on_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir
        .path()
        .join("greetd.sock")
        .to_string_lossy()
        .into_owned();
    let (events, _inbox) = mpsc::channel(1);

    assert!(
        init_greeter(events, &settings(), Some(socket))
            .await
            .is_err()
    );
}
