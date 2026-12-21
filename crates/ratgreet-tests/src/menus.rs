use libgreetd_stub::SessionOptions;
use ratgreet_core::key::{KeyCode, Modifiers};

use ratgreet_core::{
    model::{menu::Menu, power_item::Power, sessions::Session},
    power::PowerOption,
};

use super::common::IntegrationRunner;

#[tokio::test]
async fn menus_labels_default() {
    let opts = SessionOptions {
        username: "apognu".to_string(),
        password: "password".to_string(),
        mfa: false,
    };

    let mut runner = IntegrationRunner::new(opts, None).await;

    let events = tokio::task::spawn({
        let mut runner = runner.clone();

        async move {
            runner.wait_until_buffer_contains("Username:").await;

            assert!(runner.output().await.contains("F2 Change command"));
            assert!(runner.output().await.contains("F3 Choose session"));
            assert!(runner.output().await.contains("F12 Power"));
        }
    });

    runner.join_until_end(events).await;
}

#[tokio::test]
async fn menus_labels_with_custom_bindings() {
    let opts = SessionOptions {
        username: "apognu".to_string(),
        password: "password".to_string(),
        mfa: false,
    };

    let mut runner = IntegrationRunner::new(
        opts,
        Some(|greeter| {
            greeter.kb_command = 11;
            greeter.kb_sessions = 1;
            greeter.kb_power = 6;
        }),
    )
    .await;

    let events = tokio::task::spawn({
        let mut runner = runner.clone();

        async move {
            runner.wait_until_buffer_contains("Username:").await;

            assert!(runner.output().await.contains("F11 Change command"));
            assert!(runner.output().await.contains("F1 Choose session"));
            assert!(runner.output().await.contains("F6 Power"));
        }
    });

    runner.join_until_end(events).await;
}

#[tokio::test]
async fn change_command() {
    let opts = SessionOptions {
        username: "apognu".to_string(),
        password: "password".to_string(),
        mfa: false,
    };

    let mut runner = IntegrationRunner::new(opts, None).await;

    let events = tokio::task::spawn({
        let mut runner = runner.clone();

        async move {
            runner.wait_until_buffer_contains("Username:").await;
            runner.send_key(KeyCode::F(3)).await;
            runner.expect_on_screen("CMD uname").await;

            runner.send_key(KeyCode::F(2)).await;
            runner.expect_on_screen("Change session command").await;
            assert!(runner.output().await.contains("New command: uname"));

            runner
                .send_modified_key(KeyCode::Char('u'), Modifiers::CONTROL)
                .await;
            runner.send_text("mynewcommand").await;
            runner.send_key(KeyCode::Enter).await;
            runner.expect_on_screen("CMD mynewcommand").await;
        }
    });

    runner.join_until_end(events).await;
}

#[tokio::test]
async fn session_menu() {
    let opts = SessionOptions {
        username: "apognu".to_string(),
        password: "password".to_string(),
        mfa: false,
    };

    let mut runner = IntegrationRunner::new(
        opts,
        Some(|greeter| {
            greeter.sessions = Menu::<Session> {
                title: "List of sessions".to_string(),
                options: vec![
                    Session {
                        name: "My Session".to_string(),
                        ..Default::default()
                    },
                    Session {
                        name: "Second Session".to_string(),
                        ..Default::default()
                    },
                ],
                selected: 0,
            };
        }),
    )
    .await;

    let events = tokio::task::spawn({
        let mut runner = runner.clone();

        async move {
            runner.wait_until_buffer_contains("Username:").await;
            runner.send_key(KeyCode::F(3)).await;
            runner.expect_on_screen("List of sessions").await;
            assert!(runner.output().await.contains("My Session"));
            assert!(runner.output().await.contains("Second Session"));

            runner.send_key(KeyCode::Down).await;
            runner.send_key(KeyCode::Down).await;
            runner.send_key(KeyCode::Enter).await;
            runner.expect_on_screen("SESS Second Session").await;

            runner.send_key(KeyCode::F(3)).await;
            runner.wait_for_render().await;
            runner.send_key(KeyCode::Up).await;
            runner.send_key(KeyCode::Up).await;
            runner.send_key(KeyCode::Enter).await;
            runner.expect_on_screen("SESS My Session").await;
        }
    });

    runner.join_until_end(events).await;
}

#[tokio::test]
async fn power_menu() {
    let opts = SessionOptions {
        username: "apognu".to_string(),
        password: "password".to_string(),
        mfa: false,
    };

    let mut runner = IntegrationRunner::new(
        opts,
        Some(|greeter| {
            greeter.powers = Menu::<Power> {
                title: "What to do?".to_string(),
                options: vec![
                    Power {
                        action: PowerOption::Shutdown,
                        label: "Turn it off".to_string(),
                        ..Default::default()
                    },
                    Power {
                        action: PowerOption::Reboot,
                        label: "And back on again".to_string(),
                        ..Default::default()
                    },
                ],
                selected: 0,
            };
        }),
    )
    .await;

    let events = tokio::task::spawn({
        let mut runner = runner.clone();

        async move {
            runner.wait_until_buffer_contains("Username:").await;
            runner.send_key(KeyCode::F(12)).await;
            runner.expect_on_screen("What to do?").await;
            assert!(runner.output().await.contains("Turn it off"));
            assert!(runner.output().await.contains("And back on again"));
        }
    });

    runner.join_until_end(events).await;
}
