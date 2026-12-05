use super::*;

#[test]
fn caps_lock_is_off_off_a_console() {
    // The tests' stdin is no VT, so the ioctl fails and caps lock reads off.
    assert!(!TerminalConsole.caps_lock());
}
