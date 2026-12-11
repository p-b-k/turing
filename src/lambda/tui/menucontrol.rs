////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application Menu Control
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::time::SystemTime;

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    text::Line,
    prelude::Stylize,
    widgets::{Block, BorderType, Borders, List, ListState, Padding},
};

use crate::lambda::{
    path::LPath,
    term::Term,
    tui::{
        logs::{LogEntry, LogLevel},
        state::{AppState, FreeVar, InputMode},
    },
};

const MENU_ARROW: &str = "\u{1f449} ";

#[derive(Debug, Clone)]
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
            Self::Beta(path) => {
                if let Some(term) = &state.term {
                    // eprintln!("MenuItem::to_string: path = {path}, term = {term}");
                    // eprintln!("MenuItem::to_string: extracted term = {:?}", path.extract(term));
                    match path.extract(term) {
                        Ok(Term::Appl(abs, _)) => {
                            match abs.as_ref() {
                                Term::Abs(q, _) => format!("  {q}"),
                                _ => format!(
                                "Expected Application whose first term is an Abstraction, instead first term is {abs}"
                                )
                            }
                        }
                        Ok(_) => {
                            state.log_error(format!("Error: expected Application, found {term}"));
                            format!("\u{274c}")
                        }
                        Err(e) => {
                            state.log_error(format!("Error: {e}"));
                            format!("\u{274c}")
                        }
                    }
                } else {
                    format!("Can't get here")
                }
            }
            Self::Dict => "Dictionary".to_string(),
            Self::Hist => "History".to_string(),
            Self::Help => "Help".to_string(),
            Self::Abss => "Abstractions".to_string(),
            Self::Appls => "Applications".to_string(),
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

        state.log_info(format!("state.vopen = {}", state.vopen));
        let mut entries: Vec<LogEntry> = Vec::new();

        if state.vopen {
            for v in &state.free_vars {
                entries.push(LogEntry {
                    level: LogLevel::Info,
                    time: SystemTime::now(),
                    msg: format!("Adding free variable"),
                });
                vec.push(MenuItem::Var(v.clone()));
            }
        }

        for e in entries {
            state.logs.lock().unwrap().push(e);
        }
    }

    if state.betas.len() > 0 {
        vec.push(MenuItem::Betas);

        state.log_warn(format!("state.vopen = {}", state.vopen));
        let mut entries: Vec<LogEntry> = Vec::new();

        if state.bopen {
            for b in &state.betas {
                // eprintln!("list_available_menu_items: {b}");
                entries.push(LogEntry {
                    level: LogLevel::Info,
                    time: SystemTime::now(),
                    msg: format!("Adding beta"),
                });
                vec.push(MenuItem::Beta(b.clone()));
            }
        }

        for e in entries {
            state.logs.lock().unwrap().push(e);
        }
    }

    vec.push(MenuItem::Appls);
    vec.push(MenuItem::Abss);
    vec.push(MenuItem::Help);

    vec
}

pub fn render_menu_box(state: &AppState, frame: &mut Frame, rect: &Rect) {
    let (outline_color, menu_mode) = match state.mode {
        InputMode::Menu => (state.cfg.menu_bd, true),
        _ => (state.cfg.main_fg, false)
    };
    let outline = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(outline_color))
        .title(Line::from("Menu").fg(state.cfg.main_fg))
        .padding(Padding::left(1));
    let highlight = Style::default()
        .fg(outline_color)
        .add_modifier(Modifier::BOLD);
    let mut list_state = ListState::default();
    list_state.select(Some(state.selected));

    let mut menu_items: Vec<String> = Vec::new();

    for x in &state.menu {
        menu_items.push(x.to_string(state));
    }

    let select_indicator = if menu_mode {MENU_ARROW} else {"   "};
    let list = List::new(menu_items)
        .block(outline)
        .highlight_symbol(select_indicator)
        .highlight_style(highlight);

    frame.render_stateful_widget(&list, *rect, &mut list_state);
}
