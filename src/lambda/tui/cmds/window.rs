////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Window Management Commands
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};

use crate::lambda::tui::{
    command::Command,
    layout::{Direction, Layout, RWPath},
    page::{Page, parse_page_def},
    state::AppState,
};

use log::info;

pub fn get_window_commands() -> Vec<Command> {
    vec![
        Command {
            id: "split-to".to_string(),
            desc: "Open a new window by splitting the current window".to_string(),
            func: Box::new(|line, state: &mut AppState| {
                let page = parse_open(state, line)?;
                exec_open(state, page)?;
                Ok(())
            }),

            apt: Box::new(|state: &AppState| match &state.selected_window() {
                Ok(Layout::Window(_, _, _)) => Ok(true),
                Ok(Layout::Split(_, _, _, _)) => Ok(false),
                Err(e) => bail!("{e}"),
            }),
        },
        Command {
            id: "close".to_string(),
            desc: "Close the currently focused window".to_string(),
            func: Box::new(|_, state: &mut AppState| {
                exec_close(state)?;
                Ok(())
            }),

            apt: Box::new(|state: &AppState| match &state.selected_window() {
                Ok(Layout::Window(_, _, _)) => Ok(true),
                Ok(Layout::Split(_, _, _, _)) => Ok(false),
                Err(e) => bail!("{e}"),
            }),
        },
        Command {
            id: "focus".to_string(),
            desc: "Move the focus from one window to another".to_string(),
            func: Box::new(|_, state: &mut AppState| {
                exec_focus(state, true)?;
                Ok(())
            }),

            apt: Box::new(|state: &AppState| match &state.selected_window() {
                Ok(Layout::Window(_, _, _)) => Ok(true),
                Ok(Layout::Split(_, _, _, _)) => Ok(false),
                Err(e) => bail!("{e}"),
            }),
        },
        Command {
            id: "grow".to_string(),
            desc: "Grows the current window the specified amount".to_string(),
            func: Box::new(|line, state: &mut AppState| {
                let amount = parse_number(state, line)?;
                exec_grow(state, amount)?;
                Ok(())
            }),

            apt: Box::new(|state: &AppState| match &state.selected_window() {
                Ok(Layout::Window(_, _, _)) => Ok(true),
                Ok(Layout::Split(_, _, _, _)) => Ok(false),
                Err(e) => bail!("{e}"),
            }),
        },
        Command {
            id: "shrink".to_string(),
            desc: "Shrink the current window the specified amount".to_string(),
            func: Box::new(|line, state: &mut AppState| {
                let amount = parse_number(state, line)?;
                exec_shrink(state, amount)?;
                Ok(())
            }),

            apt: Box::new(|state: &AppState| match &state.selected_window() {
                Ok(Layout::Window(_, _, _)) => Ok(true),
                Ok(Layout::Split(_, _, _, _)) => Ok(false),
                Err(e) => bail!("{e}"),
            }),
        },
    ]
}

struct SplitParam {
    page: Page,
    size: usize,
    dir: Direction,
}

fn parse_open(state: &AppState, line: &String) -> Result<SplitParam> {
    let tokens: Vec<&str> = line.split(" ").collect();

    if &tokens.len() < &2 {
        bail!("split: not enough parameters ({})", tokens.len());
    }

    let (page, count) = parse_page_def(state, &tokens)?;

    // Get Direction
    let dir = Direction::parse(tokens[count])?;

    let size = if count < (tokens.len() - 1) {
        let size_str = tokens[count + 1];
        size_str.to_string().parse::<usize>()?
    } else {
        if dir.horizontal() { 20 } else { 4 }
    };

    Ok(SplitParam { page, size, dir })
}

fn exec_open(state: &mut AppState, param: SplitParam) -> Result<()> {
    // Split Window
    let current_page = &state.selected_window()?;
    let new_split = Layout::Split(
        param.dir,
        param.size,
        Box::new(current_page.clone()),
        Box::new(Layout::Window(param.page, 0, 0)),
    );
    let new_layout = state.layout.replace_at(&state.lfocus, &new_split)?;
    state.layout = new_layout;

    // Adjust Focus
    state.lfocus = RWPath::Main(Box::new(state.lfocus.clone()));

    Ok(())
}

fn exec_close(state: &mut AppState) -> Result<()> {
    let (focus, page) = match &state.lfocus {
        RWPath::Start => bail!("Unable to close top level window"),
        RWPath::Side(next) => {
            info!("exec_close; focus is side");
            (
                next.as_ref(),
                RWPath::Main(Box::new(next.as_ref().clone()))
                    .reverse()
                    .extract(&state.layout)?
                    .clone(),
            )
        }
        RWPath::Main(next) => {
            info!("exec_close; focus is main");
            (
                next.as_ref(),
                RWPath::Side(Box::new(next.as_ref().clone()))
                    .reverse()
                    .extract(&state.layout)?
                    .clone(),
            )
        }
    };

    info!("exec_close: focus = {focus:?}");
    info!("exec_close: page  = {page}");

    let new_layout = state.layout.replace_at(&focus, &page)?;
    state.layout = new_layout;

    // Adjust Focus
    state.lfocus = focus.clone();

    Ok(())
}

pub fn get_window_aliases() -> Vec<(String, String)> {
    vec![]
}

fn exec_focus(state: &mut AppState, param: bool) -> Result<()> {
    info!("exec_focus: Setting focus to {param:?}");
    state.cycle_focus(&param)?;
    Ok(())
}

fn parse_number(_: &AppState, line: &str) -> Result<usize> {
    let tokens: Vec<&str> = line.split(" ").collect();

    if tokens.len() > 1 {
        bail!("Too many parameters, expected a number and nothing else");
    }

    match tokens[0].parse::<usize>() {
        Ok(n) => Ok(n),
        Err(e) => bail!("{e}"),
    }
}

pub fn exec_grow(state: &mut AppState, amount: usize) -> Result<()> {
    let path = state.lfocus.clone();

    match path {
        RWPath::Start => {
            // Do Nothing, at the top level
        }
        RWPath::Main(next) => {
            state.update_split_size(next.as_ref(), 0 - (amount as i32))?;
            // TODO
        }
        RWPath::Side(next) => {
            state.update_split_size(next.as_ref(), amount as i32)?;
        }
    }

    Ok(())
}

pub fn exec_shrink(state: &mut AppState, amount: usize) -> Result<()> {
    let path = state.lfocus.clone();

    match path {
        RWPath::Start => {
            // Do Nothing, at the top level
        }
        RWPath::Main(next) => {
            state.update_split_size(next.as_ref(), amount as i32)?;
            // TODO
        }
        RWPath::Side(next) => {
            state.update_split_size(next.as_ref(), 0 - (amount as i32))?;
        }
    }

    Ok(())
}
