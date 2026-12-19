////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application Menu Control
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use ratatui::{
    Frame,
    layout::Rect,
    prelude::Stylize,
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, List, ListState},
};

use log::{debug, error};

use crate::lambda::{
    old_tui::state::{AppState, FreeVar, InputMode},
    path::LPath,
    term::Term,
};

const MENU_ARROW: &str = "\u{1f449} ";

#[derive(Debug, Clone, PartialEq)]
pub enum MenuItem {
    Logs,
    Vars,
    Var(FreeVar),
    Betas,
    Beta(LPath),
    Help,
    Abss,
    Appls,
    Dict,
    Hist,
}

impl MenuItem {
    pub fn to_string(&self, state: &AppState) -> String {
        match self {
            Self::Logs => "Logs".to_string(),
            Self::Vars => {
                let open = if state.vopen { '\u{2796}' } else { '\u{2795}' };
                format!("{open} Free Variables ({})", state.free_vars.len())
            }
            Self::Var(v) => format!("  {}", v.var),
            Self::Betas => {
                let open = if state.bopen { '\u{2796}' } else { '\u{2795}' };
                format!("{open} Betas ({})", state.betas.len())
            }
            Self::Beta(path) => match path.extract(&state.term) {
                Ok(Term::Appl(abs, _)) => match abs.as_ref() {
                    Term::Abs(q, _) => format!("  {q}"),
                    _ => format!(
                        "Expected Application whose first term is an Abstraction, instead first term is {abs}"
                    ),
                },
                Ok(t) => {
                    error!(
                        "Error: expected Application at {path}, found {} ({t})",
                        t.type_name()
                    );
                    format!("\u{274c}")
                }
                Err(e) => {
                    error!("Error: {e}");
                    format!("\u{274c}")
                }
            },
            Self::Dict => "Dictionary".to_string(),
            Self::Hist => "History".to_string(),
            Self::Help => "Help".to_string(),
            Self::Abss => "Abstractions".to_string(),
            Self::Appls => "Applications".to_string(),
        }
    }

    pub fn label(&self, state: &AppState) -> String {
        match self {
            Self::Logs => format!("Log Messages"),
            Self::Vars => format!("Free Variables"),
            Self::Var(fv) => format!("Free Variable [{}]", fv.var),
            Self::Betas => format!("Available Beta Reductions"),
            Self::Beta(p) => format!("Beta Reduction [{}]", p.extract(&state.term).unwrap()),
            Self::Help => format!("Help Page"),
            Self::Abss => format!("Abstractions"),
            Self::Appls => format!("Applications"),
            Self::Dict => format!("Defined Named Terms"),
            Self::Hist => format!("Term History"),
        }
    }
}

pub fn list_available_menu_items<'a>(state: &AppState) -> Vec<MenuItem> {
    let mut vec = Vec::new();

    vec.push(MenuItem::Dict);
    vec.push(MenuItem::Hist);
    vec.push(MenuItem::Logs);

    if state.free_vars.len() > 0 {
        vec.push(MenuItem::Vars);

        debug!("state.vopen = {}", state.vopen);

        if state.vopen {
            for v in &state.free_vars {
                debug!("Adding free variable");
                vec.push(MenuItem::Var(v.clone()));
            }
        }
    }

    if state.betas.len() > 0 {
        vec.push(MenuItem::Betas);

        debug!("state.vopen = {}", state.vopen);

        if state.bopen {
            for b in &state.betas {
                // eprintln!("list_available_menu_items: {b}");
                debug!("Adding beta");
                vec.push(MenuItem::Beta(b.clone()));
            }
        }
    }

    vec.push(MenuItem::Appls);
    vec.push(MenuItem::Abss);
    vec.push(MenuItem::Help);

    vec
}

pub fn render_menu_box(state: &AppState, frame: &mut Frame, rect: &Rect) {
    let (outline_color, menu_mode) = match (&state.mode, &state.menu_active) {
        (InputMode::Menu, true) => (state.cfg.main_fg, true),
        (InputMode::Menu, false) => (state.cfg.menu_hl, true),
        _ => (state.cfg.main_fg, false),
    };
    let outline = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(outline_color))
        .title(Line::from("Menu").fg(state.cfg.main_fg))
        // .padding(Padding::left(1))
        ;
    let highlight = Style::default()
        .fg(outline_color)
        .add_modifier(Modifier::BOLD);
    let mut list_state = ListState::default();
    list_state.select(Some(state.selected));

    let mut menu_items: Vec<String> = Vec::new();

    for x in &state.menu {
        menu_items.push(x.to_string(state));
    }

    let select_indicator = if menu_mode { MENU_ARROW } else { "   " };
    let list = List::new(menu_items)
        .block(outline)
        .highlight_symbol(select_indicator)
        .highlight_style(highlight);

    frame.render_stateful_widget(&list, *rect, &mut list_state);
}
