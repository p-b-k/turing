////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Lambda Term Editor
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, BorderType, Padding, Paragraph},
};

use crate::lambda::{
    term::Term,
    tui::state::{AppState, InputMode}
};

const CURSOR_ARROW: char = '\u{1f449}';

pub fn render_term_window(state: &AppState, frame: &mut Frame, rect: &Rect) {
    // state.log(
    //     LogLevel::Info,
    //     format!(
    //         "rendering term: mode = {:?}, term = {:?}",
    //         state.mode, state.term
    //     ),
    // );
    match &state.mode {
        InputMode::Term(_orig, sofar, index) => {
            let mut pointer = String::new();

            for i in 0..sofar.len() {
                if i == *index {
                    pointer.push(CURSOR_ARROW);
                } else {
                    pointer.push(' ');
                }
            }

            let term_valid = match Term::parse(sofar) {
                Ok(_) => true,
                Err(_) =>  false
            };

            let top_color = if term_valid { Color::LightGreen} else { Color::Red};

            frame.render_widget(
                Paragraph::new(format!("{sofar}\n{pointer}"))
                    .centered()
                    .block(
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
