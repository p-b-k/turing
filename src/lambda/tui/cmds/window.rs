////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Window Management Commands
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};

use crate::lambda::tui::{
    command::Command,
    layout::{Direction, Layout, RWPath},
    page::Page,
    state::AppState,
};

use log::info;

pub fn get_window_commands() -> Vec<Command> {
    vec![
        Command {
            id: "split".to_string(),
            desc: "Split the currently active window".to_string(),
            func: Box::new(|line, state: &mut AppState| {
                let page = parse_split(state, line)?;
                exec_split(state, page)?;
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
    ]
}

struct SplitParam {
    page: Page,
    size: usize,
    dir: Direction,
}

fn parse_split(_: &AppState, line: &String) -> Result<SplitParam> {
    let tokens = line.split(" ");

    Ok(SplitParam {
        page: Page::Term,
        size: 20,
        dir: Direction::West,
    })
}

fn exec_split(state: &mut AppState, param: SplitParam) -> Result<()> {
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
