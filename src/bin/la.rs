////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// GUI Terminal for lambda caclulating
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::{
    env,
    sync::{Arc, mpsc},
    thread,
};

use color_eyre::eyre::{Result, bail};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction as RatDir, Layout as RatLay},
};

use log::{Level, LevelFilter, error, warn};

use turing::lambda::{
    path::LPath,
    term::Term,
    tui::{
        cmdeditor::render_cmdstat_box,
        cmds::{
            core::{get_core_aliases, get_core_commands},
            logs::{get_log_aliases, get_log_commands},
            window::{get_window_aliases, get_window_commands},
        },
        command::Command,
        layout::{Direction, Layout, RWPath},
        logs::{LALog, LogEntry, LogWriter, start_logger},
        menucontrol::render_menu_box,
        page::{LogFilter, Page, render_page_window},
        state::{AppEnv, AppState, InputMode},
        termeditor::render_term_window,
    },
};

const DEMO_EXPR: &str = "(\\f.(\\x.f(xx))\\x.f(xx))N";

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
    let mut state = AppState::new();
    let log_writer = LogWriter::from(Arc::clone(&state.logs), rx);

    let mut env = AppEnv::new();

    if let Err(e) = prepare_state(&mut state, &mut env) {
        panic!("Unable to prepare state: {e}");
    }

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
    let [term_box, main_box, cmdstat_box] = RatLay::default()
        .direction(RatDir::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());

    // Render page
    render_page_window(&state, frame, main_box);

    // Render lambda term
    render_term_window(&state, frame, &term_box)?;

    // Render Status
    render_cmdstat_box(&state, frame, &cmdstat_box)?;

    // Render Menu
    render_menu_box(&state, frame)?;

    Ok(())
}

fn prepare_commands(env: &mut AppEnv) {
    let command_initializers: Vec<fn() -> Vec<Command>> =
        vec![get_core_commands, get_window_commands, get_log_commands];
    let command_aliases: Vec<fn() -> Vec<(String, String)>> =
        vec![get_core_aliases, get_window_aliases, get_log_aliases];

    for vec_fun in command_initializers {
        for c in vec_fun() {
            if let Err(e) = env.reg.add(c, false) {
                warn!("{e}");
            }
        }
    }

    for vec_fun in command_aliases {
        for (a, c) in vec_fun() {
            if let Err(e) = env.reg.alias(a.as_str(), c.as_str()) {
                warn!("{e}");
            }
        }
    }
}

fn prepare_session(state: &mut AppState) {
    let mut filter = LogFilter::new();
    filter.level = Level::Debug;

    state.term = Term::parse(DEMO_EXPR).unwrap().as_ref().clone();
    state.layout = Layout::Split(
        Direction::North,
        20,
        Box::new(Layout::Window(Page::Logs(filter), 0, 0)),
        Box::new(Layout::Window(Page::Term(LPath::End), 0, 0)),
    );
    state.lfocus = RWPath::Side(Box::new(RWPath::Start));
}

fn incr(index: usize, max: usize, param: &str) -> Result<usize> {
    let next = index + 1;

    if next < max {
        Ok(next)
    } else {
        bail!("missing argument to {param}")
    }
}

fn prepare_state(state: &mut AppState, env: &mut AppEnv) -> Result<()> {
    // Prepare Command Registry
    prepare_session(state);

    // Prepare Command Registry
    prepare_commands(env);

    // Process Arguments
    let args: Vec<String> = env::args().collect();

    // Read color overrides
    let len = args.len();
    let mut term: Option<Term> = None;
    let mut index: usize = 1;

    while index < len {
        let next = args[index].as_str();
        match next {
            "--fg" => {
                index = incr(index, len, "fg")?;
                state.cfg.main_fg = args[index].parse()?;
            }
            "--bg" => {
                index = incr(index, len, "bg")?;
                state.cfg.main_bg = args[index].parse()?;
            }
            "--hl" => {
                index = incr(index, len, "hl")?;
                state.cfg.main_hl = args[index].parse()?;
            }
            _ => {
                let new_t = Term::parse(next)?;
                match term {
                    Option::Some(t) => {
                        bail!("Cannot set term to [{new_t}], it's already set to [{t}]");
                    }
                    Option::None => {
                        term = Some(new_t.as_ref().clone());
                    }
                }
            }
        }

        index = index + 1;
    }

    if let Some(t) = term {
        state.term = t.clone();
    }

    Ok(())
}
