////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Layout logic
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::bail;

use crate::lambda::{
    term::Term,
    tui::{
        command::Command,
        layout::{Direction, Layout, RWPath},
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
            func: Box::new(|_, state: &mut AppState| {
                // Split Window
                let current_page = &state.selected_window()?;
                let new_split = Layout::Split(
                    Direction::West,
                    10,
                    Box::new(current_page.clone()),
                    Box::new(current_page.clone()),
                );
                let new_layout =
                    state
                        .layout
                        .replace_at(&state.lfocus, &RWPath::Start, &new_split)?;
                state.layout = new_layout;

                // Adjust Focus
                state.lfocus = RWPath::Main(Box::new(state.lfocus.clone()));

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
        // Command {
        //     id: "cmd-mode".to_string(),
        //     desc: "Put the application input mode to the command enter bar".to_string(),
        //     func: Box::new(|_, state: &mut AppState| {
        //         state.mode = InputMode::Cmd("".to_string(), 0);
        //         Ok(())
        //     }),
        // },
    ]
}
