////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Log window page
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    widgets::{Block, Row, Table, TableState},
};

use crate::lambda::tui::{logs::LogLevel, state::AppState};

pub fn render_logs(state: &AppState, frame: &mut Frame, rect: &Rect, block: Block) {
    let highlight = Style::default().add_modifier(Modifier::BOLD);
    let mut table_state = TableState::default();

    let mut log_entries: Vec<Row> = Vec::new();
    let l = state.log_level.clone();
    for x in &state.get_logs(10, |m| m.level <= l) {
        let icon = match x.level {
            LogLevel::Error => "\u{274c}",
            LogLevel::Warn => "\u{26a0}\u{fe0f}",
            LogLevel::Info => "\u{2139}\u{fe0f}",
            LogLevel::Debug => "\u{2692}\u{fe0f}",
            LogLevel::Trace => "\u{2692}\u{fe0f}",
        };

        // log_entries.push(format!("{icon} {}", x.msg.clone()));
        let row = Row::new(vec![icon.to_string(), x.msg.clone()]);
        log_entries.push(row);
    }
    let width = [Constraint::Length(4), Constraint::Fill(1)];

    let table = Table::new(log_entries, width)
        .block(block)
        // .highlight_symbol(select_indicator)
        .row_highlight_style(highlight);

    frame.render_stateful_widget(&table, *rect, &mut table_state);
}
