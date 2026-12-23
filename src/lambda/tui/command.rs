////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Commands -- read by command or invoked on events
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use log::{error, warn};

use std::collections::HashMap;

use crate::lambda::tui::state::AppState;

type CommandFn = Box<dyn Fn(&String, &mut AppState) -> Result<()>>;
type ApplicableFn = Box<dyn Fn(&AppState) -> Result<bool>>;

pub struct Command {
    pub id: String,
    pub desc: String,
    pub func: CommandFn,
    pub apt: ApplicableFn,
}

impl Command {
    pub fn execute(&self, state: &mut AppState, line: &str) -> Result<()> {
        (self.func)(&line.to_string(), state)
    }

    pub fn applicable(&self, state: &AppState) -> bool {
        match (self.apt)(state) {
            Ok(b) => b,
            Err(e) => {
                error!("Unable to determine applicability of {}: {e}", self.id);
                false
            }
        }
    }
}

pub struct CommandReg {
    map: HashMap<String, Box<Command>>,
    aliases: HashMap<String, String>,
}

impl CommandReg {
    pub fn new() -> CommandReg {
        CommandReg {
            map: HashMap::new(),
            aliases: HashMap::new(),
        }
    }

    pub fn add(&mut self, cmd: Command, overwrite: bool) -> Result<()> {
        match (overwrite, self.map.contains_key(&cmd.id)) {
            (true, true) => {
                warn!("Overwriting command {}", cmd.id);
                self.map.insert(cmd.id.clone(), Box::new(cmd));
            }
            (true, false) => {
                self.map.insert(cmd.id.clone(), Box::new(cmd));
            }
            (false, true) => {
                bail!("Command {} already defined, not redefining", cmd.id);
            }
            (false, false) => {
                self.map.insert(cmd.id.clone(), Box::new(cmd));
            }
        }

        Ok(())
    }

    pub fn alias(&mut self, alias: &str, name: &str) -> Result<()> {
        if self.map.contains_key(&name.to_string()) {
            self.aliases.insert(alias.to_string(), name.to_string());
            Ok(())
        } else {
            bail!("Cannot alias {alias} to {name} as {name} is not defined")
        }
    }

    pub fn lookup(&self, name: &str) -> Option<&Box<Command>> {
        let id = if self.aliases.contains_key(&name.to_string()) {
            self.aliases.get(&name.to_string()).unwrap().clone()
        } else {
            name.to_string()
        };

        self.map.get(&id)
    }
}

pub fn always_apt(_: &AppState) -> Result<bool> {
    Ok(true)
}

#[cfg(test)]
mod tests {
    use crate::lambda::tui::state::InputMode;

    use super::*;

    #[test]
    fn quit_command_test() -> Result<()> {
        let quit = Command {
            id: "quit".to_string(),
            desc: "Exits the application".to_string(),
            func: Box::new(|_cmd, state: &mut AppState| {
                state.mode = InputMode::Exit;
                Ok(())
            }),
            apt: Box::new(always_apt),
        };

        let mut state = AppState::new();
        assert_eq!(InputMode::Page, state.mode);
        (quit.func)(&"".to_string(), &mut state)?;
        assert_eq!(InputMode::Exit, state.mode);

        Ok(())
    }

    #[test]
    fn cmd_reg_test() -> Result<()> {
        let mut reg = CommandReg::new();

        reg.add(
            Command {
                id: "c-1a".to_string(),
                desc: "Test".to_string(),
                func: Box::new(|_, _| Ok(())),
                apt: Box::new(always_apt),
            },
            true,
        )?;

        reg.add(
            Command {
                id: "c-1a".to_string(),
                desc: "Test".to_string(),
                func: Box::new(|_, _| Ok(())),
                apt: Box::new(always_apt),
            },
            true,
        )?;

        match reg.add(
            Command {
                id: "c-1a".to_string(),
                desc: "Test".to_string(),
                func: Box::new(|_, _| Ok(())),
                apt: Box::new(always_apt),
            },
            false,
        ) {
            Ok(_) => {
                assert_eq!(true, false);
            }
            Err(_) => {
                // Do Nothing
            }
        }

        reg.add(
            Command {
                id: "c-1b".to_string(),
                desc: "Test".to_string(),
                func: Box::new(|_, _| Ok(())),
                apt: Box::new(always_apt),
            },
            true,
        )?;

        reg.add(
            Command {
                id: "c-1c".to_string(),
                desc: "Test".to_string(),
                func: Box::new(|_, _| Ok(())),
                apt: Box::new(always_apt),
            },
            true,
        )?;

        reg.alias("q", "c-1c")?;

        match reg.lookup("q") {
            Option::Some(c) => {
                assert_eq!("c-1c", c.id);
            }
            Option::None => {
                assert_eq!(true, false);
            }
        }

        Ok(())
    }
}
