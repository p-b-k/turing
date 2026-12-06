////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Data and logic to support tui lambda calc maniulation
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, List, ListState, Padding, Paragraph},
};
use std::time::SystemTime;

use crate::lambda::{path::LPath, term::Term};

#[derive(Debug, Clone, PartialEq)]
pub enum InputMode {
    Exit,
    Term,
    Cmd(String, usize),
    Menu,
}

#[derive(Debug, Clone)]
pub struct FreeVar {
    pub var: char,
    pub paths: Vec<LPath>,
}

#[derive(Debug, Clone)]
pub enum MenuItem {
    Dict,
    Hist,
    Vars,
    Var(FreeVar),
    Betas,
    Beta(LPath),
}

impl MenuItem {
    pub fn to_string(&self, state: &AppState) -> String {
        match self {
            Self::Dict => "Dictionary".to_string(),
            Self::Hist => "History".to_string(),
            Self::Vars => {
                let open = if state.vopen { '\u{2796}' } else { '\u{2795}' };
                format!("{open} Free Variables")
            }
            Self::Var(v) => format!("  {}", v.var),
            Self::Betas => {
                let open = if state.bopen { '\u{2796}' } else { '\u{2795}' };
                format!("{open} Betas")
            }
            Self::Beta(p) => format!("  {}", p),
        }
    }
}

#[derive(Debug)]
pub struct AppConfig {
    pub main_bg: Color,
    pub main_fg: Color,
    pub menu_hl: Color,
}

impl AppConfig {
    pub fn default() -> AppConfig {
        AppConfig {
            main_bg: Color::Rgb(43, 0, 21),
            main_fg: Color::Rgb(255, 225, 155),
            menu_hl: Color::LightGreen,
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum LogLevel {
    Error,
    Warn,
    Debug,
    Info,
}

#[derive(Debug, PartialEq, Clone)]
pub struct LogEntry {
    level: LogLevel,
    time: SystemTime,
    msg: String,
}

#[derive(Debug)]
pub struct AppState {
    pub cfg: AppConfig,
    pub mode: InputMode,
    pub term: Option<Term>,
    pub free_vars: Vec<FreeVar>,
    pub betas: Vec<LPath>,
    pub menu: Vec<MenuItem>,
    pub vopen: bool,
    pub bopen: bool,
    pub selected: usize,
    pub logs: Vec<LogEntry>,
}

impl AppState {
    pub fn new() -> AppState {
        let mut state = AppState {
            cfg: AppConfig::default(),
            mode: InputMode::Menu,
            term: None,
            free_vars: Vec::new(),
            betas: Vec::new(),
            menu: Vec::new(),
            vopen: false,
            bopen: false,
            selected: 0,
            logs: Vec::new(),
        };

        state.menu = list_available_menu_items(&state);

        state
    }

    pub fn demo() -> AppState {
        let free_var_y = FreeVar {
            var: 'y',
            paths: Vec::from([LPath::Left(Box::new(LPath::Body(Box::new(LPath::Right(
                Box::new(LPath::End),
            )))))]),
        };

        let free_var_a = FreeVar {
            var: 'a',
            paths: Vec::from([LPath::Right(Box::new(LPath::End))]),
        };

        let mut state = AppState {
            cfg: AppConfig::default(),
            mode: InputMode::Menu,
            term: Some(Term::parse("(\\x.xy)a").unwrap().as_ref().clone()),
            free_vars: Vec::from([free_var_y, free_var_a]),
            betas: Vec::from([LPath::End]),
            menu: Vec::new(),
            vopen: false,
            bopen: false,
            selected: 0,
            logs: Vec::new(),
        };

        state.menu = list_available_menu_items(&state);

        state
    }

    fn set_term(&mut self, term: &Term) -> Result<()> {
        self.term = Some(term.clone());
        Ok(())
    }

    fn sync_term(&mut self) -> Result<()> {
        match &self.term {
            Option::None => {
                self.free_vars = Vec::new();
                self.betas = Vec::new();
            }
            Option::Some(t) => {
                self.free_vars = get_free_paths(&t)?;
                self.betas = get_betas(&t)?;
            }
        }
        Ok(())
    }

    pub fn update(&mut self, term: &Term) -> Result<()> {
        self.set_term(term)?;
        self.sync_term()?;

        Ok(())
    }
    pub fn clear(&mut self) -> Result<()> {
        self.term = None;
        self.sync_term()?;
        Ok(())
    }

    pub fn move_down(&mut self, ammount: usize) {
        if self.selected + ammount < self.menu.len() {
            self.selected = self.selected + ammount;
        } else {
            self.selected = self.menu.len() - 1;
        }
    }

    pub fn move_up(&mut self, ammount: usize) {
        if self.selected > ammount {
            self.selected = self.selected - ammount;
        } else {
            self.selected = 0;
        }
    }

    pub fn toggle_menu_open_action(&mut self) {
        if self.mode == InputMode::Menu {
            let item = &self.menu[self.selected].clone();
            self.log(
                LogLevel::Info,
                format!("toggle menu item pressed on {item:?}",),
            );
            match item {
                MenuItem::Vars => {
                    self.log(
                        LogLevel::Info,
                        format!("Before Vars: vopen = {}", self.vopen),
                    );
                    self.vopen = !self.vopen;
                    self.log(
                        LogLevel::Info,
                        format!("After Vars: vopen = {}", self.vopen),
                    );
                }
                MenuItem::Betas => {
                    self.log(
                        LogLevel::Info,
                        format!("Before Betas: bopen = {}", self.bopen),
                    );
                    self.bopen = !self.bopen;
                    self.log(
                        LogLevel::Info,
                        format!("After Betas: bopen = {}", self.bopen),
                    );
                }
                _ => {
                    // DO NOTHING
                }
            }
        }
    }

    pub fn log(&mut self, level: LogLevel, msg: String) {
        self.logs.push(LogEntry {
            level: level,
            time: SystemTime::now(),
            msg: msg,
        });
    }
}

pub fn get_free_paths(term: &Term) -> Result<Vec<FreeVar>> {
    let mut vec: Vec<FreeVar> = Vec::new();

    walk_free_paths(term, &mut vec)?;

    Ok(vec)
}

fn walk_free_paths(_term: &Term, _vec: &mut Vec<FreeVar>) -> Result<()> {
    bail!("walk_free_paths: not implemented")
}

pub fn get_betas(term: &Term) -> Result<Vec<LPath>> {
    let mut vec: Vec<LPath> = Vec::new();

    walk_betas(term, &mut vec)?;

    Ok(vec)
}

pub fn walk_betas(_term: &Term, _vec: &mut Vec<LPath>) -> Result<()> {
    bail!("walk_betas: not implemented")
}

const MENU_ARROW: &str = "\u{1f449} ";

pub fn render_menu_box(state: &AppState, frame: &mut Frame, rect: &Rect) {
    let outline = Block::default()
        .borders(Borders::ALL)
        .title("Menu")
        .padding(Padding::left(1));
    let highlight = Style::default().fg(state.cfg.menu_hl);
    let mut list_state = ListState::default();
    list_state.select(Some(state.selected));

    let mut menu_items: Vec<String> = Vec::new();

    for x in &state.menu {
        menu_items.push(x.to_string(state));
    }

    let list = List::new(menu_items)
        .block(outline)
        .highlight_symbol(MENU_ARROW)
        .highlight_style(highlight);

    frame.render_stateful_widget(&list, *rect, &mut list_state);
}

pub fn render_control_box(frame: &mut Frame, rect: &Rect) {
    let border = Block::default()
        .borders(Borders::TOP | Borders::BOTTOM | Borders::LEFT)
        .padding(Padding::left(1));

    frame.render_widget(
        Paragraph::new("Info Area").left_aligned().block(border),
        *rect,
    );
}

const START_INFO: &str = "Type':help' for help";

pub fn render_cmdstat_box(state: &AppState, frame: &mut Frame, rect: &Rect) {
    match &state.mode {
        InputMode::Cmd(sofar, idx) => {
            let cmd_line = get_command_line_content(sofar, *idx);
            frame.render_widget(Paragraph::new(cmd_line.as_str()), *rect);
        }
        _ => {
            if state.logs.len() == 0 {
                frame.render_widget(Paragraph::new(START_INFO), *rect);
            } else {
                let entry = &state.logs[state.logs.len() - 1];
                frame.render_widget(Paragraph::new(entry.msg.clone()), *rect);
            }
        }
    }
}

fn get_command_line_content(sofar: &String, idx: usize) -> String {
    let body = if idx >= sofar.len() {
        format!("{sofar}_")
    } else {
        format!("{}{}{}", &sofar[0..idx], "*", &sofar[idx..])
    };

    let prompt = "=> ";
    format!("{prompt} {body}")
}

fn list_available_menu_items<'a>(state: &AppState) -> Vec<MenuItem> {
    let mut vec = Vec::new();

    vec.push(MenuItem::Dict);
    vec.push(MenuItem::Hist);

    vec.push(MenuItem::Vars);
    if state.vopen {
        for v in &state.free_vars {
            vec.push(MenuItem::Var(v.clone()));
        }
    }

    vec.push(MenuItem::Betas);
    if state.bopen {
        for b in &state.betas {
            vec.push(MenuItem::Beta(b.clone()));
        }
    }

    vec
}

pub fn handle_keypress(key: &KeyEvent, state: &mut AppState) -> Result<()> {
    match &mut state.mode {
        InputMode::Term => {
            match key.code {
                // TODO
                _ => state.mode = InputMode::Exit,
            }
        }
        InputMode::Menu => {
            // TODO
            match key.code {
                KeyCode::Char('q') => state.mode = InputMode::Exit,
                KeyCode::Char('j') => state.move_down(1),
                KeyCode::Char('k') => state.move_up(1),
                KeyCode::Char(':') => state.mode = InputMode::Cmd("".to_string(), 0),
                KeyCode::Char(' ') => state.toggle_menu_open_action(),
                _ => {
                    // Ignore any other output
                }
            }
        }
        InputMode::Cmd(_sofar, _idx) => {
            match key.code {
                // TODO
                _ => state.mode = InputMode::Exit,
            }
        }
        InputMode::Exit => {
            bail!("Can't get here -- input in Exit mode")
        }
    }

    Ok(())
}
