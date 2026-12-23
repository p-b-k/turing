////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Core Commands
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use crate::lambda::{
    term::Term,
    tui::{
        command::{Command, always_apt},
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
            apt: Box::new(always_apt),
        },
        Command {
            id: "set-term".to_string(),
            desc: "Put the application input mode to the command enter bar".to_string(),
            func: Box::new(|line, state: &mut AppState| {
                let term = Term::parse(line)?;
                state.update(term.as_ref())?;
                Ok(())
            }),
            apt: Box::new(always_apt),
        },
    ]
}

pub fn get_core_aliases() -> Vec<(String, String)> {
    vec![("q".to_string(), "quit".to_string())]
}
