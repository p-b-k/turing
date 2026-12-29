////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Term history window page
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, List, ListState},
};

use crate::lambda::tui::{page::Page, state::AppState};

pub fn render_history(
    state: &AppState,
    frame: &mut Frame,
    rect: &Rect,
    block: Block,
    index: usize,
) -> Result<()> {
    let highlight = Style::default()
        // .fg(Color::Rgb(43, 0, 21))
        .bg(Color::Rgb(13, 0, 11))
        .fg(Color::Rgb(83, 250, 171))
        .add_modifier(Modifier::BOLD);
    let mut list_state = ListState::default();
    list_state.select(Some(index));

    let mut history_entries: Vec<String> = Vec::new();
    let len = state.hist.len();

    for i in 0..len {
        history_entries.push(format!("{}", state.hist[len - (i + 1)]));
    }
    let list = List::new(history_entries)
        .block(block)
        .highlight_style(highlight);

    frame.render_stateful_widget(&list, *rect, &mut list_state);

    Ok(())
}

pub fn handle_hist_keypress(state: &mut AppState, index: usize, key: &KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Char('j') => {
            let new_index = state.hist_move_down(1, index);
            state.replace_focus_page(&Page::Hist(new_index))?;
        }
        KeyCode::Down => {
            let new_index = state.hist_move_down(1, index);
            state.replace_focus_page(&Page::Hist(new_index))?;
        }
        KeyCode::Char('k') => {
            let new_index = state.hist_move_up(1, index);
            state.replace_focus_page(&Page::Hist(new_index))?;
        }
        KeyCode::Up => {
            let new_index = state.hist_move_up(1, index);
            state.replace_focus_page(&Page::Hist(new_index))?;
        }
        KeyCode::Enter => {
            if state.hist.len() == 0 {
                // Do Nothing
            } else {
                match &state.hist_at(index) {
                    Option::Some(t) => {
                        state.update(&t)?;
                    }
                    Option::None => {
                        // Do Nothing
                    }
                }
            }
        }
        KeyCode::Backspace => {
            if state.hist.len() == 0 {
                // Do Nothing
            } else {
                match state.delete_history(state.hist.len() - (index + 1)) {
                    Option::Some(index) => {
                        state.replace_focus_page(&Page::Hist(index))?;
                    }
                    Option::None => {
                        // Do Nothing
                    }
                }
            }
        }
        _ => {
            // Do Nothing
        }
    }

    Ok(())
}
