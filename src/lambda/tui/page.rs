////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// GUI Terminal for lambda caclulating
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use log::Level;
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Paragraph},
};

use crate::lambda::{
    path::LPath,
    tui::{
        layout::RWPath,
        pages::logs::render_logs,
        state::{AppEnv, AppState, InputMode},
    },
};

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Help,
    Logs(Level, Option<String>),
    Hist,
    Term(LPath),
}

pub fn render_page_window(state: &AppState, frame: &mut Frame, rect: Rect) -> Result<()> {
    state
        .layout
        .render(state, frame, rect, &state.lfocus, RWPath::Start)?;

    Ok(())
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
            Self::Logs(level, filter) => render_logs(state, frame, &rect, block, *level, filter),
            _ => {
                let graph = Paragraph::new(format!("Page rendering not implemented: {self:?}"))
                    .block(block);
                frame.render_widget(graph, rect);
                Ok(())
            }
        }
    }

    pub fn to_name(&self) -> &str {
        match self {
            Self::Help => "Help",
            Self::Logs(_, _) => "Logs",
            Self::Hist => "History",
            Self::Term(_) => "Term Analyzer",
        }
    }
}

pub fn page_handle_keypress(state: &mut AppState, _: &AppEnv, key: &KeyEvent) -> Result {
    match (key.code, key.modifiers) {
        (KeyCode::Char(':'), KeyModifiers::NONE) => {
            state.mode = InputMode::Cmd("".to_string(), 0);
        }
        (KeyCode::Char('t'), KeyModifiers::NONE) => {
            let tstring = format!("{}", state.term);
            let len = tstring.chars().count();
            state.mode = InputMode::Term(tstring.clone(), tstring, len);
        }
        _ => {
            // Do Nothing
        }
    }

    Ok(())
}

pub fn parse_page_def(_: &AppState, tokens: &Vec<&str>) -> Result<(Page, usize)> {
    match tokens[0].to_lowercase().as_str() {
        "help" => Ok((Page::Help, 1)),
        "logs" => Ok((Page::Logs(Level::Warn, Option::None), 1)),
        "hist" => Ok((Page::Hist, 1)),
        "term" => Ok((Page::Term(LPath::End), 1)),
        _ => bail!("parse_page_def: undefined page type: {}", tokens[0]),
    }
}
