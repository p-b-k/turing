////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Output Window Controller
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Borders, Padding, Paragraph},
};

pub fn render_control_box(frame: &mut Frame, rect: &Rect) {
    let border = Block::default()
        .borders(Borders::TOP | Borders::BOTTOM | Borders::LEFT)
        .padding(Padding::left(1));

    frame.render_widget(
        Paragraph::new("Info Area").left_aligned().block(border),
        *rect,
    );
}
