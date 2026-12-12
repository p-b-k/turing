////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// GUI Terminal for lambda caclulating
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::{sync::{Arc, mpsc}, env,  thread};

use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
    style::Style,
    widgets::{Block, Paragraph},
};

use turing::lambda::{
    term::Term,
    tui::{
        logs::{LogEntry, LLogger, start_logger},
        cmdeditor::render_cmdstat_box,
        input::handle_keypress,
        menucontrol::{render_menu_box, list_available_menu_items},
        outputcontrol::render_control_box,
        state::{AppState, InputMode},
        termeditor::render_term_window,
}};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    ratatui::run(app)?;

    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let (tx, rx) = mpsc::channel::<LogEntry>();
    
    let mut state = AppState::demo(tx);
    let logger = LLogger::from(Arc::clone(&state.logs), rx);

    prepare_state(&mut state);

    thread::spawn(move || start_logger(&logger) );

    while state.mode != InputMode::Exit {
        terminal.draw(|frame| {
            render(frame, &mut state);
        })?;

        match crossterm::event::read() {
            Ok(event) => {
                match event.as_key_event() {
                    Option::Some(ke) => {
                        if let Err(_e) = handle_keypress(&ke, &mut state) {
                            // Log somehow
                        }
                    }
                    Option::None => {
                        // No Nothing
                    }
                }
            }
            Err(_e) => {
                // Log Somehow
            }
        }
    }

    Ok(())
}

fn render(frame: &mut Frame, state: &AppState) {
    match &state.term {
        Option::None => {
            frame.render_widget(Paragraph::new("No Term Defined").centered(), frame.area());
        }
        Option::Some(_term) => {
            let [term_box, main_box, cmdstat_box] = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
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
            render_term_window(state, frame, &term_box);

            // Render Status
            render_cmdstat_box(&state, frame, &cmdstat_box);

            // Render Main Area -----------------------------------------------------------------------
            frame.render_widget(
                Block::default()
                    .style(Style::default().bg(state.cfg.main_bg).fg(state.cfg.main_fg)),
                main_box,
            );

            // The option menu on the left first ...
            render_menu_box(&state, frame, &menu_box);

            // ... Then the control panel depending on what menu item is selected
            render_control_box(&state, frame, &ctl_box);
        }
    }
}

fn prepare_state(state : &mut AppState) {
    let args: Vec<String> = env::args().collect();
        
    if args.len() > 1 {
        let term = Term::parse(args[1].as_str()).unwrap();
        state.term = Some(term.as_ref().clone());
        state.sync_term().unwrap();
        state.menu = list_available_menu_items(state);
    }
}
