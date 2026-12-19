////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Lambda Term Editor
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Padding, Paragraph},
};

use log::{debug, error};

use crate::lambda::{
    old_tui::{
        menucontrol::MenuItem,
        state::{AppConfig, AppState, InputMode},
    },
    path::{LPath, RPath},
    term::{LAMBDA_CHAR, Term},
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
                let mut spans = get_free_variable_spans(&state.term, fv.var);
                spans.push(Span::raw(" "));
                let line = Line::from(spans);

                frame.render_widget(
                    Paragraph::new(line)
                        .centered()
                        .block(Block::default().padding(Padding::top(1))),
                    *rect,
                )
            }
            MenuItem::Beta(lpath) => {
                let spans = match get_beta_spans(&state.term, &state.cfg, lpath) {
                    Ok(s) => {
                        let mut new_spans = s.clone();
                        new_spans.push(Span::raw(" "));
                        new_spans
                    }
                    Err(e) => {
                        error!("{e}");
                        vec![Span::raw(format!("{}", state.term))]
                    }
                };
                let line = Line::from(spans);

                frame.render_widget(
                    Paragraph::new(line)
                        .centered()
                        .block(Block::default().padding(Padding::top(1))),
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

fn get_free_variable_spans<'a>(term: &Term, v: char) -> Vec<Span<'a>> {
    let freestyle = Style::new()
        .fg(Color::LightCyan)
        .bold()
        // .add_modifier(Modifier::SLOW_BLINK)
        // .add_modifier(Modifier::UNDERLINED)
    ;

    format_free_variables(term, v, Option::None, Option::Some(freestyle))
}

fn format_free_variables<'a>(
    term: &Term,
    v: char,
    normal: Option<Style>,
    free: Option<Style>,
) -> Vec<Span<'a>> {
    let mut sofar = String::new();
    let mut vec: Vec<Span<'a>> = Vec::new();

    walk_free_vars(term, v, &mut sofar, &mut vec, normal, free);
    vec.push(match normal {
        Option::None => Span::raw(sofar),
        Option::Some(s) => Span::styled(sofar, s),
    });

    vec
}

fn walk_free_vars<'a>(
    term: &Term,
    v: char,
    sofar: &mut String,
    vec: &mut Vec<Span<'a>>,
    normal: Option<Style>,
    free: Option<Style>,
) {
    match term {
        Term::Appl(left, right) => {
            match left.as_ref() {
                Term::Abs(_, _) => {
                    sofar.push('(');
                    walk_free_vars(left.as_ref(), v, sofar, vec, normal, free);
                    sofar.push(')');
                }
                _ => {
                    walk_free_vars(left.as_ref(), v, sofar, vec, normal, free);
                }
            }
            match right.as_ref() {
                Term::Appl(_, _) => {
                    sofar.push('(');
                    walk_free_vars(right.as_ref(), v, sofar, vec, normal, free);
                    sofar.push(')');
                }
                _ => {
                    walk_free_vars(right.as_ref(), v, sofar, vec, normal, free);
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
                walk_free_vars(body.as_ref(), v, sofar, vec, normal, free);
            }
        }
        Term::Var(c) => {
            if *c == v {
                vec.push(match normal {
                    Option::None => Span::raw(sofar.clone()),
                    Option::Some(s) => Span::styled(sofar.clone(), s),
                });
                vec.push(match free {
                    Option::None => Span::raw(format!("{c}")),
                    Option::Some(s) => Span::styled(format!("{c}"), s),
                });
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

fn format_path<'a, F>(term: &Term, path: &LPath, fmt: F) -> Result<Vec<Span<'a>>>
where
    F: Fn(&Term) -> Result<Vec<Span<'a>>>,
{
    let mut spans = Vec::new();
    let mut output = String::new();
    // spans.push(Span::raw("*"));

    format_path_to_string(term, path, &RPath::Start, &fmt, &mut output, &mut spans)?;
    spans.push(Span::raw(output));
    // spans.push(Span::raw("*"));

    Ok(spans)
}

fn format_path_to_string<'a, F>(
    term: &Term,
    fpath: &LPath,
    rpath: &RPath,
    fmt: &F,
    output: &mut String,
    spans: &mut Vec<Span<'a>>,
) -> Result<()>
where
    F: Fn(&Term) -> Result<Vec<Span<'a>>>,
{
    let lpath = rpath.reverse();
    if fpath == &lpath {
        // eprintln!("[{fpath}] == [{lpath}]");
        spans.push(Span::raw(output.clone()));
        output.truncate(0);
        let fmt_spans = fmt(term)?;
        spans.extend_from_slice(&fmt_spans);
    } else {
        // eprintln!("[{fpath}] != [{lpath}]");
        match term {
            Term::Var(x) => {
                output.push(*x);
            }
            Term::Name(x) => {
                output.push(*x);
            }
            Term::Appl(left, right) => {
                match left.as_ref() {
                    Term::Var(c) => {
                        output.push(*c);
                    }
                    Term::Name(c) => {
                        output.push(*c);
                    }
                    Term::Appl(_, _) => {
                        format_path_to_string(
                            left,
                            fpath,
                            &RPath::Left(Box::new(rpath.clone())),
                            fmt,
                            output,
                            spans,
                        )?;
                    }
                    Term::Abs(_, _) => {
                        output.push('(');
                        // left.format_path_to_string(output);
                        format_path_to_string(
                            left,
                            fpath,
                            &RPath::Left(Box::new(rpath.clone())),
                            fmt,
                            output,
                            spans,
                        )?;
                        output.push(')');
                    }
                }
                match right.as_ref() {
                    Term::Var(c) => {
                        output.push(*c);
                    }
                    Term::Name(c) => {
                        output.push(*c);
                    }
                    Term::Appl(_, _) => {
                        output.push('(');
                        // right.format_path_to_string(output);
                        format_path_to_string(
                            right,
                            fpath,
                            &RPath::Right(Box::new(rpath.clone())),
                            fmt,
                            output,
                            spans,
                        )?;
                        output.push(')');
                    }
                    Term::Abs(_, _) => {
                        // right.format_path_to_string(output);
                        format_path_to_string(
                            right,
                            fpath,
                            &RPath::Right(Box::new(rpath.clone())),
                            fmt,
                            output,
                            spans,
                        )?;
                    }
                }
            }
            Term::Abs(var, body) => {
                output.push(LAMBDA_CHAR);
                output.push(*var);
                output.push('.');
                // term.format_path_to_string(output);
                format_path_to_string(
                    body,
                    fpath,
                    &RPath::Body(Box::new(rpath.clone())),
                    fmt,
                    output,
                    spans,
                )?;
            }
        }
    }

    Ok(())
}

fn get_beta_spans<'a>(term: &Term, cfg: &AppConfig, path: &LPath) -> Result<Vec<Span<'a>>> {
    let bg = cfg.beta_bg;
    let fg = cfg.beta_fg;
    let hl = cfg.beta_hl;
    let vl = cfg.beta_vl;

    let bstyle = Style::new().bg(bg).fg(fg);
    let fstyle = Style::new()
        .bg(bg)
        .fg(hl)
        .bold()
        .add_modifier(Modifier::UNDERLINED);
    let vstyle = Style::new().fg(vl);
    let rstyle = Style::new().bold().add_modifier(Modifier::UNDERLINED);

    format_path(term, path, |term| match term {
        Term::Appl(left, right) => match left.as_ref() {
            Term::Abs(var, body) => {
                let mut vec = Vec::new();

                vec.push(Span::raw(format!("(")));
                vec.push(Span::styled(format!("{LAMBDA_CHAR}{var}"), vstyle));
                vec.push(Span::raw(format!(".")));
                vec.extend_from_slice(&format_free_variables(
                    body,
                    *var,
                    Some(bstyle),
                    Some(fstyle),
                ));
                vec.push(Span::raw(format!(")")));
                match right.as_ref() {
                    Term::Appl(_, _) => {
                        vec.push(Span::raw("("));
                        vec.push(Span::styled(format!("{right}"), rstyle));
                        vec.push(Span::raw(")"));
                    }
                    _ => {
                        vec.push(Span::styled(format!("{right}"), rstyle));
                    }
                }

                Ok(vec)
            }
            _ => bail!("Expected the left term of the application to be an abstraction"),
        },
        _ => bail!("Expected the term to be an application"),
    })
}

pub fn term_handle_keypress(
    state: &mut AppState,
    key: &KeyEvent,
    orig: &String,
    sofar: &String,
    index: usize,
) -> Result<()> {
    if key.modifiers.is_empty() {
        match key.code {
            KeyCode::Enter => {
                match Term::parse(sofar) {
                    Ok(t) => {
                        state.update(t.as_ref())?;
                        state.mode = InputMode::Menu;
                    }
                    _ => {
                        // Do Nothing
                    }
                }
            }
            KeyCode::Esc => state.mode = InputMode::Menu,
            KeyCode::Left => state.term_move_left(1),
            KeyCode::Right => state.term_move_right(1),
            KeyCode::Delete => {
                state.mode = InputMode::Term(orig.clone(), delete_from(sofar, index), index)
            }
            KeyCode::Backspace => {
                if index > 0 {
                    state.mode =
                        InputMode::Term(orig.clone(), delete_from(sofar, index - 1), index - 1)
                }
            }
            KeyCode::Char('.') => {
                state.mode = InputMode::Term(orig.clone(), insert_at(sofar, '.', index), index + 1)
            }
            KeyCode::Char('\\') => {
                state.mode = InputMode::Term(
                    orig.clone(),
                    insert_at(sofar, LAMBDA_CHAR, index),
                    index + 1,
                )
            }
            KeyCode::Char('(') => {
                state.mode = InputMode::Term(orig.clone(), insert_at(sofar, '(', index), index + 1)
            }
            KeyCode::Char(')') => {
                state.mode = InputMode::Term(orig.clone(), insert_at(sofar, ')', index), index + 1)
            }
            KeyCode::Char(c) => {
                if c.is_ascii_lowercase() {
                    state.mode =
                        InputMode::Term(orig.clone(), insert_at(sofar, c, index), index + 1);
                } else {
                    // Do Nothing
                }
            }
            _ => {
                // Do Nothing
                debug!("Pressed {} in term editor", key.code)
            }
        }
    } else if key.modifiers == KeyModifiers::SHIFT {
        match key.code {
            KeyCode::Char(c) => {
                if c.is_ascii_uppercase() {
                    state.mode =
                        InputMode::Term(orig.clone(), insert_at(sofar, c, index), index + 1);
                }
            }
            _ => {
                // Do Nothing
            }
        }
    } else if key.modifiers == KeyModifiers::CONTROL {
        match key.code {
            KeyCode::Char('a') => state.mode = InputMode::Term(orig.clone(), sofar.clone(), 0),
            KeyCode::Char('e') => {
                state.mode = InputMode::Term(orig.clone(), sofar.clone(), sofar.len())
            }
            KeyCode::Char('b') => state.term_move_left(1),
            KeyCode::Char('f') => state.term_move_right(1),
            _ => {
                // Do Nothing
            }
        }
    }

    Ok(())
}

fn insert_at(source: &String, newchar: char, index: usize) -> String {
    if index < source.chars().count() {
        let mut out = String::new();

        for (char_index, ch) in source.chars().enumerate() {
            if char_index == index {
                out.push(newchar);
            }

            out.push(ch);
        }

        out
    } else {
        let mut out = source.clone();
        out.push(newchar);
        out
    }
}

fn delete_from(source: &String, index: usize) -> String {
    let mut out = String::new();

    for (char_index, ch) in source.chars().enumerate() {
        if char_index != index {
            out.push(ch);
        }
    }

    out
}
