use ratatui::prelude::Rect;

use super::*;

#[test]
fn a_panel_is_centered_in_the_screen() {
    // 50 wide; a username panel with one cell of padding and an item: 2·2 + 1 + 1 rows.
    assert_eq!(bounds(50, 6, Rect::new(0, 0, 100, 100)), (25, 47, 50, 6));
}

#[test]
fn a_panel_wider_or_taller_than_the_screen_fills_it() {
    assert_eq!(bounds(120, 6, Rect::new(0, 0, 80, 24)), (0, 9, 80, 6));
    assert_eq!(bounds(40, 30, Rect::new(0, 0, 80, 24)), (20, 0, 40, 24));
}

#[test]
fn an_input_leaves_room_for_its_label_and_the_borders() {
    assert_eq!(input_width(40, 40, Some("Username:")), 26);
    assert_eq!(input_width(40, 30, None), 25);
    assert_eq!(input_width(3, 40, Some("Username:")), 0);
}

#[test]
fn a_greeting_is_as_tall_as_its_lines_and_one() {
    assert_eq!(greeting(Some("Hello World"), 15, 1, 0).1, 2);
    assert_eq!(greeting(Some("Hello World"), 8, 1, 0).1, 3);
    assert_eq!(greeting(None, 8, 1, 7).1, 7);
}

#[test]
fn a_greeting_s_escapes_count_toward_its_width() {
    // Greeting is rendered as plain text; escape sequences count toward width/wrap.
    assert_eq!(greeting(Some("\x1b[31mHello\x1b[0m World"), 15, 1, 0).1, 3);
}

#[test]
fn a_message_is_as_tall_as_its_lines_and_the_padding() {
    let palette = Palette::default();
    assert_eq!(
        message(Some("Authentication failed"), &palette, 80, 2, 1).1,
        3
    );
    assert_eq!(message(None, &palette, 80, 2, 1).1, 1);
}
