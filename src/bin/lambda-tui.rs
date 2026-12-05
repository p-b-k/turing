////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// GUI Terminal for lambda caclulating
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
    style::Style,
    widgets::{Block, Paragraph},
};

use turing::lambda::tui::{AppState, render_control_box, render_menu_box};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    ratatui::run(app)?;

    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let state = AppState::demo();

    loop {
        terminal.draw(|frame| {
            render(frame, &state);
        })?;

        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

const START_INFO: &str = "Type':help' for help";

fn render(frame: &mut Frame, state: &AppState) {
    match &state.term {
        Option::None => {
            frame.render_widget(Paragraph::new("No Term Defined").centered(), frame.area());
        }
        Option::Some(t) => {
            let term = format!("{t}");

            let [term_box, main_box, cmdstat_box] = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1),
                    Constraint::Fill(1),
                    Constraint::Length(1),
                ])
                .areas(frame.area());

            let [menu_box, ctl_box] = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Length(32), Constraint::Fill(1)])
                .areas(main_box);

            // Render term and command/status boxes ---------------------------------------------------

            // Render term
            frame.render_widget(Paragraph::new(term).centered(), term_box);

            // Render Status
            frame.render_widget(Paragraph::new(START_INFO), cmdstat_box);

            // Render Main Area -----------------------------------------------------------------------
            frame.render_widget(
                Block::default()
                    .style(Style::default().bg(state.cfg.main_bg).fg(state.cfg.main_fg)),
                main_box,
            );

            // The option menu on the left first ...
            render_menu_box(&state, frame, &menu_box);

            // ... Then the control panel depending on what menu item is selected
            render_control_box(frame, &ctl_box);
        }
    }
}
