////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application State
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::time::SystemTime;

use color_eyre::eyre::{Result, bail};
use ratatui::style::Color;

use crate::lambda::{
    path::LPath,
    term::Term,
    tui::{
        logs::{LogEntry, LogLevel},
        menucontrol::{MenuItem, list_available_menu_items},
    },
};

#[derive(Debug, Clone)]
pub struct FreeVar {
    pub var: char,
    pub paths: Vec<LPath>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InputMode {
    Exit,
    Term(String, String, usize),
    Cmd(String, usize),
    Menu,
}
#[derive(Debug)]
pub struct AppConfig {
    pub main_bg: Color,
    pub main_fg: Color,
    pub menu_hl: Color,
    pub menu_bd: Color,
}

impl AppConfig {
    pub fn default() -> AppConfig {
        AppConfig {
            main_bg: Color::Rgb(43, 0, 21),
            main_fg: Color::Rgb(255, 225, 155),
            menu_hl: Color::LightGreen,
            menu_bd: Color::LightGreen,
        }
    }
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

        state.menu = list_available_menu_items(&mut state);

        state
    }

    const DEMO_EXPR: &str = "(\\x.xy)\\a.y(\\b.a)(bb)";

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
            term: Some(Term::parse(Self::DEMO_EXPR).unwrap().as_ref().clone()),
            free_vars: Vec::from([free_var_y, free_var_a]),
            betas: Vec::new(),
            menu: Vec::new(),
            vopen: false,
            bopen: false,
            selected: 0,
            logs: Vec::new(),
        };

        let term = &state.term.clone().unwrap();

        state.betas = get_betas(&term).unwrap();
        state.menu = list_available_menu_items(&mut state);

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
                    self.menu = list_available_menu_items(self);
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
                    self.menu = list_available_menu_items(self);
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

    pub fn current_menu_item(&self) -> &MenuItem {
        if self.selected < self.menu.len() {
            &self.menu[self.selected]
        } else {
            &self.menu[self.menu.len() - 1]
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum RPath {
    Start,
    Left(Box<RPath>),
    Right(Box<RPath>),
    Body(Box<RPath>),
}

impl RPath {
    fn reverse(&self) -> LPath {
        match self {
            Self::Start => LPath::End,
            Self::Left(prev) => LPath::Left(Box::new(prev.reverse())),
            Self::Right(prev) => LPath::Right(Box::new(prev.reverse())),
            Self::Body(prev) => LPath::Body(Box::new(prev.reverse())),
        }
    }
}

pub fn get_free_paths(term: &Term) -> Result<Vec<FreeVar>> {
    let mut vec: Vec<FreeVar> = Vec::new();

    // let free_vars = term.free();

    walk_free_paths(term, RPath::Start, &mut vec)?;

    Ok(vec)
}

fn walk_free_paths(_term: &Term, _path: RPath, _vec: &mut Vec<FreeVar>) -> Result<()> {
    bail!("walk_free_paths: not implemented")
}

pub fn get_betas(term: &Term) -> Result<Vec<LPath>> {
    let mut vec: Vec<LPath> = Vec::new();

    walk_betas(term, RPath::Start, &mut vec)?;

    Ok(vec)
}

fn term_type_name (term : &Term) -> &str {
     match term {
        Term::Appl(_, _) => "Application",
        Term::Abs(_,_) => "Abstraction",
        Term::Var(_) => "Variable",
        Term::Name(_) => "Name",
    }
}

fn walk_betas(term: &Term, path: RPath, vec: &mut Vec<LPath>) -> Result<()> {
    let desc = term_type_name(term);
    
    println!("walk_betas: term = {term} ({desc})");
    match term {
        Term::Var(_) => Ok(()),
        Term::Name(_) => Ok(()),
        Term::Appl(left, right) => {
            println!("walk_betas: Found an application: {left} ({}) to {right} ({})", term_type_name(left), term_type_name(right));
            println!("walk_betas (a): walking left branch {left} ({})", term_type_name(left));
            match left.as_ref() {
                Term::Abs(_, b) => {
                    // TODO: add to vec
                    let lpath = path.reverse();
                    println!("walk_betas: found lpath = {lpath}");
                    vec.push(lpath);
                    walk_betas(b.as_ref(), RPath::Body(Box::new(path.clone())), vec)?;
                }
                Term::Appl(l, r) => {
                    println!("walk_betas (b): walking left branch {l} ({})", term_type_name(l));
                    walk_betas(
                        left.as_ref(),
                        RPath::Left(Box::new(RPath::Left(Box::new(path.clone())))),
                        vec,
                    )?;
                    println!("walk_betas (b): walking right branch {r} ({})", term_type_name(r));
                    walk_betas(
                        r.as_ref(),
                        RPath::Left(Box::new(RPath::Right(Box::new(path.clone())))),
                        vec,
                    )?;
                }
                _ => {
                    // DO NOTHING
                }
            }
            println!("walk_betas (a): walking right branch {right} ({})", term_type_name(right));
            walk_betas(right.as_ref(), RPath::Right(Box::new(path.clone())), vec)?;
            Ok(())
        }
        Term::Abs(v, b) => {
          println!("walk_betas: walking abstraction of {v} over {b}");
          walk_betas(b.as_ref(), RPath::Body(Box::new(path)), vec)?;
          Ok(())
        } 
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_single_betas_test() -> Result<()> {
        // Simple one beta expression
        let input = "(\\x.xy)a";
        let term = Term::parse(&input).unwrap();
        let betas = get_betas(&term)?;
        assert_eq!(1, betas.len());
        assert_eq!(LPath::End, betas[0]);

        Ok(())
    }

    #[test]
    fn find_double_betas_test() -> Result<()> {
        // Simple one beta expression
        let input = "(\\x.xy)(\\a.y)a";
        let term = Term::parse(&input).unwrap();
        let betas = get_betas(&term)?;
        assert_eq!(2, betas.len());
        assert_eq!(LPath::End, betas[0]);

        Ok(())
    }
}
