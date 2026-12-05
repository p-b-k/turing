////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Data and logic to support tui lambda calc maniulation
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, List, ListState, Padding, Paragraph},
};

use crate::lambda::{path::LPath, term::Term};

#[derive(Debug)]
pub struct FreeVar {
    pub var: char,
    pub paths: Vec<LPath>,
}

#[derive(Debug)]
pub struct AppConfig {
    pub main_bg: Color,
    pub main_fg: Color,
}

impl AppConfig {
    pub fn default() -> AppConfig {
        AppConfig {
            main_bg: Color::Rgb(43, 0, 21),
            main_fg: Color::Rgb(255, 225, 155),
        }
    }
}

#[derive(Debug)]
pub enum Selection {
    None,
    Dict,
    Free(bool, Option<(FreeVar, Option<LPath>)>),
    Beta(bool, Option<LPath>),
}

#[derive(Debug)]
pub struct AppState {
    pub cfg: AppConfig,
    pub select: Selection,
    pub term: Option<Term>,
    pub free_vars: Vec<FreeVar>,
    pub betas: Vec<LPath>,
}

impl AppState {
    pub fn new() -> AppState {
        AppState {
            cfg: AppConfig::default(),
            select: Selection::None,
            term: None,
            free_vars: Vec::new(),
            betas: Vec::new(),
        }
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
        AppState {
            cfg: AppConfig::default(),
            select: Selection::None,
            term: Some(Term::parse("(\\x.xy)a").unwrap().as_ref().clone()),
            free_vars: Vec::from([free_var_y, free_var_a]),
            betas: Vec::from([LPath::End]),
        }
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
    let menu_items = list_available_menu_items(state);
    let outline = Block::default()
        .borders(Borders::ALL)
        .title("Menu")
        .padding(Padding::left(1));
    let highlight = Style::default().fg(Color::LightGreen);
    let mut list_state = ListState::default();
    list_state.select(Some(0));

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

fn list_available_menu_items<'a>(_state: &AppState) -> Vec<String> {
    let mut vec = Vec::new();

    vec.push("Hello".to_string());
    vec.push("World".to_string());

    vec
}
