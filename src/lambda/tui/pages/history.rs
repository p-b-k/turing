////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Term history window page
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    widgets::{Block, List, ListState},
};

use crate::lambda::tui::state::{AppState, InputMode};

pub fn render_history(state: &AppState, frame: &mut Frame, rect: &Rect, block: Block) {
    let highlight = Style::default().add_modifier(Modifier::BOLD).fg(
        if state.menu_active && state.mode == InputMode::Menu {
            state.cfg.menu_hl
        } else {
            state.cfg.main_fg
        },
    );
    let mut list_state = ListState::default();
    list_state.select(Some(state.hist_selected));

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
        _ => {
            // Do Nothing
        }
    }
    Ok(())
}
