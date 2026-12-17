////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application State
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::sync::{Arc, Mutex};

use log::{Level, debug, info};

use color_eyre::eyre::Result;
use ratatui::style::Color;
use std::fmt::{Display, Formatter, Result as FmtResult};

use crate::lambda::{
    path::LPath,
    term::Term,
    tui::{
        logs::LogEntry,
        menucontrol::{MenuItem, list_available_menu_items},
    },
};

const DEMO_EXPR: &str = "((\\x.xy)c)((\\a.y)(aba))";

#[derive(Debug, Clone, PartialEq)]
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

#[derive(Debug)]
pub struct AppState {
    pub cfg: AppConfig,
    pub mode: InputMode,
    pub term: Term,
    pub free_vars: Vec<FreeVar>,
    pub betas: Vec<LPath>,
    pub menu: Vec<MenuItem>,
    pub menu_active: bool,
    pub vopen: bool,
    pub bopen: bool,
    pub selected: usize,
    pub logs: Arc<Mutex<Vec<LogEntry>>>,
    pub log_level: Level,
    pub history: Vec<Term>,
    pub hist_selected: usize,
}

impl AppState {
    pub fn new() -> AppState {
        let mut state = AppState {
            cfg: AppConfig::default(),
            mode: InputMode::Menu,
            term: Term::parse("x").unwrap().as_ref().clone(),
            free_vars: Vec::new(),
            betas: Vec::new(),
            menu: Vec::new(),
            menu_active: false,
            vopen: false,
            bopen: false,
            selected: 0,
            logs: Arc::new(Mutex::new(Vec::new())),
            log_level: Level::Warn,
            history: Vec::new(),
            hist_selected: 0,
        };

        state.history = Vec::from([state.term.clone()]);
        state.menu = list_available_menu_items(&mut state);

        state
    }

    pub fn demo() -> AppState {
        let mut state = AppState::new();

        state.term = Term::parse(DEMO_EXPR).unwrap().as_ref().clone();
        state.sync_term().unwrap();
        state.menu = list_available_menu_items(&mut state);
        state.history = Vec::from([state.term.clone()]);
        state.log_level = Level::Info;

        state
    }

    pub fn sync(&mut self) {
        let old_menu_item = &self.current_menu_item().clone();
        self.sync_term().unwrap();
        self.menu = list_available_menu_items(self);
        self.sync_menu_item(old_menu_item);
    }

    fn set_term(&mut self, term: &Term) -> Result<()> {
        self.term = term.clone();
        Ok(())
    }

    pub fn sync_term(&mut self) -> Result<()> {
        self.free_vars = get_free_paths(&self.term)?;
        self.betas = get_betas(&self.term)?;
        Ok(())
    }

    fn sync_menu_item(&mut self, item: &MenuItem) {
        match item {
            MenuItem::Vars => {
                let mut set = false;
                for i in 0..self.menu.len() {
                    if &self.menu[i] == item {
                        self.selected = i;
                        set = true;
                        break;
                    }
                }

                if !set {
                    for i in 0..self.menu.len() {
                        if &self.menu[i] == &MenuItem::Logs {
                            self.selected = i;
                            break;
                        }
                    }
                }
            }
            MenuItem::Betas => {
                let mut set = false;
                for i in 0..self.menu.len() {
                    if &self.menu[i] == item {
                        self.selected = i;
                        set = true;
                        break;
                    }
                }

                if !set {
                    for i in 0..self.menu.len() {
                        if &self.menu[i] == &MenuItem::Logs {
                            self.selected = i;
                            break;
                        }
                    }
                }
            }
            MenuItem::Var(_) => {
                let mut set = false;
                for i in 0..self.menu.len() {
                    if &self.menu[i] == item {
                        self.selected = i;
                        set = true;
                        break;
                    }
                }

                if !set {
                    for i in 0..self.menu.len() {
                        if &self.menu[i] == &MenuItem::Vars {
                            self.selected = i;
                            set = true;
                            break;
                        }
                    }
                }

                if !set {
                    for i in 0..self.menu.len() {
                        if &self.menu[i] == &MenuItem::Logs {
                            self.selected = i;
                            break;
                        }
                    }
                }
            }
            MenuItem::Beta(_) => {
                let mut set = false;
                for i in 0..self.menu.len() {
                    if &self.menu[i] == item {
                        self.selected = i;
                        set = true;
                        break;
                    }
                }

                if !set {
                    for i in 0..self.menu.len() {
                        if &self.menu[i] == &MenuItem::Betas {
                            self.selected = i;
                            set = true;
                            break;
                        }
                    }
                }

                if !set {
                    for i in 0..self.menu.len() {
                        if &self.menu[i] == &MenuItem::Logs {
                            self.selected = i;
                            break;
                        }
                    }
                }
            }
            _ => {
                for i in 0..self.menu.len() {
                    if &self.menu[i] == item {
                        self.selected = i;
                        break;
                    }
                }
            }
        }
    }

    pub fn update(&mut self, term: &Term) -> Result<()> {
        self.set_term(term)?;
        self.sync();
        self.append_to_history(term.clone());

        Ok(())
    }

    pub fn menu_move_down(&mut self, amount: usize) {
        if self.selected + amount < self.menu.len() {
            self.selected = self.selected + amount;
        } else {
            self.selected = self.menu.len() - 1;
        }
    }

    pub fn hist_move_up(&mut self, amount: usize) {
        if self.hist_selected > amount {
            self.hist_selected = self.hist_selected - amount;
        } else {
            self.hist_selected = 0;
        }
    }

    pub fn hist_move_down(&mut self, amount: usize) {
        if self.hist_selected + amount < self.history.len() {
            self.hist_selected = self.hist_selected + amount;
        } else {
            self.hist_selected = self.history.len() - 1;
        }
    }

    pub fn term_move_right(&mut self, amount: usize) {
        match &self.mode {
            InputMode::Term(orig, sofar, index) => {
                let len = sofar.chars().count();
                if index + amount < len {
                    // TODO: See if this can be updated in place
                    self.mode = InputMode::Term(orig.clone(), sofar.clone(), index + amount);
                } else {
                    self.mode = InputMode::Term(orig.clone(), sofar.clone(), len);
                }
            }
            _ => {
                // Do Nothing
            }
        }
    }

    pub fn term_move_left(&mut self, amount: usize) {
        match &self.mode {
            InputMode::Term(orig, sofar, index) => {
                if *index > amount {
                    // TODO: See if this can be updated in place
                    self.mode = InputMode::Term(orig.clone(), sofar.clone(), index - amount);
                } else {
                    self.mode = InputMode::Term(orig.clone(), sofar.clone(), 0);
                }
            }
            _ => {
                // Do Nothing
            }
        }
    }

    pub fn menu_move_up(&mut self, ammount: usize) {
        if self.selected > ammount {
            self.selected = self.selected - ammount;
        } else {
            self.selected = 0;
        }
    }

    pub fn append_to_history(&mut self, term: Term) {
        if self.history.len() == 0 || term != self.history[self.history.len() - 1] {
            self.history.push(term);

            // keep the selected row the same, unless it's the first row
            if self.hist_selected > 0 {
                self.hist_selected = self.hist_selected + 1;
            }
        }
    }

    pub fn current_history(&self) -> Term {
        self.history[self.history.len() - (1 + self.hist_selected)].clone()
    }

    pub fn delete_history(&mut self, index: usize) {
        self.history.remove(index);
        if self.history.len() == 0 {
            self.history = Vec::from([self.term.clone()]);
            self.hist_selected = 0;
        } else if !(self.hist_selected < self.history.len()) {
            info!(
                "delete_history: setting hist selelcted to {} from {}",
                self.hist_selected,
                self.history.len() - 1
            );
            self.hist_selected = self.history.len() - 1;
        }
    }

    pub fn move_hist_up(&mut self, amount: usize) -> Result<()> {
        info!("move_hist_up: called with {amount}");
        if self.hist_selected < amount {
            self.hist_selected = 0;
        } else {
            self.hist_selected = self.hist_selected - amount;
        }

        Ok(())
    }

    pub fn move_hist_down(&mut self, amount: usize) -> Result<()> {
        info!("move_hist_down: called with {amount}");
        if self.hist_selected + amount < self.history.len() {
            self.hist_selected = self.hist_selected + amount;
        } else {
            self.hist_selected = self.history.len() - 1;
        }

        Ok(())
    }

    pub fn toggle_menu_open_action(&mut self) {
        if self.mode == InputMode::Menu {
            let item = &self.menu[self.selected].clone();
            debug!("toggle menu item pressed on {item:?}",);
            match item {
                MenuItem::Vars => {
                    debug!("Before Vars: vopen = {}", self.vopen);
                    self.vopen = !self.vopen;
                    self.menu = list_available_menu_items(self);
                    debug!("After Vars: vopen = {}", self.vopen);
                }
                MenuItem::Betas => {
                    debug!("Before Betas: bopen = {}", self.bopen);
                    self.bopen = !self.bopen;
                    self.menu = list_available_menu_items(self);
                    debug!("After Betas: bopen = {}", self.bopen);
                }
                _ => {
                    // DO NOTHING
                }
            }
        }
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

    pub fn current_menu_item(&self) -> &MenuItem {
        if self.selected < self.menu.len() {
            &self.menu[self.selected]
        } else {
            &self.menu[self.menu.len() - 1]
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RPath {
    Start,
    Left(Box<RPath>),
    Right(Box<RPath>),
    Body(Box<RPath>),
}

fn as_string(path: &RPath) -> String {
    match path {
        RPath::Start => format!(""),
        RPath::Body(n) => format!("b{}", as_string(n.as_ref())),
        RPath::Left(n) => format!("l{}", as_string(n.as_ref())),
        RPath::Right(n) => format!("r{}", as_string(n.as_ref())),
    }
}

impl Display for RPath {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}", as_string(self))
    }
}

impl RPath {
    pub fn reverse(&self) -> LPath {
        Self::reverse_walk(&self, LPath::End)
    }

    fn reverse_walk(&self, sofar: LPath) -> LPath {
        // eprintln!("reverse_walk: sofar = {sofar}");
        match self {
            Self::Start => sofar,
            Self::Left(prev) => prev.reverse_walk(LPath::Left(Box::new(sofar))),
            Self::Right(prev) => prev.reverse_walk(LPath::Right(Box::new(sofar))),
            Self::Body(prev) => prev.reverse_walk(LPath::Body(Box::new(sofar))),
        }
    }
}

pub fn get_free_paths(term: &Term) -> Result<Vec<FreeVar>> {
    let mut vec: Vec<FreeVar> = Vec::new();

    let free_vars = term.free();

    for x in free_vars {
        let mut rpaths: Vec<RPath> = Vec::new();

        walk_free_paths(x, term, RPath::Start, &mut rpaths)?;

        vec.push(FreeVar {
            var: x,
            paths: rpaths.iter().map(RPath::reverse).collect(),
        });
    }

    Ok(vec)
}

fn walk_free_paths(c: char, term: &Term, path: RPath, rpaths: &mut Vec<RPath>) -> Result<()> {
    match term {
        Term::Name(_) => {
            // Do Nothing
        }
        Term::Var(v) => {
            if *v == c {
                rpaths.push(path.clone());
            }
        }
        Term::Abs(v, b) => {
            if *v != c {
                walk_free_paths(c, b, RPath::Body(Box::new(path)), rpaths)?;
            }
        }
        Term::Appl(l, r) => {
            walk_free_paths(c, l, RPath::Left(Box::new(path.clone())), rpaths)?;
            walk_free_paths(c, r, RPath::Right(Box::new(path)), rpaths)?;
        }
    }

    Ok(())
}

pub fn get_betas(term: &Term) -> Result<Vec<LPath>> {
    let mut vec: Vec<LPath> = Vec::new();

    walk_betas(term, RPath::Start, &mut vec)?;

    Ok(vec)
}

fn walk_betas(term: &Term, path: RPath, vec: &mut Vec<LPath>) -> Result<()> {
    // eprintln!("walk_betas: path = {path}, term = {term}");
    // eprintln!("walk_betas: vec = {vec:?}");
    match term {
        Term::Var(_) => Ok(()),
        Term::Name(_) => Ok(()),
        Term::Appl(left, right) => {
            match left.as_ref() {
                Term::Abs(_, b) => {
                    // eprintln!("walk_betas: pushing {}", path.reverse());
                    // eprintln!("walk_betas: extracted value: {}", term);
                    vec.push(path.reverse());

                    let lpath = RPath::Body(Box::new(RPath::Left(Box::new(path.clone()))));
                    walk_betas(b.as_ref(), lpath, vec)?;
                }
                Term::Appl(_, _) => {
                    walk_betas(left.as_ref(), RPath::Left(Box::new(path.clone())), vec)?;
                }
                _ => {
                    // DO NOTHING
                }
            }
            walk_betas(right.as_ref(), RPath::Right(Box::new(path.clone())), vec)?;
            Ok(())
        }
        Term::Abs(_, b) => {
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
        let input = "(\\x.xy)c((\\a.y)a)";
        let term = Term::parse(&input).unwrap();
        let betas = get_betas(&term)?;
        assert_eq!(2, betas.len());
        let path1 = LPath::Left(Box::new(LPath::End));
        println!(
            "path 1 : {term} / {path1} = {}",
            path1.extract(term.as_ref())?
        );
        assert_eq!(path1, betas[0]);

        let path2 = LPath::Right(Box::new(LPath::End));
        println!(
            "path 2 : {term} / {path2} = {}",
            path2.extract(term.as_ref())?
        );
        assert_eq!(path2, betas[1]);

        // Fail for output
        assert_eq!(term, Term::parse(input)?);
        // assert_eq!("Yes", "No");

        Ok(())
    }

    #[test]
    fn find_recursive_test() -> Result<()> {
        // Simple one beta expression
        let input = "(\\f.(\\x.f(xx))\\x.f(xx))a";
        let term = Term::parse(&input).unwrap();

        // potential beta
        assert_eq!(
            Term::parse("(\\f.(\\x.f(xx))\\x.f(xx))a")?.as_ref(),
            &LPath::parse("")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("\\f.(\\x.f(xx))\\x.f(xx)")?.as_ref(),
            &LPath::parse("l")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("f")?.as_ref(),
            &LPath::parse("lv")?.extract(term.as_ref())?
        );
        // potential beta
        assert_eq!(
            Term::parse("(\\x.f(xx))\\x.f(xx)")?.as_ref(),
            &LPath::parse("lb")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("\\x.f(xx)")?.as_ref(),
            &LPath::parse("lbl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("x")?.as_ref(),
            &LPath::parse("lblv")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("f(xx)")?.as_ref(),
            &LPath::parse("lblb")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("f")?.as_ref(),
            &LPath::parse("lblbl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("xx")?.as_ref(),
            &LPath::parse("lblbr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("x")?.as_ref(),
            &LPath::parse("lblbrl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("x")?.as_ref(),
            &LPath::parse("lblbrr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("\\x.f(xx)")?.as_ref(),
            &LPath::parse("lbr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("x")?.as_ref(),
            &LPath::parse("lbrv")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("f(xx)")?.as_ref(),
            &LPath::parse("lbrb")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("f")?.as_ref(),
            &LPath::parse("lbrbl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("xx")?.as_ref(),
            &LPath::parse("lbrbr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("x")?.as_ref(),
            &LPath::parse("lbrbrl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("x")?.as_ref(),
            &LPath::parse("lbrbrr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("a")?.as_ref(),
            &LPath::parse("r")?.extract(term.as_ref())?
        );

        let betas = get_betas(&term)?;
        assert_eq!(2, betas.len());
        let path1 = LPath::End;
        let path2 = LPath::Left(Box::new(LPath::Body(Box::new(LPath::End))));

        println!(
            "path 1 : {term} / {path1} = {}",
            path1.extract(term.as_ref())?
        );
        assert_eq!(path1, betas[0]);

        println!("path 2 : {term} / {path2}");
        println!("path 2 :  resolves to {}", path2.extract(term.as_ref())?);
        println!("path 2 : expected path = {path2}");
        println!("path 2 : actual path = {}", betas[1]);
        assert_eq!(path2, betas[1]);

        // Fail for output
        // assert_eq!("Yes", "No");

        Ok(())
    }

    #[test]
    fn check_failing_test() -> Result<()> {
        // Simple one beta expression
        let input = "(\\x.xy)c((\\a.y)a)\\c.bc(abc)";
        let term = Term::parse(&input).unwrap();

        // Test Extraction
        assert_eq!(
            Term::parse(input)?.as_ref(),
            &LPath::parse("")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("(\\x.xy)c((\\a.y)a)")?.as_ref(),
            &LPath::parse("l")?.extract(term.as_ref())?
        );
        // beta available
        assert_eq!(
            Term::parse("(\\x.xy)c")?.as_ref(),
            &LPath::parse("ll")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("\\x.xy")?.as_ref(),
            &LPath::parse("lll")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("x")?.as_ref(),
            &LPath::parse("lllv")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("xy")?.as_ref(),
            &LPath::parse("lllb")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("x")?.as_ref(),
            &LPath::parse("lllbl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("y")?.as_ref(),
            &LPath::parse("lllbr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("c")?.as_ref(),
            &LPath::parse("llr")?.extract(term.as_ref())?
        );
        // beta available
        assert_eq!(
            Term::parse("(\\a.y)a")?.as_ref(),
            &LPath::parse("lr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("\\a.y")?.as_ref(),
            &LPath::parse("lrl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("a")?.as_ref(),
            &LPath::parse("lrlv")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("y")?.as_ref(),
            &LPath::parse("lrlb")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("a")?.as_ref(),
            &LPath::parse("lrr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("\\c.bc(abc)")?.as_ref(),
            &LPath::parse("r")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("c")?.as_ref(),
            &LPath::parse("rv")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("bc(abc)")?.as_ref(),
            &LPath::parse("rb")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("bc")?.as_ref(),
            &LPath::parse("rbl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("b")?.as_ref(),
            &LPath::parse("rbll")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("c")?.as_ref(),
            &LPath::parse("rblr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("abc")?.as_ref(),
            &LPath::parse("rbr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("ab")?.as_ref(),
            &LPath::parse("rbrl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("a")?.as_ref(),
            &LPath::parse("rbrll")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("b")?.as_ref(),
            &LPath::parse("rbrlr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("c")?.as_ref(),
            &LPath::parse("rbrr")?.extract(term.as_ref())?
        );

        // Now test betas
        let betas = get_betas(&term)?;
        assert_eq!(2, betas.len());
        let path1 = LPath::parse("ll")?;
        let path2 = LPath::parse("lr")?;

        println!(
            "path 1 : {term} / {path1} = {}",
            path1.extract(term.as_ref())?
        );
        assert_eq!(path1.as_ref(), &betas[0]);

        println!("path 2 : {term} / {path2}");
        println!("path 2 :  resolves to {}", path2.extract(term.as_ref())?);
        println!("path 2 : expected path = {path2}");
        println!("path 2 : actual path = {}", betas[1]);
        assert_eq!(path2.as_ref(), &betas[1]);

        // Fail for output
        // assert_eq!("Yes", "No");

        Ok(())
    }

    #[test]
    fn a_parse_test() -> Result<()> {
        let term = Term::parse("a")?;

        assert_eq!(term.as_ref(), &LPath::parse("")?.extract(term.as_ref())?);

        Ok(())
    }

    #[test]
    fn ab_parse_test() -> Result<()> {
        let term = Term::parse("ab")?;
        assert_eq!(
            Term::parse("ab")?.as_ref(),
            &LPath::parse("")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("a")?.as_ref(),
            &LPath::parse("l")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("b")?.as_ref(),
            &LPath::parse("r")?.extract(term.as_ref())?
        );

        Ok(())
    }

    #[test]
    fn abc_parse_test() -> Result<()> {
        let term = Term::parse("abc")?;
        assert_eq!(
            Term::parse("abc")?.as_ref(),
            &LPath::parse("")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("ab")?.as_ref(),
            &LPath::parse("l")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("c")?.as_ref(),
            &LPath::parse("r")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("a")?.as_ref(),
            &LPath::parse("ll")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("b")?.as_ref(),
            &LPath::parse("lr")?.extract(term.as_ref())?
        );

        Ok(())
    }

    #[test]
    fn la_bc_parse_test() -> Result<()> {
        let term = Term::parse("\\a.bc")?;
        assert_eq!(
            Term::parse("\\a.bc")?.as_ref(),
            &LPath::parse("")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("a")?.as_ref(),
            &LPath::parse("v")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("bc")?.as_ref(),
            &LPath::parse("b")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("b")?.as_ref(),
            &LPath::parse("bl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("c")?.as_ref(),
            &LPath::parse("br")?.extract(term.as_ref())?
        );

        Ok(())
    }

    #[test]
    fn la_bcd_parse_test() -> Result<()> {
        let term = Term::parse("\\a.bcd")?;
        assert_eq!(
            Term::parse("\\a.bcd")?.as_ref(),
            &LPath::parse("")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("a")?.as_ref(),
            &LPath::parse("v")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("bcd")?.as_ref(),
            &LPath::parse("b")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("bc")?.as_ref(),
            &LPath::parse("bl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("d")?.as_ref(),
            &LPath::parse("br")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("b")?.as_ref(),
            &LPath::parse("bll")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("c")?.as_ref(),
            &LPath::parse("blr")?.extract(term.as_ref())?
        );

        Ok(())
    }

    #[test]
    fn xla_bcd_parse_test() -> Result<()> {
        let term = Term::parse("x\\a.bcd")?;
        assert_eq!(
            Term::parse("x\\a.bcd")?.as_ref(),
            &LPath::parse("")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("x")?.as_ref(),
            &LPath::parse("l")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("\\a.bcd")?.as_ref(),
            &LPath::parse("r")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("a")?.as_ref(),
            &LPath::parse("rv")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("bcd")?.as_ref(),
            &LPath::parse("rb")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("bc")?.as_ref(),
            &LPath::parse("rbl")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("d")?.as_ref(),
            &LPath::parse("rbr")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("b")?.as_ref(),
            &LPath::parse("rbll")?.extract(term.as_ref())?
        );
        assert_eq!(
            Term::parse("c")?.as_ref(),
            &LPath::parse("rblr")?.extract(term.as_ref())?
        );

        Ok(())
    }

    #[test]
    fn rpath_reverse_test() -> Result<()> {
        let rpath = RPath::Left(Box::new(RPath::Left(Box::new(RPath::Right(Box::new(
            RPath::Start,
        ))))));
        let lpath = LPath::parse("rll")?;

        assert_eq!(&rpath.reverse(), lpath.as_ref());

        Ok(())
    }
}

pub fn replace_with(term: &Term, path: &LPath, new_term: Term) -> Result<Term> {
    rec_replace_with(term, path, new_term, RPath::Start)
}

pub fn rec_replace_with(term: &Term, path: &LPath, new_term: Term, rpath: RPath) -> Result<Term> {
    let lpath = rpath.reverse();

    if lpath == *path {
        Ok(new_term)
    } else {
        match term {
            Term::Var(v) => Ok(Term::Var(*v)),
            Term::Name(n) => Ok(Term::Name(*n)),
            Term::Appl(l, r) => Ok(Term::Appl(
                Box::new(rec_replace_with(
                    l,
                    path,
                    new_term.clone(),
                    RPath::Left(Box::new(rpath.clone())),
                )?),
                Box::new(rec_replace_with(
                    r,
                    path,
                    new_term,
                    RPath::Right(Box::new(rpath)),
                )?),
            )),
            Term::Abs(v, b) => Ok(Term::Abs(
                *v,
                Box::new(rec_replace_with(
                    b,
                    path,
                    new_term,
                    RPath::Body(Box::new(rpath)),
                )?),
            )),
        }
    }
}
