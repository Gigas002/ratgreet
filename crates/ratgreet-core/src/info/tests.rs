use std::collections::HashMap;

use super::{expand_source, load_desktop_file, parse_os_release};
use crate::model::sessions::SessionType;

#[test]
fn parse_os_release_strips_quotes_and_comments() {
    let contents = "NAME=\"CachyOS Linux\"\nPRETTY_NAME=CachyOS\n# a comment\n\nID='cachyos'\n";

    let fields = parse_os_release(contents);

    assert_eq!(
        fields.get("NAME").map(String::as_str),
        Some("CachyOS Linux")
    );
    assert_eq!(
        fields.get("PRETTY_NAME").map(String::as_str),
        Some("CachyOS")
    );
    assert_eq!(fields.get("ID").map(String::as_str), Some("cachyos"));
}

#[test]
fn expand_source_replaces_named_field() {
    let mut fields = HashMap::new();
    fields.insert("PRETTY_NAME".to_string(), "CachyOS".to_string());

    let issue = expand_source("\\S{PRETTY_NAME} \\r (\\l)", &fields);

    assert_eq!(issue, "CachyOS \\r (\\l)");
}

#[test]
fn expand_source_bare_uses_name_field() {
    let mut fields = HashMap::new();
    fields.insert("NAME".to_string(), "CachyOS Linux".to_string());

    let issue = expand_source("\\S \\r", &fields);

    assert_eq!(issue, "CachyOS Linux \\r");
}

#[test]
fn expand_source_bare_falls_back_to_linux_when_missing() {
    let issue = expand_source("\\S \\r", &HashMap::new());

    assert_eq!(issue, "Linux \\r");
}

#[test]
fn expand_source_unknown_field_expands_to_nothing() {
    let issue = expand_source("[\\S{DOES_NOT_EXIST}]", &HashMap::new());

    assert_eq!(issue, "[]");
}

/// Off a console (a file, a pipe, a terminal emulator) there is no caps lock
/// state to read, and nothing fails.
#[test]
fn capslock_off_a_console_is_off() {
    let file = tempfile::tempfile().unwrap();
    assert!(!super::capslock_status_of(&file));
}

fn desktop_file(dir: &tempfile::TempDir, name: &str, contents: &str) -> std::path::PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, contents).unwrap();
    path
}

#[test]
fn load_desktop_file_reads_name_exec_and_desktop_names() {
    let dir = tempfile::tempdir().unwrap();
    let path = desktop_file(
        &dir,
        "hyprland.desktop",
        "[Desktop Entry]\nName=Hyprland\nExec=start-hyprland\nDesktopNames=Hyprland\nType=Application\n",
    );

    let session = load_desktop_file(&path, SessionType::Wayland)
        .unwrap()
        .unwrap();

    assert_eq!(session.slug.as_deref(), Some("hyprland"));
    assert_eq!(session.name, "Hyprland");
    assert_eq!(session.command, "start-hyprland");
    assert_eq!(session.xdg_desktop_names.as_deref(), Some("Hyprland"));
    assert_eq!(session.session_type, SessionType::Wayland);
    assert_eq!(session.path.as_deref(), Some(path.as_path()));
}

#[test]
fn load_desktop_file_skips_hidden_and_no_display() {
    let dir = tempfile::tempdir().unwrap();
    let hidden = desktop_file(
        &dir,
        "a.desktop",
        "[Desktop Entry]\nName=A\nExec=a\nHidden=true\n",
    );
    let no_display = desktop_file(
        &dir,
        "b.desktop",
        "[Desktop Entry]\nName=B\nExec=b\nNoDisplay=true\n",
    );

    assert!(
        load_desktop_file(&hidden, SessionType::X11)
            .unwrap()
            .is_none()
    );
    assert!(
        load_desktop_file(&no_display, SessionType::X11)
            .unwrap()
            .is_none()
    );
}

#[test]
fn load_desktop_file_rejects_missing_section_and_keys() {
    let dir = tempfile::tempdir().unwrap();
    let no_section = desktop_file(&dir, "a.desktop", "[Other]\nName=A\nExec=a\n");
    let no_exec = desktop_file(&dir, "b.desktop", "[Desktop Entry]\nName=B\n");
    let no_name = desktop_file(&dir, "c.desktop", "[Desktop Entry]\nExec=c\n");

    for path in [no_section, no_exec, no_name] {
        assert!(
            load_desktop_file(&path, SessionType::Wayland).is_err(),
            "{}",
            path.display()
        );
    }
}
