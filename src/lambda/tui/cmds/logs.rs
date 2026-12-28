////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Log window Commands
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use crate::lambda::tui::{
    command::Command,
    layout::{Layout, RWPath},
    page::{LogFilter, Page},
    state::AppState,
};
use color_eyre::eyre::{Result, bail};
use log::{Level, info};

pub fn get_log_commands() -> Vec<Command> {
    vec![
        Command {
            id: "log-level".to_string(),
            desc: "Set the current (log) windows logging level (error to trace)".to_string(),
            func: Box::new(|line, state: &mut AppState| {
                let dir = parse_level(state, line)?;
                exec_level(state, dir)?;
                Ok(())
            }),

            apt: Box::new(|state: &AppState| match &state.selected_window() {
                Ok(Layout::Window(Page::Logs(_), _, _)) => Ok(true),
                Ok(Layout::Window(_, _, _)) => Ok(false),
                Ok(Layout::Split(_, _, _, _)) => Ok(false),
                Err(e) => bail!("{e}"),
            }),
        },
        Command {
            id: "log-filter".to_string(),
            desc: "edit the log level filter".to_string(),
            func: Box::new(|line, state: &mut AppState| {
                let dir = parse_filter(state, line)?;
                exec_filter(state, dir)?;
                Ok(())
            }),

            apt: Box::new(|state: &AppState| match &state.selected_window() {
                Ok(Layout::Window(Page::Logs(_), _, _)) => Ok(true),
                Ok(Layout::Window(_, _, _)) => Ok(false),
                Ok(Layout::Split(_, _, _, _)) => Ok(false),
                Err(e) => bail!("{e}"),
            }),
        },
        Command {
            id: "clear-logs".to_string(),
            desc: "clean out the logs".to_string(),
            func: Box::new(|_, state: &mut AppState| state.clear_logs()),

            apt: Box::new(|state: &AppState| match &state.selected_window() {
                Ok(Layout::Window(Page::Logs(_), _, _)) => Ok(true),
                Ok(Layout::Window(_, _, _)) => Ok(false),
                Ok(Layout::Split(_, _, _, _)) => Ok(false),
                Err(e) => bail!("{e}"),
            }),
        },
    ]
}

pub fn get_log_aliases() -> Vec<(String, String)> {
    vec![]
}

fn parse_level(_: &AppState, line: &String) -> Result<Level> {
    match line.trim().to_lowercase().as_str() {
        "trace" => Ok(Level::Trace),
        "debug" => Ok(Level::Debug),
        "info" => Ok(Level::Info),
        "warn" => Ok(Level::Warn),
        "error" => Ok(Level::Error),
        _ => bail!("Unknown log level: {line}"),
    }
}

fn exec_level(state: &mut AppState, param: Level) -> Result<()> {
    let new_page = match state.selected_window()? {
        Layout::Window(Page::Logs(filter), roff, coff) => {
            let filter = LogFilter {
                level: param,
                ..filter
            };

            Layout::Window(Page::Logs(filter), roff, coff)
        }
        _ => bail!("exec_level: apt failure, incorrect context"),
    };

    // info!("old page = {:?}", state.selected_window()?);
    // info!("new page = {new_page:?}");
    state.layout = state
        .layout
        .replace_at(&state.lfocus, &RWPath::Start, &new_page)?;
    // info!("now page = {:?}", state.selected_window()?);

    Ok(())
}

fn parse_filter(_: &AppState, _line: &String) -> Result<LogFilter> {
    bail!("parse_filter: not implemented")
}

fn exec_filter(_state: &mut AppState, _param: LogFilter) -> Result<()> {
    bail!("exec_filter: not implemented")
}
