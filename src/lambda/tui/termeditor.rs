////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Lambda Term Editor
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Padding, Paragraph},
};

use crate::lambda::{
    term::Term,
    tui::state::{AppState, InputMode},
};

pub fn render_term_window(state: &AppState, frame: &mut Frame, rect: &Rect) {
    match &state.mode {
        InputMode::Term(_, sofar, index) => {
            let term_valid = match Term::parse(sofar) {
                Ok(_) => true,
                Err(_) => false,
            };

            let top_color = if term_valid {
                Color::LightGreen
            } else {
                Color::Red
            };

            let mut before = String::new();
            let mut cursor = String::new();
            let mut after = String::new();

            // let ch = sofar.chars().nth(*index).unwrap();
            // let (byte_index, ch) = sofar.char_indices().nth(*index).unwrap();
            // let end = byte_index + ch.len_utf8();

            for (char_index, ch) in sofar.chars().enumerate() {
                if char_index == *index {
                    cursor.push(ch);
                } else if char_index < *index {
                    before.push(ch);
                } else {
                    after.push(ch);
                }
            }

            let line = if cursor.len() == 0 {
                Line::from(vec![
                    Span::raw(sofar),
                    Span::styled(
                        " ",
                        Style::new()
                            .fg(state.cfg.term_hl)
                            .bold()
                            .add_modifier(Modifier::SLOW_BLINK)
                            .add_modifier(Modifier::REVERSED),
                    ),
                ])
            } else {
                Line::from(vec![
                    Span::raw(before),
                    Span::styled(
                        cursor,
                        Style::new()
                            .fg(state.cfg.term_hl)
                            .bold()
                            .add_modifier(Modifier::SLOW_BLINK)
                            .add_modifier(Modifier::REVERSED),
                    ),
                    Span::raw(after),
                    Span::raw(" "),
                ])
            };

            frame.render_widget(
                // Paragraph::new(format!("{sofar}")).centered().block(
                Paragraph::new(line).centered().block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(top_color))
                        .padding(Padding::top(0)),
                ),
                *rect,
            )
        }
        _ => match &state.term {
            Option::None => frame.render_widget(
                Paragraph::new("")
                    .centered()
                    .block(Block::default().padding(Padding::top(1))),
                *rect,
            ),
            Option::Some(term) => frame.render_widget(
                Paragraph::new(format!("{term}"))
                    .centered()
                    .block(Block::default().padding(Padding::top(1))),
                *rect,
            ),
        },
    }
}
