////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Input Controller
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use log::{debug, error, info};

use crate::lambda::{
    path::LPath,
    term::{LAMBDA_CHAR, Term},
    tui::{
        menucontrol::MenuItem,
        state::{AppState, InputMode, replace_with},
    },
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
                    } else if c.is_ascii_uppercase() {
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
                    debug!("Pressed {} in term editor", key.code)
                }
            }
        }
        InputMode::Menu => {
            match key.code {
                KeyCode::Char('q') => state.mode = InputMode::Exit,
                KeyCode::Char('t') => {
                    let term_string = format!("{}", state.term);
                    let len = term_string.chars().count();
                    state.mode = InputMode::Term(term_string.clone(), term_string, len);
                }
                code => {
                    if state.menu_active {
                        match code {
                            KeyCode::Char('q') => state.mode = InputMode::Exit,
                            KeyCode::Esc => state.menu_active = false,
                            _ => {
                                // TODO: Wire through to view specific commands
                            }
                        }
                    } else {
                        match key.code {
                            KeyCode::Char('j') => state.menu_move_down(1),
                            KeyCode::Down => state.menu_move_down(1),
                            KeyCode::Char('k') => state.menu_move_up(1),
                            KeyCode::Up => state.menu_move_up(1),
                            KeyCode::Char(':') => state.mode = InputMode::Cmd("".to_string(), 0),
                            KeyCode::Char(' ') => state.toggle_menu_open_action(),
                            KeyCode::Enter => state.menu_active = true,
                            _ => {
                                let item = state.current_menu_item().clone();
                                if let Err(e) = local_input_handler(&item, key, state) {
                                    error!("Unable to process {key:?} for {item:?}: {e}");
                                }
                            }
                        }
                    }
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

pub fn local_input_handler(item: &MenuItem, key: &KeyEvent, state: &mut AppState) -> Result<()> {
    match item {
        MenuItem::Beta(p) => {
            match key.code {
                KeyCode::Char('b') => apply_beta(state, &p),
                _ => {
                    // Do Nothing
                    Ok(())
                }
            }
        }
        _ => {
            // Do Nothing
            Ok(())
        }
    }
}

fn apply_beta(state: &mut AppState, path: &LPath) -> Result<()> {
    info!("Pressed B");
    match path.extract(&state.term) {
        Ok(term) => match term.beta_reduce() {
            Ok(post_beta) => {
                state.update(&replace_with(&state.term, path, post_beta)?)?;
            }
            Err(e) => {
                error!(
                    "Unable to apply beta reduction from {path} to {}: {e}",
                    state.term
                );
            }
        },
        Err(e) => {
            error!("Unable to extract {path} from {}: {e}", state.term);
        }
    }

    Ok(())
}
