//! The login panel: the host in its title, the greeting, the user name, and greetd's
//! prompt with the answer; a message under it.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::Span,
    widgets::Paragraph,
};
use ratgreet_tui_ui::{
    atoms,
    molecules::panel::panel,
    tokens::palette::{Palette, Role},
};

use super::{bounds, greeting, input_width, message};
use crate::screens::greeter::view_model::{AnswerLabel, LoginCursor, LoginVm, PanelLayout, Stage};

#[cfg(test)]
mod tests;

const GREETING_INDEX: usize = 0;
const USERNAME_INDEX: usize = 1;
const ANSWER_INDEX: usize = 3;

/// The panel's height, without the message under it.
pub fn height(vm: &LoginVm, layout: &PanelLayout) -> u16 {
    let (_, greeting_height) = greeting(vm.greeting.as_deref(), layout.width, 1, 0);
    let padding = layout.container_padding;
    let rows = match vm.stage {
        Stage::Username | Stage::Action | Stage::Answer { prompt: false } => (2 * padding) + 1,
        Stage::Answer { prompt: true } => (2 * padding) + layout.prompt_padding + 2,
    };
    rows + greeting_height
}

/// Draws the panel centered in `f`; where the cursor goes (1-based).
pub fn render(f: &mut Frame, vm: &LoginVm, layout: &PanelLayout, palette: &Palette) -> (u16, u16) {
    let size = f.area();
    let (x, y, width, height) = bounds(layout.width, height(vm, layout), size);

    let container_padding = layout.container_padding;
    let prompt_padding = layout.prompt_padding;

    let container = Rect::new(x, y, width, height);
    let frame = Rect::new(
        x + container_padding,
        y + container_padding,
        width.saturating_sub(2 * container_padding),
        height.saturating_sub(2 * container_padding),
    );

    f.render_widget(panel(palette, Some(&vm.title)), container);

    let (message, message_height) = message(
        vm.message.as_deref(),
        palette,
        layout.width,
        container_padding,
        1,
    );
    let (greeting, greeting_height) =
        greeting(vm.greeting.as_deref(), layout.width, container_padding, 0);

    let should_display_answer = matches!(vm.stage, Stage::Answer { .. });

    let constraints = [
        Constraint::Length(greeting_height), // Greeting
        Constraint::Length(1),               // Username
        Constraint::Length(if should_display_answer {
            prompt_padding
        } else {
            0
        }), // Prompt padding
        Constraint::Length(if should_display_answer { 1 } else { 0 }), // Answer
    ];

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints.as_ref())
        .split(frame);
    let cursor = chunks[USERNAME_INDEX];

    if let Some(greeting) = greeting {
        let greeting_label = greeting
            .alignment(vm.align)
            .style(palette.style(Role::Greet));

        f.render_widget(greeting_label, chunks[GREETING_INDEX]);
    }

    let username_label = Paragraph::new(atoms::prompt(palette, Some(vm.username_label.as_str())));
    let username_value =
        Paragraph::new(Span::from(vm.username.as_str())).style(palette.style(Role::Input));

    f.render_widget(username_label, chunks[USERNAME_INDEX]);
    f.render_widget(
        username_value,
        Rect::new(
            1 + chunks[USERNAME_INDEX].x + vm.username_label.chars().count() as u16,
            chunks[USERNAME_INDEX].y,
            input_width(layout.width, width, Some(&vm.username_label)),
            1,
        ),
    );

    if let Some(answer) = &vm.answer {
        let answer_text = match &answer.label {
            AnswerLabel::Wait(text) => atoms::text(palette, text.as_str()),
            AnswerLabel::Prompt(prompt) => atoms::prompt(palette, prompt.as_deref()),
        };
        f.render_widget(Paragraph::new(answer_text), chunks[ANSWER_INDEX]);

        if let Some(value) = &answer.value {
            let answer_value =
                Paragraph::new(Span::from(value.as_str())).style(palette.style(Role::Input));

            f.render_widget(
                answer_value,
                Rect::new(
                    chunks[ANSWER_INDEX].x + answer.prompt_width,
                    chunks[ANSWER_INDEX].y,
                    input_width(layout.width, width, answer.prompt.as_deref()),
                    1,
                ),
            );
        }
    }

    if let Some(message) = message {
        let message = message.alignment(Alignment::Center);

        f.render_widget(message, Rect::new(x, y + height, width, message_height));
    }

    let prompt_width = vm.answer.as_ref().map_or(0, |answer| answer.prompt_width);
    match vm.cursor {
        LoginCursor::Username(offset) => (
            2 + cursor.x + vm.username_label.chars().count() as u16 + offset,
            USERNAME_INDEX as u16 + cursor.y,
        ),
        LoginCursor::Answer(offset) => (
            1 + cursor.x + prompt_width + offset,
            ANSWER_INDEX as u16 + prompt_padding + cursor.y - 1,
        ),
        LoginCursor::None => (1, 1),
    }
}
