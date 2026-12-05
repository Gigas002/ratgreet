use super::*;

#[test]
fn known_ids_have_their_text_and_others_echo() {
    assert_eq!(get("username"), "Username:");
    assert_eq!(get("date"), DATE_FORMAT);
    assert_eq!(get("no-such-id"), "no-such-id");
}

#[test]
fn the_login_title_names_the_host() {
    assert_eq!(title_authenticate("box"), "Authenticate into box");
}
