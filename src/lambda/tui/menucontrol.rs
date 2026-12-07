////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application Menu Control
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::time::SystemTime;

use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    widgets::{Block, Borders, BorderType, List, ListState, Padding},
};

use crate::lambda::{
    path::LPath,
    term::Term,
    tui::{
        logs::{LogEntry, LogLevel},
        state::{AppState, FreeVar},
    },
};

const MENU_ARROW: &str = "\u{1f449} ";

#[derive(Debug, Clone)]
pub enum MenuItem {
    Dict,
    Hist,
    Logs,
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
                    if let Ok(Term::Appl(abs, _)) = path.extract(term) {
                        match abs.as_ref() {
                            Term::Abs(q, _) => format!("  {q}"),
                            _ => format!(
                                "Expected Application whose first term is an Abstraction, instead first term is {abs}"
                            ),
                        }
                    } else {
                        format!("Failed to extract {path} from {term}")
                    }
                } else {
                    format!("Can't get here")
                }
            }
        }
    }
}

pub fn list_available_menu_items<'a>(state: &mut AppState) -> Vec<MenuItem> {
    let mut vec = Vec::new();

    vec.push(MenuItem::Dict);
    vec.push(MenuItem::Hist);
    vec.push(MenuItem::Logs);

    vec.push(MenuItem::Vars);

    state.log(LogLevel::Info, format!("state.vopen = {}", state.vopen));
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
        state.logs.push(e);
    }
    entries = Vec::new();

    vec.push(MenuItem::Betas);

    state.log(LogLevel::Info, format!("state.vopen = {}", state.vopen));
    if state.bopen {
        for b in &state.betas {
            entries.push(LogEntry {
                level: LogLevel::Info,
                time: SystemTime::now(),
                msg: format!("Adding beta"),
            });
            vec.push(MenuItem::Beta(b.clone()));
        }
    }

    for e in entries {
        state.logs.push(e);
    }

    vec
}

pub fn render_menu_box(state: &AppState, frame: &mut Frame, rect: &Rect) {
    let outline = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title("Menu")
        .padding(Padding::left(1));
    let highlight = Style::default()
        .fg(state.cfg.menu_hl)
        .add_modifier(Modifier::BOLD);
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
