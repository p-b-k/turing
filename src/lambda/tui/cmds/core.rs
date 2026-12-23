////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Layout logic
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};

use crate::lambda::{
    term::Term,
    tui::{
        command::Command,
        layout::{Direction, Layout, RWPath},
        page::Page,
        state::{AppState, InputMode},
    },
};

use log::info;

pub fn get_core_commands() -> Vec<Command> {
    vec![
        Command {
            id: "quit".to_string(),
            desc: "Exits the application".to_string(),
            func: Box::new(|_, state: &mut AppState| {
                info!("Setting state to {:?}", InputMode::Exit);
                state.mode = InputMode::Exit;
                Ok(())
            }),
            apt: Box::new(|_| Ok(true)),
        },
        Command {
            id: "set-term".to_string(),
            desc: "Put the application input mode to the command enter bar".to_string(),
            func: Box::new(|line, state: &mut AppState| {
                let term = Term::parse(line)?;
                state.update(term.as_ref())?;
                Ok(())
            }),
            apt: Box::new(|_| Ok(true)),
        },
        Command {
            id: "split".to_string(),
            desc: "Split the currently active window".to_string(),
            func: Box::new(|line, state: &mut AppState| {
                let page = parse_split(state, line)?;
                exec_split(state, &page)?;
                Ok(())
            }),

            apt: Box::new(
                |state: &AppState| match &state.selected_window() {
                    Ok(Layout::Window(_, _, _)) => Ok(true),
                    Ok(Layout::Split(_, _, _, _)) => Ok(false),
                    Err(e) => bail!("{e}"),
                },
            ),
        },
        Command {
            id: "close".to_string(),
            desc: "Close the currently focused window".to_string(),
            func: Box::new(|_, state: &mut AppState| {
                exec_close(state)?;
                Ok(())
            }),

            apt: Box::new(
                |state: &AppState| match &state.selected_window() {
                    Ok(Layout::Window(_, _, _)) => Ok(true),
                    Ok(Layout::Split(_, _, _, _)) => Ok(false),
                    Err(e) => bail!("{e}"),
                },
            ),
        },
    ]
}

fn parse_split (_state : &AppState, _line : &String) -> Result<Page> {
    Ok(Page::Term)
    // bail!("parse_split: not implemented")
}

fn exec_split (state : &mut AppState, page : &Page) -> Result<()> {
                // Split Window
                let current_page = &state.selected_window()?;
                let new_split = Layout::Split(
                    Direction::West,
                    10,
                    Box::new(current_page.clone()),
                    Box::new(Layout::Window(page.clone(), 0, 0)),
                );
                let new_layout =
                    state
                        .layout
                        .replace_at(&state.lfocus, &RWPath::Start, &new_split)?;
                state.layout = new_layout;

                // Adjust Focus
                state.lfocus = RWPath::Main(Box::new(state.lfocus.clone()));

                Ok(())
}

fn exec_close(state : &mut AppState) -> Result<()> {
                info!("exec_close: before, layout = {}", state.layout);
                info!("exec_close: before, lfocus = {:?}", state.lfocus);

                let (new_path, new_page) = match &state.lfocus {
                    RWPath::Start => bail!("Unable to close top level window"),
                    RWPath::Side(next) => (
                        next.as_ref(),
                        state.lfocus.reverse().extract(&state.layout)?.clone(),
                    ),
                    RWPath::Main(next) => (
                        next.as_ref(),
                        state.lfocus.reverse().extract(&state.layout)?.clone(),
                    ),
                };

                info!("exec_close: new_path = {new_path:?}");
                info!("exec_close: new_page = {new_page:?}");

                let new_layout = state.layout.replace_at(&new_path, &RWPath::Start, &new_page)?;
                state.layout = new_layout;

                // Adjust Focus
                state.lfocus = new_path.clone();
                info!("exec_close: after, layout = {}", state.layout);
                info!("exec_close: after, lfocus = {:?}", state.lfocus);

                Ok(())
}
