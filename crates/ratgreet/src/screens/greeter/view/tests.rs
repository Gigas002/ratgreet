use ratatui::{Terminal, backend::TestBackend};
use ratgreet_core::Mode;
use ratgreet_tui_ui::tokens::palette::Palette;

use super::*;
use crate::screens::greeter::{Options, view_model};
use crate::testing::{greeter, now};

const MODES: [Mode; 7] = [
    Mode::Username,
    Mode::Password,
    Mode::Action,
    Mode::Command,
    Mode::Sessions,
    Mode::Power,
    Mode::Processing,
];

fn screen(mode: Mode, options: &Options, size: (u16, u16)) -> (String, ratatui::layout::Position) {
    let vm = view_model::build(&greeter(mode, false), options, &now(), false, "box");
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    terminal
        .draw(|f| draw(f, &vm, &Palette::default()))
        .unwrap();
    let text = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    let cursor = terminal.get_cursor_position().unwrap();
    (text, cursor)
}

/// Every screen, at terminal sizes from tiny to large and with theme widths
/// and paddings smaller and larger than the terminal: drawing must never
/// panic, since a panicking greeter leaves nobody able to log in.
#[test]
fn drawing_never_panics() {
    let mut failures = Vec::new();

    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (cols, rows) in [
        (1, 1),
        (5, 3),
        (20, 5),
        (40, 12),
        (80, 25),
        (81, 24),
        (240, 67),
    ] {
        for width in [1, 8, 30, 80, 100, 400] {
            for padding in [0, 2] {
                for text in [false, true] {
                    for mode in MODES {
                        let options = Options {
                            width,
                            window_padding: padding,
                            container_padding: padding + 1,
                            prompt_padding: padding,
                            show_time: true,
                            ..Options::default()
                        };
                        let result = std::panic::catch_unwind(|| {
                            let vm = view_model::build(
                                &greeter(mode, text),
                                &options,
                                &now(),
                                true,
                                "box",
                            );
                            let mut terminal = Terminal::new(TestBackend::new(cols, rows)).unwrap();
                            terminal
                                .draw(|f| draw(f, &vm, &Palette::default()))
                                .unwrap();
                        });
                        if result.is_err() {
                            failures.push(format!(
                                "{cols}x{rows} width={width} padding={padding} text={text} {mode:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    std::panic::set_hook(previous_hook);

    assert!(
        failures.is_empty(),
        "{} draws panicked:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// A theme wider than the terminal (80 columns on a VGA console) used to
/// put the "please wait" box after a login off screen.
#[test]
fn processing_fits_a_narrow_terminal() {
    let options = Options {
        width: 100,
        container_padding: 1,
        prompt_padding: 0,
        ..Options::default()
    };
    let (text, _) = screen(Mode::Processing, &options, (80, 25));
    assert!(text.contains("Please wait..."), "{text}");
}

#[test]
fn the_login_shows_the_user_and_the_cursor_after_it() {
    let (text, cursor) = screen(Mode::Username, &Options::default(), (80, 25));
    assert!(text.contains("Authenticate into box"), "{text}");
    assert!(text.contains("Username: grace"), "{text}");
    // The panel fills the 80 columns: 2 cells of padding, the label and a space, 5 letters.
    assert_eq!((cursor.x, cursor.y), (2 + 10 + 5, 12));
}

#[test]
fn the_time_line_is_at_the_top() {
    let options = Options {
        show_time: true,
        ..Options::default()
    };
    let (text, _) = screen(Mode::Username, &options, (80, 25));
    assert!(text[..80].contains("Fri, 04 Dec 2026 - 21:03"), "{text}");
}
