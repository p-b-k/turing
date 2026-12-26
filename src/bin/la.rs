////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// GUI Terminal for lambda caclulating
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::{
    env,
    sync::{Arc, mpsc},
    thread,
};

use color_eyre::eyre::Result;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
};

use log::{Level, LevelFilter, error, warn};

use turing::lambda::{
    term::Term,
    tui::{
        cmdeditor::render_cmdstat_box,
        cmds::{
            core::{get_core_aliases, get_core_commands},
            window::{get_window_aliases, get_window_commands},
        },
        logs::{LALog, LogEntry, LogWriter, start_logger},
        page::render_page_window,
        state::{AppEnv, AppState, InputMode},
        termeditor::render_term_window,
    },
};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    ratatui::run(app)?;

    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let (tx, rx) = mpsc::channel::<LogEntry>();

    let _ = log::set_boxed_logger(Box::new(LALog::new(tx)));
    log::set_max_level(LevelFilter::Trace);

    // let mut state = AppState::demo();
    let mut state = AppState::demo();
    let log_writer = LogWriter::from(Arc::clone(&state.logs), rx);

    let mut env = AppEnv::new();

    prepare_state(&mut state, &mut env);

    thread::spawn(move || start_logger(&log_writer));

    let _ = terminal.clear();
    while state.mode != InputMode::Exit {
        terminal.draw(|frame| {
            match render(frame, &mut state) {
                Err(e) => {
                    error!("{e}");
                }
                _ => {
                    // Do Nothing
                }
            }
        })?;

        match crossterm::event::read() {
            Ok(event) => {
                match event.as_key_event() {
                    Option::Some(ke) => {
                        match state.mode.clone().handle_keypress(&ke, &mut state, &env) {
                            Err(e) => {
                                error!("{e}");
                                state.set_status(Level::Error, format!("{e}"));
                            }
                            Ok(_) => {
                                state.clear_status();
                            }
                        }
                    }
                    Option::None => {
                        // No Nothing
                    }
                }
            }
            Err(e) => {
                error!("Error reading keypress: {e}");
            }
        }

        // info!("state mode = {:?}", state.mode);
    }

    Ok(())
}

fn render(frame: &mut Frame, state: &AppState) -> Result<()> {
    let [term_box, main_box, cmdstat_box] = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());

    // Render page
    render_page_window(&state, frame, main_box)?;

    // Render lambda term
    render_term_window(&state, frame, &term_box)?;

    // Render Status
    render_cmdstat_box(&state, frame, &cmdstat_box)?;

    Ok(())
}

fn prepare_state(state: &mut AppState, env: &mut AppEnv) {
    // Populate Commands
    for c in get_core_commands() {
        if let Err(e) = env.reg.add(c, false) {
            warn!("{e}");
        }
    }

    for c in get_window_commands() {
        if let Err(e) = env.reg.add(c, false) {
            warn!("{e}");
        }
    }

    for (a, c) in get_core_aliases() {
        if let Err(e) = env.reg.alias(a.as_str(), c.as_str()) {
            warn!("{e}");
        }
    }

    for (a, c) in get_window_aliases() {
        if let Err(e) = env.reg.alias(a.as_str(), c.as_str()) {
            warn!("{e}");
        }
    }

    // Process Arguments
    let args: Vec<String> = env::args().collect();

    // TODO Read color overrides

    if args.len() > 1 {
        let term = Term::parse(args[1].as_str()).unwrap();
        state.term = term.as_ref().clone();
    }
}
