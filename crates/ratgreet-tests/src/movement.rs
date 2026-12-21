use libgreetd_stub::SessionOptions;
use ratgreet_core::key::{KeyCode, Modifiers};

use super::common::IntegrationRunner;

#[tokio::test]
async fn keyboard_movement() {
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
            for char in "apognu".chars() {
                runner.send_key(KeyCode::Char(char)).await;
            }
            runner.expect_on_screen("Username: apognu").await;

            runner.send_key(KeyCode::Left).await;
            runner.send_key(KeyCode::Char('l')).await;
            runner.send_key(KeyCode::Right).await;
            runner.send_key(KeyCode::Char('r')).await;
            runner
                .send_modified_key(KeyCode::Char('a'), Modifiers::CONTROL)
                .await;
            runner.send_key(KeyCode::Char('a')).await;
            runner
                .send_modified_key(KeyCode::Char('e'), Modifiers::CONTROL)
                .await;
            runner.send_key(KeyCode::Char('e')).await;
            runner.expect_on_screen("Username: aapognlure").await;

            runner.send_key(KeyCode::Left).await;
            runner
                .send_modified_key(KeyCode::Char('u'), Modifiers::CONTROL)
                .await;
            runner.expect_on_screen("Username:      ").await;
        }
    });

    runner.join_until_end(events).await;
}
