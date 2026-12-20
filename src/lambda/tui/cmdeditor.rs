////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Command Line Editor
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::Result;
use log::info;
use ratatui::{Frame, layout::Rect, widgets::Paragraph};

use crate::lambda::tui::state::{AppState, InputMode};

const START_INFO: &str = "Type':help' for help";

const PROMPT: &str = " \u{1f449} ";

fn get_command_line_content(sofar: &String, idx: usize) -> String {
    let body = if idx >= sofar.len() {
        format!("{sofar}_")
    } else {
        format!("{}{}{}", &sofar[0..idx], "*", &sofar[idx..])
    };

    format!("{PROMPT} {body}")
}

pub fn render_cmdstat_box(state: &AppState, frame: &mut Frame, rect: &Rect) -> Result<()> {
    info!("render_cmdstat_box: calling");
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
                let logs = &state.logs.lock().unwrap();
                let len = logs.len();
                let entry = &logs[len - 1];
                frame.render_widget(Paragraph::new(entry.msg.clone()), *rect);
            }
            Ok(())
        }
    }
}
