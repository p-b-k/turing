////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// GUI Terminal for lambda caclulating
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use log::{Level, error};
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Paragraph},
};
use regex::Regex;

use crate::lambda::{
    path::LPath,
    tui::{
        cmds::window::{exec_grow, exec_shrink},
        layout::{Layout, RWPath},
        pages::{
            history::{handle_hist_keypress, render_history},
            logs::{handle_log_keypress, render_logs},
            termnav::render_termnav,
        },
        state::{AppEnv, AppState, InputMode},
    },
};

#[derive(Clone, Debug)]
pub struct LogFilter {
    pub level: Level,
    pub topic: Option<Regex>,
    pub msg: Option<Regex>,
}

impl LogFilter {
    pub fn new() -> LogFilter {
        LogFilter {
            level: Level::Warn,
            topic: Option::None,
            msg: Option::None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Page {
    Help,
    Logs(LogFilter),
    Hist(usize),
    Term(LPath),
}

pub fn render_page_window(state: &AppState, frame: &mut Frame, rect: Rect) {
    match state
        .layout
        .render(state, frame, rect, &state.lfocus, RWPath::Start)
    {
        Ok(_) => {
            // Do Nothing
        }
        Err(e) => {
            error!("Error: {e}");
        }
    }
}

impl Page {
    pub fn render(
        &self,
        state: &AppState,
        frame: &mut Frame,
        rect: Rect,
        block: Block,
        _roff: usize,
        _coff: usize,
    ) -> Result<()> {
        match self {
            Self::Logs(filter) => render_logs(state, frame, &rect, block, filter),
            Self::Term(focus) => render_termnav(state, frame, &rect, block, focus),
            Self::Hist(index) => render_history(state, frame, &rect, block, *index),
            _ => {
                let graph = Paragraph::new(format!("Page rendering not implemented: {self:?}"))
                    .block(block);
                frame.render_widget(graph, rect);
                Ok(())
            }
        }
    }

    pub fn to_name(&self) -> String {
        match self {
            Self::Help => "Help".to_string(),
            Self::Logs(f) => format!("Logs [{:?}]", f.level),
            Self::Hist(_) => "History".to_string(),
            Self::Term(_) => "Term Analyzer".to_string(),
        }
    }

    pub fn handle_keypress(&self, state: &mut AppState, key: &KeyEvent) -> Result<()> {
        match self {
            Page::Logs(_) => {
                handle_log_keypress(state, key)?;
            }
            Page::Hist(index) => {
                handle_hist_keypress(state, *index, key)?;
            }
            _ => {
                // Do Nothing
            }
        }

        Ok(())
    }
}

pub fn page_handle_keypress(state: &mut AppState, _: &AppEnv, key: &KeyEvent) -> Result<()> {
    match (key.code, key.modifiers) {
        (KeyCode::Char(':'), KeyModifiers::NONE) => {
            state.mode = InputMode::Cmd("".to_string(), 0);
        }
        (KeyCode::Char('t'), KeyModifiers::NONE) => {
            let tstring = format!("{}", state.term);
            let len = tstring.chars().count();
            state.mode = InputMode::Term(tstring.clone(), tstring, len);
        }
        (KeyCode::Char('m'), KeyModifiers::NONE) => {
            if let Layout::Window(p, _, _) = state.focused_window()? {
                let index = match p {
                    Page::Help => 0,
                    Page::Logs(_) => 1,
                    Page::Hist(_) => 2,
                    Page::Term(_) => 3,
                };
                state.mode = InputMode::Menu(index);
            } else {
                bail!("Can't get here");
            }
        }
        (KeyCode::Tab, KeyModifiers::NONE) => {
            state.cycle_focus(&true)?;
        }
        (KeyCode::BackTab, KeyModifiers::SHIFT) => {
            state.cycle_focus(&false)?;
        }
        (KeyCode::Char('+'), KeyModifiers::NONE) => {
            exec_grow(state, 1)?;
        }
        (KeyCode::Char('-'), KeyModifiers::NONE) => {
            exec_shrink(state, 1)?;
        }
        _ => {
            let page = state.focused_window()?;
            match page {
                Layout::Window(page, _, _) => {
                    page.handle_keypress(state, key)?;
                }
                Layout::Split(_, _, _, _) => {
                    // Do Nothing
                }
            }
        }
    }

    Ok(())
}

pub fn parse_page_def(_: &AppState, tokens: &Vec<&str>) -> Result<(Page, usize)> {
    match tokens[0].to_lowercase().as_str() {
        "help" => Ok((Page::Help, 1)),
        "logs" => Ok((Page::Logs(LogFilter::new()), 1)),
        "hist" => Ok((Page::Hist(0), 1)),
        "term" => Ok((Page::Term(LPath::End), 1)),
        _ => bail!("parse_page_def: undefined page type: {}", tokens[0]),
    }
}
