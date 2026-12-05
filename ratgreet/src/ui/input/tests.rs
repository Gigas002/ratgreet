use ratatui::crossterm::event::{KeyCode as TermKeyCode, KeyEvent, KeyModifiers};

use super::*;

#[test]
fn keys_keep_their_code() {
    let plain = |code| to_key(KeyEvent::new(code, KeyModifiers::NONE)).code;
    assert_eq!(plain(TermKeyCode::Char('é')), KeyCode::Char('é'));
    assert_eq!(plain(TermKeyCode::Enter), KeyCode::Enter);
    assert_eq!(plain(TermKeyCode::Esc), KeyCode::Esc);
    assert_eq!(plain(TermKeyCode::Tab), KeyCode::Tab);
    assert_eq!(plain(TermKeyCode::Backspace), KeyCode::Backspace);
    assert_eq!(plain(TermKeyCode::Delete), KeyCode::Delete);
    assert_eq!(plain(TermKeyCode::Left), KeyCode::Left);
    assert_eq!(plain(TermKeyCode::Right), KeyCode::Right);
    assert_eq!(plain(TermKeyCode::Up), KeyCode::Up);
    assert_eq!(plain(TermKeyCode::Down), KeyCode::Down);
    assert_eq!(plain(TermKeyCode::F(12)), KeyCode::F(12));
    assert_eq!(plain(TermKeyCode::Home), KeyCode::Other);
}

#[test]
fn modifiers_are_kept_exactly() {
    let key = to_key(KeyEvent::new(
        TermKeyCode::Char('u'),
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    ));
    assert_eq!(key.modifiers, Modifiers::CONTROL.union(Modifiers::SHIFT));
    let key = to_key(KeyEvent::new(TermKeyCode::Char('u'), KeyModifiers::CONTROL));
    assert_eq!(key.modifiers, Modifiers::CONTROL);
    let all = KeyModifiers::ALT | KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META;
    let key = to_key(KeyEvent::new(TermKeyCode::Up, all));
    let ours = Modifiers::ALT
        .union(Modifiers::SUPER)
        .union(Modifiers::HYPER)
        .union(Modifiers::META);
    assert_eq!(key.modifiers, ours);
}
