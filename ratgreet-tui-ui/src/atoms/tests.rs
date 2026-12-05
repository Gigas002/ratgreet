use ratatui::style::{Color, Style};

use super::*;

fn palette() -> Palette {
    Palette::new(&[
        (Role::Text, Color::White),
        (Role::Prompt, Color::Red),
        (Role::Action, Color::Cyan),
        (Role::Button, Color::LightRed),
    ])
}

#[test]
fn a_key_hint_is_reversed_in_the_keys_color() {
    let span = key_hint(&palette(), "F2");
    assert_eq!(span.content, "F2");
    assert_eq!(
        span.style,
        Style::default()
            .fg(Color::LightRed)
            .add_modifier(Modifier::REVERSED)
    );
}

#[test]
fn an_action_stands_out_while_its_panel_is_open() {
    let closed = action(&palette(), "Power", false);
    assert_eq!(closed.content, " Power");
    assert_eq!(closed.style, Style::default().fg(Color::Cyan));
    let open = action(&palette(), "Power", true);
    assert_eq!(
        open.style,
        Style::default()
            .fg(Color::LightRed)
            .add_modifier(Modifier::REVERSED)
    );
}

#[test]
fn a_prompt_is_bold_and_none_is_empty() {
    let span = prompt(&palette(), Some("Username:"));
    assert_eq!(span.content, "Username:");
    assert_eq!(
        span.style,
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    );
    assert_eq!(prompt(&palette(), None::<&str>), Span::from(""));
}

#[test]
fn text_and_menu_entries_use_the_text_color() {
    assert_eq!(
        text(&palette(), "hi").style,
        Style::default().fg(Color::White)
    );
    assert_eq!(
        menu_entry(&palette(), "sway", false).style,
        Style::default().fg(Color::White)
    );
    assert_eq!(
        menu_entry(&palette(), "sway", true).style,
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::REVERSED)
    );
}
