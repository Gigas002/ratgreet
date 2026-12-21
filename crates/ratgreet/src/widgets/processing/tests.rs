use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn the_text_is_centered_in_the_panel() {
    let layout = PanelLayout {
        width: 30,
        container_padding: 2,
        prompt_padding: 1,
    };
    let mut terminal = Terminal::new(TestBackend::new(40, 9)).unwrap();
    terminal
        .draw(|f| render(f, "Please wait...", &layout, &Palette::default()))
        .unwrap();

    let buffer = terminal.backend().buffer();
    let row: String = (0..40).map(|x| buffer[(x, 4)].symbol()).collect();
    assert_eq!(row.trim_matches(|c| c == ' ' || c == '│'), "Please wait...");
}
