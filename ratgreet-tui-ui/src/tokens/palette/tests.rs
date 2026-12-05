use super::*;

#[test]
fn an_empty_palette_keeps_the_terminal_s_colors() {
    let palette = Palette::new(&[]);
    assert_eq!(palette.style(Role::Text), Style::default());
    assert_eq!(palette.style(Role::Container), Style::default());
}

#[test]
fn the_container_colors_the_background_the_rest_the_foreground() {
    let palette = Palette::new(&[(Role::Container, Color::Black), (Role::Text, Color::White)]);
    assert_eq!(
        palette.style(Role::Container),
        Style::default().bg(Color::Black)
    );
    assert_eq!(palette.style(Role::Text), Style::default().fg(Color::White));
}

#[test]
fn unset_roles_take_their_fallback() {
    let palette = Palette::new(&[
        (Role::Text, Color::White),
        (Role::Border, Color::Magenta),
        (Role::Action, Color::Cyan),
    ]);
    assert_eq!(palette.color(Role::Time), Some(Color::White));
    assert_eq!(palette.color(Role::Greet), Some(Color::White));
    assert_eq!(palette.color(Role::Title), Some(Color::Magenta));
    assert_eq!(palette.color(Role::Button), Some(Color::Cyan));
    assert_eq!(palette.color(Role::Prompt), None);
}

#[test]
fn a_set_role_keeps_its_own_color() {
    let palette = Palette::new(&[
        (Role::Text, Color::White),
        (Role::Time, Color::Yellow),
        (Role::Action, Color::Cyan),
        (Role::Button, Color::LightRed),
    ]);
    assert_eq!(palette.color(Role::Time), Some(Color::Yellow));
    assert_eq!(palette.color(Role::Button), Some(Color::LightRed));
}
