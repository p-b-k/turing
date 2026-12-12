////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Input Controller
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::lambda::{
    term::{LAMBDA_CHAR, Term},
    tui::state::{AppState, InputMode},
};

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

pub fn handle_keypress(key: &KeyEvent, state: &mut AppState) -> Result<()> {
    match &mut state.mode {
        InputMode::Term(orig, sofar, index) => {
            match key.code {
                KeyCode::Enter => {
                    match Term::parse(sofar) {
                        Ok(t) => {
                            state.term = Some(t.as_ref().clone());
                            state.sync();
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
                    state.mode = InputMode::Term(orig.clone(), delete_from(sofar, *index), *index)
                }
                KeyCode::Backspace => {
                    if *index > 0 {
                        state.mode = InputMode::Term(
                            orig.clone(),
                            delete_from(sofar, *index - 1),
                            *index - 1,
                        )
                    }
                }
                KeyCode::Char('.') => {
                    state.mode =
                        InputMode::Term(orig.clone(), insert_at(sofar, '.', *index), *index + 1)
                }
                KeyCode::Char('\\') => {
                    state.mode = InputMode::Term(
                        orig.clone(),
                        insert_at(sofar, LAMBDA_CHAR, *index),
                        *index + 1,
                    )
                }
                KeyCode::Char('(') => {
                    state.mode =
                        InputMode::Term(orig.clone(), insert_at(sofar, '(', *index), *index + 1)
                }
                KeyCode::Char(')') => {
                    state.mode =
                        InputMode::Term(orig.clone(), insert_at(sofar, ')', *index), *index + 1)
                }
                KeyCode::Char(c) => {
                    if c.is_ascii_lowercase() {
                        if key.modifiers.contains(KeyModifiers::CONTROL) {
                            // TODO: Add things like terminal handling stuff
                        } else if key.modifiers.contains(KeyModifiers::ALT) {
                            // TODO: Add things like more terminal handling stuff
                        } else {
                            state.mode = InputMode::Term(
                                orig.clone(),
                                insert_at(sofar, c, *index),
                                *index + 1,
                            );
                        }
                    } else {
                        // Do Nothing
                    }
                }
                // TODO
                _ => {
                    // Do Nothing
                    state.log_debug(format!("Pressed {} in term editor", key.code))
                }
            }
        }
        InputMode::Menu => {
            // TODO
            match key.code {
                KeyCode::Char('q') => state.mode = InputMode::Exit,
                KeyCode::Char('j') => state.menu_move_down(1),
                KeyCode::Down => state.menu_move_down(1),
                KeyCode::Char('k') => state.menu_move_up(1),
                KeyCode::Up => state.menu_move_up(1),
                KeyCode::Char(':') => state.mode = InputMode::Cmd("".to_string(), 0),
                KeyCode::Char(' ') => state.toggle_menu_open_action(),
                KeyCode::Char('t') => match &state.term {
                    Option::None => {
                        state.mode = InputMode::Term(String::new(), String::new(), 0);
                    }
                    Option::Some(term) => {
                        let term_string = format!("{term}");
                        let len = term_string.chars().count();
                        state.mode = InputMode::Term(term_string.clone(), term_string, len);
                    }
                },
                // KeyCode::Char('+') => {
                //     state.bopen = true;
                //     state.vopen = true;
                // },
                // KeyCode::Char('-') => {
                //     state.bopen = false;
                //     state.vopen = false;
                // },
                _ => {
                    // Ignore any other output
                }
            }
        }
        InputMode::Cmd(_sofar, _idx) => {
            match key.code {
                KeyCode::Esc => state.mode = InputMode::Menu,
                // TODO
                _ => {
                    // Do Nothing
                }
            }
        }
        InputMode::Exit => {
            bail!("Can't get here -- input in Exit mode")
        }
    }

    Ok(())
}
