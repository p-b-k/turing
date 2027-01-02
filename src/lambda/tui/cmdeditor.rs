////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Command Line Editor
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use log::{info, trace};
use ratatui::{Frame, layout::Rect, widgets::Paragraph};

use crate::lambda::tui::{
    logs::level_icon,
    state::{AppEnv, AppState, InputMode, StateStatus},
};

const START_INFO: &str = "Type':help' for help";

// TODO: Remove leading space and use padding or smoething instead
const PROMPT: &str = " \u{1f449}";

fn get_command_line_content(sofar: &String, idx: usize) -> String {
    let body = if idx >= sofar.len() {
        format!("{sofar}_")
    } else {
        format!("{}{}{}", &sofar[0..idx], "*", &sofar[idx..])
    };

    format!("{PROMPT} {body}")
}

pub fn render_cmdstat_box(state: &AppState, frame: &mut Frame, rect: &Rect) -> Result<()> {
    match &state.mode {
        InputMode::Cmd(sofar, idx) => {
            let cmd_line = get_command_line_content(sofar, *idx);
            frame.render_widget(Paragraph::new(cmd_line.as_str()), *rect);
            Ok(())
        }
        _ => {
            if state.logs.lock().unwrap().len() == 0 {
                frame.render_widget(Paragraph::new(START_INFO), *rect);
            } else {
                let status = match &state.status {
                    StateStatus::Clean => format!(""),
                    StateStatus::Message(l, m) => format!(" {} {}", level_icon(l), m),
                };
                frame.render_widget(Paragraph::new(status), *rect);
            }
            Ok(())
        }
    }
}

pub fn cmd_handle_keypress(
    state: &mut AppState,
    env: &AppEnv,
    key: &KeyEvent,
    sofar: &String,
    index: usize,
) -> Result<()> {
    match (key.code, key.modifiers) {
        (KeyCode::Enter, KeyModifiers::NONE) => {
            state.mode = InputMode::Page;
            execute_command(state, env, sofar)?;
        }
        (KeyCode::Esc, KeyModifiers::NONE) => {
            state.mode = InputMode::Page;
        }
        (KeyCode::Backspace, KeyModifiers::NONE) => {
            if index > 0 {
                state.mode = delete_from(sofar, index - 1)?;
            }
        }
        (KeyCode::Delete, KeyModifiers::NONE) => {
            if index < sofar.chars().count() {
                state.mode = delete_from(sofar, index)?;
            }
        }
        (KeyCode::Char(c), KeyModifiers::NONE) => {
            if !c.is_control() {
                state.mode = insert_at(sofar, c, index)?;
            }
        }
        (KeyCode::Char(c), KeyModifiers::SHIFT) => {
            if !c.is_control() {
                state.mode = insert_at(sofar, c, index)?;
            }
        }
        _ => {
            // Do Nothing
        }
    }

    Ok(())
}

fn execute_command(state: &mut AppState, env: &AppEnv, line: &str) -> Result<()> {
    state.cmdhist.push(line.to_string());
    let (cmd_id, remainder) = split_cmd_line(line);

    trace!("execute_command, cmd_id = {cmd_id}");

    let cmd = env.reg.lookup(&cmd_id);
    match &cmd {
        Option::None => {
            info!("execute_command, {cmd_id} not found");
            bail!("Command [{cmd_id}] not defined")
        }
        Option::Some(cmd) => {
            trace!("execute_command, {cmd_id} found");
            // (cmd.func)(&remainder, state)
            if cmd.applicable(&state) {
                cmd.execute(state, &remainder)
            } else {
                bail!("Command [{cmd_id}] not applicable in this context")
            }
        }
    }
}

fn split_cmd_line(line: &str) -> (String, String) {
    let mut cmd = String::new();
    let mut index = 0;
    let mut pre_cmd = true;

    for x in line.chars() {
        if pre_cmd {
            if !x.is_whitespace() {
                pre_cmd = false;
                cmd.push(x);
            }
        } else {
            if x.is_whitespace() {
                break;
            } else {
                cmd.push(x);
            }
        }

        index = index + 1;
    }

    (cmd, line[index..].to_string().trim().to_string())
}

fn insert_at(source: &String, newchar: char, index: usize) -> Result<InputMode> {
    if index < source.chars().count() {
        let mut out = String::new();

        for (char_index, ch) in source.chars().enumerate() {
            if char_index == index {
                out.push(newchar);
            }

            out.push(ch);
        }

        Ok(InputMode::Cmd(out, index + 1))
    } else {
        let mut out = source.clone();
        out.push(newchar);
        Ok(InputMode::Cmd(out, index + 1))
    }
}

fn delete_from(source: &String, index: usize) -> Result<InputMode> {
    let mut out = String::new();

    for (char_index, ch) in source.chars().enumerate() {
        if char_index != index {
            out.push(ch);
        }
    }

    let new_index = if index < out.chars().count() {
        index
    } else {
        out.chars().count()
    };
    Ok(InputMode::Cmd(out, new_index))
}
