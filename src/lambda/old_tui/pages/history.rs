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

use crate::lambda::old_tui::state::{AppState, InputMode};

pub fn render_history(state: &AppState, frame: &mut Frame, rect: &Rect, block: Block) {
    let highlight = Style::default()
        // .fg(Color::Rgb(43, 0, 21))
        .bg(Color::Rgb(13, 0, 11))
        .fg(Color::Rgb(83, 250, 171))
        .add_modifier(Modifier::BOLD);
    let mut list_state = ListState::default();
    if state.menu_active && state.mode == InputMode::Menu {
        list_state.select(Some(state.hist_selected));
    }

    let mut history_entries: Vec<String> = Vec::new();
    let len = state.history.len();

    for i in 0..len {
        history_entries.push(format!("{}", state.history[len - (i + 1)]));
    }
    let list = List::new(history_entries)
        .block(block)
        .highlight_style(highlight);

    frame.render_stateful_widget(&list, *rect, &mut list_state);
}

pub fn hist_handle_keypress(state: &mut AppState, key: &KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Char('j') => state.hist_move_down(1),
        KeyCode::Down => state.hist_move_down(1),
        KeyCode::Char('k') => state.hist_move_up(1),
        KeyCode::Up => state.hist_move_up(1),
        KeyCode::Enter => {
            let t = state.current_history();
            state.append_to_history(state.term.clone());
            state.update(&t)?;
        }
        KeyCode::Backspace => {
            state.delete_history(state.history.len() - (state.hist_selected + 1));
        }
        _ => {
            // Do Nothing
        }
    }
    Ok(())
}
