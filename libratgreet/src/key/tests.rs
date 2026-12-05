use super::*;

#[test]
fn modifiers_combine_and_match_exactly() {
    let ctrl_shift = Modifiers::CONTROL.union(Modifiers::SHIFT);
    assert!(ctrl_shift.contains(Modifiers::CONTROL));
    assert!(ctrl_shift.contains(Modifiers::SHIFT));
    assert!(!ctrl_shift.contains(Modifiers::ALT));
    assert_ne!(ctrl_shift, Modifiers::CONTROL);
    assert!(Modifiers::CONTROL.contains(Modifiers::NONE));
}

#[test]
fn a_new_key_holds_no_modifier() {
    assert_eq!(Key::new(KeyCode::Enter).modifiers, Modifiers::NONE);
    assert_eq!(
        Key::with(KeyCode::Char('u'), Modifiers::CONTROL),
        Key {
            code: KeyCode::Char('u'),
            modifiers: Modifiers::CONTROL
        }
    );
}
