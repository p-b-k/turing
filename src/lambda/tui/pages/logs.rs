////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Log window page
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::Result;
use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    widgets::{Block, Row, Table, TableState},
};

use log::Level;

use crate::lambda::tui::state::AppState;

pub fn render_logs(
    state: &AppState,
    frame: &mut Frame,
    rect: &Rect,
    block: Block,
    level: Level,
    _filter: &Option<String>,
) -> Result<()> {
    let highlight = Style::default().add_modifier(Modifier::BOLD);
    let mut table_state = TableState::default();

    let mut log_entries: Vec<Row> = Vec::new();
    for x in &state.get_logs(rect.height as usize, |m| m.level <= level) {
        let icon = match x.level {
            Level::Error => "\u{274c}",
            Level::Warn => "\u{26a0}\u{fe0f}",
            Level::Info => "\u{2139}\u{fe0f}",
            Level::Debug => "\u{2692}\u{fe0f}",
            Level::Trace => "\u{2692}\u{fe0f}",
        };

        let row = Row::new(vec![icon.to_string(), x.msg.clone()]);
        log_entries.push(row);
    }
    let width = [Constraint::Length(4), Constraint::Fill(1)];

    let table = Table::new(log_entries, width)
        .block(block)
        // .highlight_symbol(select_indicator)
        .row_highlight_style(highlight);

    frame.render_stateful_widget(&table, *rect, &mut table_state);

    Ok(())
}
