use ratatui::{Terminal, backend::TestBackend};

use super::*;
use crate::screens::greeter::view_model::ActionVm;

fn bar(caps_lock: bool) -> String {
    let vm = StatusVm {
        actions: vec![
            ActionVm {
                key: "ESC".into(),
                label: "Reset".into(),
                open: false,
            },
            ActionVm {
                key: "F3".into(),
                label: "Choose session".into(),
                open: true,
            },
        ],
        caps_lock,
    };
    let mut terminal = Terminal::new(TestBackend::new(60, 1)).unwrap();
    terminal
        .draw(|f| render(f, f.area(), &vm, 0, &Palette::default()))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect()
}

#[test]
fn the_actions_are_on_the_left() {
    assert!(
        bar(false).starts_with("ESC Reset F3 Choose session"),
        "{}",
        bar(false)
    );
}

#[test]
fn caps_lock_shows_on_the_right_when_on() {
    assert!(!bar(false).contains("CAPS LOCK"));
    assert!(bar(true).trim_end().ends_with("CAPS LOCK"), "{}", bar(true));
}
