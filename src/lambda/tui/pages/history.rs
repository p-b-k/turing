////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Term history window page
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    widgets::{Block, List, ListState},
};

use crate::lambda::tui::state::AppState;

pub fn render_history(state: &AppState, frame: &mut Frame, rect: &Rect, block: Block) {
    let highlight = Style::default().add_modifier(Modifier::BOLD);
    let mut list_state = ListState::default();
    list_state.select(Some(state.hist_selected));

    let mut history_entries: Vec<String> = Vec::new();
    let len = state.history.len();

    for i in 0..len {
        history_entries.push(format!("{}", state.history[len - (i + 1)]));
    }
    let list = List::new(history_entries)
        .block(block)
        // .highlight_symbol(select_indicator)
        .highlight_style(highlight);

    frame.render_stateful_widget(&list, *rect, &mut list_state);
}
