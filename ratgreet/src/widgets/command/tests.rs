use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn the_editor_shows_the_command_and_puts_the_cursor_in_it() {
    let vm = CommandVm {
        title: "Change session command".into(),
        label: "New command:".into(),
        value: "sway".into(),
        cursor: 2,
    };
    let layout = PanelLayout {
        width: 40,
        container_padding: 2,
        prompt_padding: 1,
    };
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    let mut cursor = (0, 0);
    terminal
        .draw(|f| cursor = render(f, &vm, &layout, &Palette::default()))
        .unwrap();

    let text: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(text.contains("Change session command"), "{text}");
    assert!(text.contains("New command: sway"), "{text}");
    // Centered 40 wide in 80: x 20; padding 2; label 12 and a space; 2 in; 1-based.
    assert_eq!(cursor, (2 + 22 + 12 + 2, 9 + 2 + 1));
}
