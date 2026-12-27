////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application Menu Control
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListState},
};

use crate::lambda::tui::state::{AppEnv, AppState, InputMode};

const MENU_ARROW: &str = "\u{1f449} ";

const MENU_NAMES: [&str; 4] = ["Help", "Logs", "History", "Term Analyzer"];

pub fn render_menu_box(state: &AppState, frame: &mut Frame) -> Result<()> {
    match state.mode {
        InputMode::Menu(index) => {
            let rect = Rect {
                x: 2,
                y: 4,
                width: 40,
                height: 8,
            };
            let outline = Block::default().borders(Borders::ALL);
            let highlight = Style::default().add_modifier(Modifier::BOLD);
            let mut list_state = ListState::default();
            list_state.select(Some(index));

            let mut menu_items: Vec<String> = Vec::new();

            for x in MENU_NAMES {
                menu_items.push(x.to_string());
            }

            let select_indicator = MENU_ARROW;
            let list = List::new(menu_items)
                .block(outline)
                .highlight_symbol(select_indicator)
                .highlight_style(highlight);

            frame.render_stateful_widget(&list, rect, &mut list_state);
        }
        _ => {
            // Do Nothing
        }
    }

    Ok(())
}

pub fn menu_handle_keypress(
    state: &mut AppState,
    _: &AppEnv,
    key: &KeyEvent,
    _index: usize,
) -> Result<()> {
    match (key.code, key.modifiers) {
        (KeyCode::Esc, KeyModifiers::NONE) => {
            state.mode = InputMode::Page;
        }
        (KeyCode::Enter, KeyModifiers::NONE) => {
            // Code to change focused panel to be as selected
            state.mode = InputMode::Page;
        }
        _ => {
            // Do Nothing
        }
    }

    Ok(())
}
