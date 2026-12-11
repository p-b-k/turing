////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Output Window Controller
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    style::{Style, Modifier},
    layout::Rect,
    text::Line,
    prelude::Stylize,
    widgets::{Block,  Borders, BorderType, Padding, Paragraph, List, ListState},
    // widgets::{Block, BorderType, Borders, List, ListState, Padding},
};

use crate::lambda::tui::{menucontrol::MenuItem, state::AppState};

pub fn render_control_box(state: &AppState, frame: &mut Frame, rect: &Rect) {
    match state.current_menu_item() {
        MenuItem::Logs => render_logs(state, frame, rect),
        _ => render_control_box_default(state, frame, rect),
    }
}

pub fn render_logs(state: &AppState, frame: &mut Frame, rect: &Rect) {
    // let border = Block::default()
    //     .borders(Borders::TOP | Borders::BOTTOM | Borders::LEFT)
    //     .border_type(BorderType::Rounded)
    //     .title(Line::from("Log Messages").right_aligned())
    //     .padding(Padding::left(1));

    // frame.render_widget(
    //     Paragraph::new("This is where a list of log messsages will go")
    //         .left_aligned()
    //         .block(border),
    //     *rect,
    // );

    let outline = Block::default()
        .borders(Borders::LEFT | Borders::TOP | Borders::BOTTOM)
        .border_type(BorderType::Rounded)
        // .border_style(Style::default().fg(outline_color))
        .title(Line::from("Log Messages").right_aligned().fg(state.cfg.main_fg))
        .padding(Padding::left(1));
    let highlight = Style::default()
        // .fg(outline_color)
        .add_modifier(Modifier::BOLD);
    let mut list_state = ListState::default();
    list_state.select(Some(state.selected));

    let mut log_entries: Vec<String> = Vec::new();
    for x in &state.get_logs(10, |_| true) {
        log_entries.push(x.msg.clone());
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
