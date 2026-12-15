////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Output Window Controller
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::Rect,
    prelude::Stylize,
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, List, ListState, Padding, Paragraph},
    // widgets::{Block, BorderType, Borders, List, ListState, Padding},
};

use crate::lambda::tui::{logs::LogLevel, menucontrol::MenuItem, state::AppState};

use log::info;

pub fn render_control_box(state: &AppState, frame: &mut Frame, rect: &Rect) {
    match state.current_menu_item() {
        MenuItem::Logs => render_logs(state, frame, rect),
        _ => render_control_box_default(state, frame, rect),
    }
}

pub fn render_logs(state: &AppState, frame: &mut Frame, rect: &Rect) {
    let focused = state.menu_active;
    info!("render_logs: focused = {focused}");
    let outline_color = if focused {state.cfg.menu_hl} else {state.cfg.main_fg};
    info!("render_logs: outline_color = {outline_color}");
    let outline = Block::default()
        .borders(Borders::LEFT | Borders::TOP | Borders::BOTTOM)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(outline_color))
        .title(
            Line::from("Log Messages")
                .right_aligned()
                .fg(state.cfg.main_fg),
        )
        .padding(Padding::left(1));
    let highlight = Style::default()
        // .fg(outline_color)
        .add_modifier(Modifier::BOLD);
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
        .block(outline)
        // .highlight_symbol(select_indicator)
        .highlight_style(highlight);

    frame.render_stateful_widget(&list, *rect, &mut list_state);
}

pub fn render_control_box_default(_: &AppState, frame: &mut Frame, rect: &Rect) {
    let border = Block::default()
        .borders(Borders::TOP | Borders::BOTTOM | Borders::LEFT)
        .border_type(BorderType::Rounded)
        .padding(Padding::left(1));

    frame.render_widget(
        Paragraph::new("Info Area").left_aligned().block(border),
        *rect,
    );
}
