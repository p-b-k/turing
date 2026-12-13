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
    term::{LAMBDA_CHAR, Term},
    tui::{
        menucontrol::MenuItem,
        state::{AppState, FreeVar, InputMode},
    },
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
        InputMode::Menu => match &state.menu[state.selected] {
            MenuItem::Var(fv) => {
                let spans = get_free_variable_spans(&state.term, fv);
                let line = Line::from(spans);

                frame.render_widget(
                    Paragraph::new(line).centered().block(
                        Block::default()
                            // .borders(Borders::ALL)
                            // .border_type(BorderType::Rounded)
                            // .border_style(Style::default().fg(top_color))
                            .padding(Padding::top(1)),
                    ),
                    *rect,
                )
            }
            _ => {
                frame.render_widget(
                    Paragraph::new(format!("{} ", state.term))
                        .centered()
                        .block(Block::default().padding(Padding::top(1))),
                    *rect,
                );
            }
        },
        _ => frame.render_widget(
            Paragraph::new(" ")
                .centered()
                .block(Block::default().padding(Padding::top(1))),
            *rect,
        ),
    }
}

fn get_free_variable_spans<'a>(term: &Term, free_var: &FreeVar) -> Vec<Span<'a>> {
    let v = free_var.var;
    let mut sofar = String::new();
    let mut vec: Vec<Span<'a>> = Vec::new();

    walk_free_vars(term, v, &mut sofar, &mut vec);
    vec.push(Span::raw(sofar));
    vec.push(Span::raw(" "));

    vec
}

fn walk_free_vars<'a>(term: &Term, v: char, sofar: &mut String, vec: &mut Vec<Span<'a>>) {
    match term {
        Term::Appl(left, right) => {
            match left.as_ref() {
                Term::Abs(_, _) => {
                    sofar.push('(');
                    walk_free_vars(left.as_ref(), v, sofar, vec);
                    sofar.push(')');
                }
                _ => {
                    walk_free_vars(left.as_ref(), v, sofar, vec);
                }
            }
            match right.as_ref() {
                Term::Appl(_, _) => {
                    sofar.push('(');
                    walk_free_vars(right.as_ref(), v, sofar, vec);
                    sofar.push(')');
                }
                _ => {
                    walk_free_vars(right.as_ref(), v, sofar, vec);
                }
            }
        }
        Term::Abs(c, body) => {
            sofar.push(LAMBDA_CHAR);
            sofar.push(*c);
            sofar.push('.');
            if *c == v {
                sofar.push_str(format!("{body}").as_str());
            } else {
                walk_free_vars(body.as_ref(), v, sofar, vec);
            }
        }
        Term::Var(c) => {
            if *c == v {
                vec.push(Span::raw(sofar.clone()));
                vec.push(Span::styled(
                    format!("{c}"),
                    Style::new()
                        .fg(Color::LightCyan)
                        .bold()
                        .add_modifier(Modifier::SLOW_BLINK),
                ));
                sofar.truncate(0);
            } else {
                sofar.push(*c);
            }
        }
        Term::Name(c) => {
            sofar.push(*c);
        }
    }
}
