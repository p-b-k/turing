////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Input Controller
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use crossterm::event::{KeyCode, KeyEvent};

use log::{error, info};

use crate::lambda::{
    old_tui::{
        menucontrol::MenuItem,
        pages::history::hist_handle_keypress,
        state::{AppState, InputMode, replace_with},
        termeditor::term_handle_keypress,
    },
    path::LPath,
};

pub fn handle_keypress(key: &KeyEvent, state: &mut AppState) -> Result<()> {
    match &mut state.mode.clone() {
        InputMode::Term(orig, sofar, index) => {
            term_handle_keypress(state, key, orig, sofar, *index)?;
        }
        InputMode::Menu => match key.code {
            KeyCode::Char('q') => state.mode = InputMode::Exit,
            KeyCode::Char('t') => {
                let term_string = format!("{}", state.term);
                let len = term_string.chars().count();
                state.mode = InputMode::Term(term_string.clone(), term_string, len);
            }
            code => {
                if state.menu_active {
                    match code {
                        KeyCode::Char(':') => state.mode = InputMode::Cmd("".to_string(), 0),
                        KeyCode::Esc => state.menu_active = false,
                        _ => match state.current_menu_item() {
                            MenuItem::Hist => {
                                hist_handle_keypress(state, key)?;
                            }
                            _ => {
                                // Do Nothing
                            }
                        },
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
        },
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
