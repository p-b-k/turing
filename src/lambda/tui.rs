////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Data and logic to support tui lambda calc maniulation
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use ratatui::{
    Frame,
    layout::Rect,
    style::Color,
    widgets::{Block, Borders, Padding, Paragraph},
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
            main_bg: Color::Rgb(73, 0, 21),
            main_fg: Color::LightYellow,
        }
    }
}

#[derive(Debug)]
pub struct AppState {
    pub cfg: AppConfig,
    pub term: Option<Term>,
    pub free_vars: Vec<FreeVar>,
    pub betas: Vec<LPath>,
}

impl AppState {
    pub fn new() -> AppState {
        AppState {
            cfg: AppConfig::default(),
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

pub fn render_menu_box(frame: &mut Frame, rect: &Rect) {
    let out_line = Block::default()
        .borders(Borders::TOP | Borders::BOTTOM | Borders::LEFT | Borders::RIGHT)
        .padding(Padding::left(1));

    frame.render_widget(
        Paragraph::new("Menu Area").left_aligned().block(out_line),
        *rect,
    );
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
