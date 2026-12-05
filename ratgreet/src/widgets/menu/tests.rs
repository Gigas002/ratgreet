use ratatui::{Terminal, backend::TestBackend, style::Modifier};

use super::*;

#[test]
fn a_menu_lists_its_entries_and_reverses_the_selected_one() {
    let vm = MenuVm {
        title: "Power options".into(),
        entries: vec!["Shut down".into(), "Reboot".into()],
        selected: 1,
    };
    let layout = PanelLayout {
        width: 30,
        container_padding: 2,
        prompt_padding: 1,
    };
    let mut terminal = Terminal::new(TestBackend::new(40, 10)).unwrap();
    terminal
        .draw(|f| render(f, &vm, &layout, &Palette::default()))
        .unwrap();

    let buffer = terminal.backend().buffer();
    let row = |y: u16| -> String { (0..40).map(|x| buffer[(x, y)].symbol()).collect() };
    // 6 rows centered in 10: y 2; entries from y + 2.
    assert!(row(4).contains("Shut down"), "{}", row(4));
    assert!(row(5).contains("Reboot"), "{}", row(5));
    assert!(!buffer[(7, 4)].modifier.contains(Modifier::REVERSED));
    assert!(buffer[(7, 5)].modifier.contains(Modifier::REVERSED));
}
