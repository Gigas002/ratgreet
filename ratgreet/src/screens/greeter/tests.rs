use super::*;

#[test]
fn hidden_secrets_show_no_input() {
    assert!(!SecretDisplay::Hidden.shows_input());
    assert!(SecretDisplay::Plain.shows_input());
    assert!(SecretDisplay::Masked('*').shows_input());
}

#[test]
fn the_container_padding_counts_the_border() {
    let mut settings = crate::testing::settings();
    settings.ui.container_padding = 1;
    settings.ui.width = 50;
    settings.secrets.display = SecretDisplayMode::Masked;
    settings.secrets.mask_char = '#';

    let options = Options::from_settings(&settings);

    assert_eq!(options.container_padding, 2);
    assert_eq!(options.width, 50);
    assert_eq!(options.secret_display, SecretDisplay::Masked('#'));
}

#[test]
fn hidden_and_plain_secrets_resolve() {
    let mut settings = crate::testing::settings();
    settings.secrets.display = SecretDisplayMode::Hidden;
    assert_eq!(
        Options::from_settings(&settings).secret_display,
        SecretDisplay::Hidden
    );
    settings.secrets.display = SecretDisplayMode::Plain;
    assert_eq!(
        Options::from_settings(&settings).secret_display,
        SecretDisplay::Plain
    );
}
