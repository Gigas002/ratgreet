use ratatui::layout::Alignment;

use super::*;
use crate::screens::greeter::view_model::AnswerVm;

fn vm(stage: Stage, greeting: Option<&str>) -> LoginVm {
    LoginVm {
        title: "Authenticate into box".into(),
        greeting: greeting.map(Into::into),
        align: Alignment::Center,
        stage,
        username_label: "Username:".into(),
        username: "grace".into(),
        answer: None::<AnswerVm>,
        message: None,
        cursor: LoginCursor::None,
    }
}

const LAYOUT: PanelLayout = PanelLayout {
    width: 80,
    container_padding: 2,
    prompt_padding: 1,
};

#[test]
fn a_username_panel_is_the_padding_and_a_row() {
    assert_eq!(height(&vm(Stage::Username, None), &LAYOUT), 5);
}

#[test]
fn a_greeting_adds_its_lines_and_a_row() {
    assert_eq!(height(&vm(Stage::Username, Some("Hello")), &LAYOUT), 7);
}

#[test]
fn a_prompt_adds_its_padding_and_a_row() {
    assert_eq!(
        height(&vm(Stage::Answer { prompt: true }, Some("Hello")), &LAYOUT),
        9
    );
    let tight = PanelLayout {
        prompt_padding: 0,
        ..LAYOUT
    };
    assert_eq!(
        height(&vm(Stage::Answer { prompt: true }, Some("Hello")), &tight),
        8
    );
}
