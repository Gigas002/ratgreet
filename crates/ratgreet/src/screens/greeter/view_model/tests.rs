use ratgreet_core::Mode;

use super::*;
use crate::testing::{greeter, now};

fn vm(mode: Mode, options: &Options) -> GreeterVm {
    build(&greeter(mode, false), options, &now(), false, "box")
}

#[test]
fn the_time_line_shows_only_when_asked_in_its_format() {
    let mut options = Options::default();
    assert_eq!(vm(Mode::Username, &options).time, None);

    options.show_time = true;
    assert_eq!(
        vm(Mode::Username, &options).time.as_deref(),
        Some("Fri, 04 Dec 2026 - 21:03")
    );

    options.time_format = Some("%H:%M".into());
    assert_eq!(vm(Mode::Username, &options).time.as_deref(), Some("21:03"));
}

#[test]
fn the_status_bar_marks_the_open_panel_and_caps_lock() {
    let options = Options::default();
    let vm = build(
        &greeter(Mode::Sessions, false),
        &options,
        &now(),
        true,
        "box",
    );

    let keys: Vec<_> = vm.status.actions.iter().map(|a| a.key.as_str()).collect();
    assert_eq!(keys, ["ESC", "F2", "F3", "F12", "CMD"]);
    let open: Vec<_> = vm.status.actions.iter().map(|a| a.open).collect();
    assert_eq!(open, [false, false, true, false, false]);
    assert!(vm.status.caps_lock);
}

#[test]
fn each_mode_has_its_panel() {
    let options = Options::default();
    assert!(matches!(
        vm(Mode::Username, &options).panel,
        PanelVm::Login(_)
    ));
    assert!(matches!(
        vm(Mode::Command, &options).panel,
        PanelVm::Command(_)
    ));
    assert!(matches!(vm(Mode::Power, &options).panel, PanelVm::Menu(ref m) if m.selected == 1));
    assert!(matches!(
        vm(Mode::Processing, &options).panel,
        PanelVm::Processing(ref text) if text == "Please wait..."
    ));
}

#[test]
fn a_secret_is_masked_plain_or_hidden() {
    let mut greeter = greeter(Mode::Password, false);
    greeter.asking_for_secret = true;
    let answer = |display| {
        let options = Options {
            secret_display: display,
            ..Options::default()
        };
        match build(&greeter, &options, &now(), false, "box").panel {
            PanelVm::Login(login) => (login.answer.expect("an answer").value, login.cursor),
            other => panic!("{other:?}"),
        }
    };

    assert_eq!(
        answer(SecretDisplay::Masked('*')),
        (Some("******".into()), LoginCursor::Answer(6))
    );
    assert_eq!(
        answer(SecretDisplay::Plain),
        (Some("secret".into()), LoginCursor::Answer(6))
    );
    assert_eq!(
        answer(SecretDisplay::Hidden),
        (None, LoginCursor::Answer(0))
    );
}

#[test]
fn the_cursor_stays_within_the_input() {
    assert_eq!(cursor_in("grace", 0), 5);
    assert_eq!(cursor_in("grace", -2), 3);
    assert_eq!(cursor_in("grace", -9), 0);
    assert_eq!(cursor_in("grace", 4), 5);
}

#[test]
fn the_cursor_hides_in_menus_and_while_greetd_works() {
    let options = Options::default();
    assert!(!vm(Mode::Username, &options).hide_cursor);
    assert!(vm(Mode::Sessions, &options).hide_cursor);
    let mut working = greeter(Mode::Username, false);
    working.working = true;
    assert!(build(&working, &options, &now(), false, "box").hide_cursor);
}

#[test]
fn the_login_title_names_the_host() {
    match vm(Mode::Username, &Options::default()).panel {
        PanelVm::Login(login) => assert_eq!(login.title, "Authenticate into box"),
        other => panic!("{other:?}"),
    }
}
