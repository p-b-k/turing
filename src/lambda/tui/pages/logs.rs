////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Log window page
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    widgets::{Block, List, ListState},
};

use crate::lambda::tui::{logs::LogLevel, state::AppState};

pub fn render_logs(state: &AppState, frame: &mut Frame, rect: &Rect, block: Block) {
    let highlight = Style::default().add_modifier(Modifier::BOLD);
    let mut list_state = ListState::default();
    list_state.select(Some(state.selected));

    let mut log_entries: Vec<String> = Vec::new();
    let l = state.log_level.clone();
    for x in &state.get_logs(10, |m| m.level <= l) {
        let icon = match x.level {
            LogLevel::Error => "\u{274c}",
            LogLevel::Warn => "\u{26a0}\u{fe0f}",
            LogLevel::Info => "\u{2139}\u{fe0f}",
            LogLevel::Debug => "\u{2692}\u{fe0f}",
            LogLevel::Trace => "\u{2692}\u{fe0f}",
        };

        log_entries.push(format!("{icon} {}", x.msg.clone()));
    }

    let list = List::new(log_entries)
        .block(block)
        // .highlight_symbol(select_indicator)
        .highlight_style(highlight);

    frame.render_stateful_widget(&list, *rect, &mut list_state);
}
