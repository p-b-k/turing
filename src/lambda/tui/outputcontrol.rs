////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Output Window Controller
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::Rect,
    text::Line,
    widgets::{Block,  Borders, BorderType, Padding, Paragraph},
};

use crate::lambda::tui::{menucontrol::MenuItem, state::AppState};

pub fn render_control_box(state: &AppState, frame: &mut Frame, rect: &Rect) {
    match state.current_menu_item() {
        MenuItem::Logs => render_logs(state, frame, rect),
        _ => render_control_box_default(state, frame, rect),
    }
}

pub fn render_logs(_state: &AppState, frame: &mut Frame, rect: &Rect) {
    let border = Block::default()
        .borders(Borders::TOP | Borders::BOTTOM | Borders::LEFT)
        .border_type(BorderType::Rounded)
        .title(Line::from("Log Messages").right_aligned())
        .padding(Padding::left(1));

    frame.render_widget(
        Paragraph::new("This is where a list of log messsages will go")
            .left_aligned()
            .block(border),
        *rect,
    );

    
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
