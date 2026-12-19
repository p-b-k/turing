////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Output Window Controller
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::Rect,
    prelude::Stylize,
    style::Style,
    text::Line,
    widgets::{Block, BorderType, Borders, Padding, Paragraph},
};

use crate::lambda::old_tui::{
    menucontrol::MenuItem,
    pages::{history::render_history, logs::render_logs},
    state::AppState,
};

pub fn render_control_box(state: &AppState, frame: &mut Frame, rect: &Rect) {
    let focused = state.menu_active;
    let outline_color = if focused {
        state.cfg.menu_hl
    } else {
        state.cfg.main_fg
    };
    let label = state.current_menu_item().label(state);
    let block = Block::default()
        .borders(Borders::LEFT | Borders::TOP | Borders::BOTTOM)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(outline_color))
        .title(Line::from(label).right_aligned().fg(state.cfg.main_fg))
        .padding(Padding::left(1));
    match state.current_menu_item() {
        MenuItem::Logs => render_logs(state, frame, rect, block),
        MenuItem::Hist => render_history(state, frame, rect, block),
        _ => render_control_box_default(state, frame, rect, block),
    }
}

pub fn render_control_box_default(_: &AppState, frame: &mut Frame, rect: &Rect, block: Block) {
    frame.render_widget(
        Paragraph::new("To Be Implemented")
            .left_aligned()
            .block(block),
        *rect,
    );
}
