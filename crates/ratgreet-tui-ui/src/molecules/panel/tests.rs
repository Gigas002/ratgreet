use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

use super::*;

fn draw(title: Option<&str>) -> Buffer {
    let palette = Palette::new(&[
        (Role::Container, Color::Black),
        (Role::Border, Color::Magenta),
    ]);
    let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 3));
    panel(&palette, title).render(buffer.area, &mut buffer);
    buffer
}

#[test]
fn a_titled_panel_shows_its_title_in_the_border() {
    let buffer = draw(Some("Login"));
    let top: String = (0..12)
        .map(|x| buffer[(x, 0)].symbol().to_string())
        .collect();
    assert_eq!(top, "┌ Login ───┐");
    // The title takes the border's color when none of its own is set.
    assert_eq!(buffer[(2, 0)].fg, Color::Magenta);
    assert_eq!(buffer[(5, 1)].bg, Color::Black);
}

#[test]
fn an_untitled_panel_is_a_plain_border() {
    let buffer = draw(None);
    let top: String = (0..12)
        .map(|x| buffer[(x, 0)].symbol().to_string())
        .collect();
    assert_eq!(top, "┌──────────┐");
    assert_eq!(
        (buffer[(0, 0)].fg, buffer[(0, 0)].bg),
        (Color::Magenta, Color::Black)
    );
}
