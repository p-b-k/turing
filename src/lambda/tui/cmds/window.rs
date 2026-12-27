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
            id: "open".to_string(),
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
            func: Box::new(|line, state: &mut AppState| {
                // let dir = parse_focus(state, line)?;
                exec_focus(state, true)?;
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
    let new_layout = state
        .layout
        .replace_at(&state.lfocus, &RWPath::Start, &new_split)?;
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

    let new_layout = state.layout.replace_at(&focus, &RWPath::Start, &page)?;
    state.layout = new_layout;

    // Adjust Focus
    state.lfocus = focus.clone();

    Ok(())
}

pub fn get_window_aliases() -> Vec<(String, String)> {
    vec![]
}

// fn parse_focus(_: &AppState, line: &String) -> Result<Direction> {
//     let tokens: Vec<&str> = line.split(" ").collect();
//     if tokens.len() < 1 {
//         bail!("split: not enough parameters ({})", tokens.len());
//     }
//     let dir = Direction::parse(tokens[0])?;
//     Ok(dir)
// }

fn exec_focus(state: &mut AppState, param: bool) -> Result<()> {
    info!("exec_focus: Setting focus to {param:?}");
    state.cycle_focus(&param)?;
    Ok(())
}
