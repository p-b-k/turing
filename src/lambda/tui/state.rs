////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application State
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::sync::{Arc, Mutex};

use color_eyre::eyre::{Result, bail};
use crossterm::event::KeyEvent;
use log::{Level, trace, warn};
use ratatui::style::Color;

use crate::lambda::{
    dictionary::Dictionary,
    term::Term,
    tui::{
        cmdeditor::cmd_handle_keypress,
        command::CommandReg,
        layout::{Layout, RWPath},
        logs::LogEntry,
        menucontrol::menu_handle_keypress,
        page::{Page, page_handle_keypress},
        termeditor::term_handle_keypress,
    },
};

#[derive(Debug, Clone, PartialEq)]
pub enum InputMode {
    Exit,
    Term(String, String, usize),
    Cmd(String, usize),
    Page,
    Menu(usize),
    Query,
}

pub enum StateStatus {
    Clean,
    Message(Level, String),
}

impl InputMode {
    pub fn to_name(&self) -> &str {
        match self {
            Self::Exit => "exit",
            Self::Term(_, _, _) => "term",
            Self::Cmd(_, _) => "cmd",
            Self::Page => "page",
            Self::Menu(_) => "menu",
            Self::Query => "query",
        }
    }

    pub fn handle_keypress(
        &self,
        key: &KeyEvent,
        state: &mut AppState,
        env: &AppEnv,
    ) -> Result<()> {
        match state.mode.clone() {
            Self::Exit => bail!(
                "handle_keypress: Can't get here (state = {})",
                self.to_name()
            ),
            Self::Cmd(line, index) => {
                cmd_handle_keypress(state, env, key, &line, index)?;
            }
            Self::Term(orig, sofar, index) => {
                term_handle_keypress(state, env, key, &orig, &sofar, index)?;
            }
            Self::Page => {
                page_handle_keypress(state, env, key)?;
            }
            Self::Menu(index) => {
                menu_handle_keypress(state, env, key, index)?;
            }
            _ => {
                warn!("handle_keypress: not implemented for {}", self.to_name());
            }
        }

        Ok(())
    }
}

#[derive(Debug)]
pub struct AppConfig {
    pub main_bg: Color,
    pub main_fg: Color,
    pub menu_hl: Color,
    pub menu_bd: Color,
    pub term_hl: Color,
    pub beta_bg: Color,
    pub beta_fg: Color,
    pub beta_hl: Color,
    pub beta_vl: Color,
}

impl AppConfig {
    pub fn default() -> AppConfig {
        AppConfig {
            main_bg: Color::Rgb(43, 0, 21),
            main_fg: Color::Rgb(255, 225, 155),
            menu_hl: Color::LightGreen,
            menu_bd: Color::LightGreen,
            term_hl: Color::LightBlue,
            beta_bg: Color::Rgb(42, 0, 21),
            beta_fg: Color::Rgb(155, 155, 55),
            beta_hl: Color::Rgb(255, 255, 55),
            beta_vl: Color::Rgb(0, 255, 0),
        }
    }
}

pub struct AppEnv {
    pub reg: CommandReg,
}

impl AppEnv {
    pub fn new() -> AppEnv {
        AppEnv {
            reg: CommandReg::new(),
        }
    }
}

pub struct AppState {
    pub cfg: AppConfig,
    pub term: Term,
    // pub tfocus: LPath,
    pub layout: Layout,
    pub lfocus: RWPath,
    pub mode: InputMode,
    pub logs: Arc<Mutex<Vec<LogEntry>>>,
    pub hist: Vec<Term>,
    pub dict: Dictionary,
    pub status: StateStatus,
}

impl AppState {
    pub fn new() -> AppState {
        let state = AppState {
            cfg: AppConfig::default(),
            term: Term::parse("x").unwrap().as_ref().clone(),
            layout: Layout::Window(Page::Help, 0, 0),
            lfocus: RWPath::Start,
            mode: InputMode::Page,
            logs: Arc::new(Mutex::new(Vec::new())),
            hist: Vec::new(),
            dict: Dictionary::new(),
            status: StateStatus::Clean,
        };

        state
    }

    pub fn update(&mut self, term: &Term) -> Result<()> {
        self.term = term.clone();

        Ok(())
    }

    pub fn clear_logs(&mut self) -> Result<()> {
        let mut vec = self.logs.lock().unwrap();

        vec.clear();

        Ok(())
    }

    pub fn get_logs<F>(&self, max: usize, filter: F) -> Vec<LogEntry>
    where
        F: Fn(&LogEntry) -> bool,
    {
        let mut out = Vec::new();

        let vec = self.logs.lock().unwrap();

        let mut cnt: usize = 0;

        for x in vec.iter().rev() {
            if cnt < max {
                if filter(x) {
                    out.push(x.clone());
                    cnt = cnt + 1;
                }
            } else {
                break;
            }
        }

        out
    }

    pub fn update_split_size(&mut self, path: &RWPath, amount: i32) -> Result<()> {
        // TODO
        let old_split = path.reverse().extract(&self.layout)?;
        let new_split = match &old_split {
            Layout::Window(_, _, _) => {
                bail!("update_split_size: can't get here");
            }
            Layout::Split(dir, size, main, side) => {
                let bound_amount: usize = if *size as i32 + amount < 0 {
                    0
                } else {
                    (*size as i32 + amount) as usize
                };
                Layout::Split(dir.clone(), bound_amount, main.clone(), side.clone())
            }
        };

        self.layout = self.layout.replace_at(path, &new_split)?;

        Ok(())
    }

    pub fn selected_window(&self) -> Result<Layout> {
        Ok(self.lfocus.reverse().extract(&self.layout)?.clone())
    }

    pub fn clear_status(&mut self) {
        self.status = StateStatus::Clean;
    }

    pub fn set_status(&mut self, level: Level, msg: String) {
        self.status = StateStatus::Message(level, msg);
    }

    pub fn cycle_focus(&mut self, forward: &bool) -> Result<()> {
        let pages = self.layout.pages()?;

        trace!("AppState::cycle_focus: pages = {pages:?}");

        let mut index = 0;
        while pages[index] != self.lfocus {
            index = index + 1;
        }

        trace!("AppState::cycle_focus: after matching, index = {index}");

        let path = if *forward {
            if index < pages.len() - 1 {
                pages[index + 1].clone()
            } else {
                pages[0].clone()
            }
        } else {
            if index == 0 {
                pages[pages.len() - 1].clone()
            } else {
                pages[index - 1].clone()
            }
        };

        self.lfocus = path;

        Ok(())
    }
}
