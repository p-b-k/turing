////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Log window page
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    widgets::{Block, Clear, Row, Table, TableState},
};

use crate::lambda::tui::{page::LogFilter, state::AppState};

pub fn render_logs(
    state: &AppState,
    frame: &mut Frame,
    rect: &Rect,
    block: Block,
    filter: &LogFilter,
) -> Result<()> {
    let highlight = Style::default().add_modifier(Modifier::BOLD);
    let mut table_state = TableState::default();

    let mut log_entries: Vec<Row> = Vec::new();
    for x in &state.get_logs(rect.height as usize, |m| m.level <= filter.level) {
        let icon = x.icon();

        let row = Row::new(vec![icon.to_string(), x.topic.clone(), x.msg.clone()]);
        log_entries.push(row);
    }
    let width = [
        Constraint::Length(4),
        Constraint::Length(16),
        Constraint::Fill(1),
    ];

    let table = Table::new(log_entries, width)
        .block(block)
        // .highlight_symbol(select_indicator)
        .row_highlight_style(highlight);

    frame.render_widget(Clear, *rect);
    frame.render_stateful_widget(&table, *rect, &mut table_state);

    Ok(())
}

pub fn handle_log_keypress(state: &mut AppState, key: &KeyEvent) -> Result<()> {
    match (key.code, key.modifiers) {
        (KeyCode::Char('l'), KeyModifiers::CONTROL) => {
            state.clear_logs()?;
        }
        _ => {
            // Do Nothing
        }
    }

    Ok(())
}
