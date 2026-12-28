////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application Menu Control
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use log::debug;
use ratatui::{
    Frame,
    layout::Rect,
    prelude::Stylize,
    style::{Modifier, Style},
    widgets::{Block, BorderType, Borders, Clear, List, ListState, Padding},
};

use crate::lambda::{
    path::LPath,
    tui::{
        layout::{Direction, Layout, RWPath, WPath},
        page::{LogFilter, Page},
        state::{AppEnv, AppState, InputMode},
    },
};

const MENU_ARROW: &str = "\u{1f449} ";

const MENU_NAMES: [&str; 4] = ["Help", "Logs", "History", "Term Analyzer"];

fn page_from_index(index: usize) -> Result<Page> {
    match index {
        0 => Ok(Page::Help),
        1 => Ok(Page::Logs(LogFilter::new())),
        2 => Ok(Page::Hist),
        3 => Ok(Page::Term(LPath::End)),
        _ => bail!("Menu index out of bounds: {index}"),
    }
}

pub fn render_menu_box(state: &AppState, frame: &mut Frame) -> Result<()> {
    // debug!("render_menu_box: called (state.mode = {:?})", state.mode);
    match state.mode {
        InputMode::Menu(index) => {
            // debug!("render_menu_box: showing menu");
            let area = frame.area();
            let mut rect = get_focus_rect(
                &state.layout,
                &state.lfocus.reverse(),
                0,
                3,
                area.width,
                area.height - 4,
            )?;
            rect.width = 20;
            rect.height = (MENU_NAMES.len() + 3) as u16;

            // debug!("render_menu_box: menu rect = {rect:?}");
            let outline = Block::default()
                .bg(state.cfg.main_bg)
                .borders(Borders::BOTTOM | Borders::RIGHT)
                .border_type(BorderType::Rounded)
                .padding(Padding::new(1, 0, 1, 0));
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

            frame.render_widget(Clear, rect);
            frame.render_stateful_widget(&list, rect, &mut list_state);
            if let Some(cell) = frame
                .buffer_mut()
                .cell_mut((rect.x + rect.width - 1, rect.y))
            {
                cell.set_symbol("\u{256d}");
            }
            if let Some(cell) = frame
                .buffer_mut()
                .cell_mut((rect.x, rect.y + rect.height - 1))
            {
                cell.set_symbol("\u{256d}");
            }
        }
        _ => {
            // Do Nothing
        }
    }

    Ok(())
}

fn get_focus_rect(
    layout: &Layout,
    focus: &WPath,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
) -> Result<Rect> {
    debug!("get_focus_rect: x = {x}, y = {y}, width = {width}, height = {height}");

    match (focus, layout) {
        (WPath::End, _) => Ok(Rect {
            x,
            y,
            width,
            height,
        }),
        (WPath::Main(next), Layout::Split(Direction::North, size, main, _)) => {
            debug!("get_focus_rect: Main, North, adjusting y and height");
            get_focus_rect(
                main,
                next.as_ref(),
                x,
                y + *size as u16,
                width,
                height - *size as u16,
            )
        }
        (WPath::Main(next), Layout::Split(Direction::South, size, main, _)) => {
            debug!("get_focus_rect: Main, South, adjusting height");
            get_focus_rect(main, next, x, y, width, height - (height - *size as u16))
        }
        (WPath::Main(next), Layout::Split(Direction::East, size, main, _)) => {
            debug!("get_focus_rect: Main, East, adjusting width");
            get_focus_rect(main, next, x, y, width - *size as u16, height)
        }
        (WPath::Main(next), Layout::Split(Direction::West, size, main, _)) => {
            debug!("get_focus_rect: Main, West, adjusting x and width");
            get_focus_rect(
                main,
                next,
                x + *size as u16,
                y,
                width - *size as u16,
                height,
            )
        }
        (WPath::Side(next), Layout::Split(Direction::North, size, _, side)) => {
            debug!("get_focus_rect: Side, North, adjusting height");
            get_focus_rect(side, next, x, y, width, *size as u16)
        }
        (WPath::Side(next), Layout::Split(Direction::South, size, _, side)) => {
            debug!("get_focus_rect: Side, South, adjusting y and height");
            get_focus_rect(
                side,
                next,
                x,
                y + (height - *size as u16),
                width,
                *size as u16,
            )
        }
        (WPath::Side(next), Layout::Split(Direction::East, size, _, side)) => {
            debug!("get_focus_rect: Side, East, adjusting width");
            get_focus_rect(
                side,
                next,
                x + (width - *size as u16),
                y,
                width - *size as u16,
                height,
            )
        }
        (WPath::Side(next), Layout::Split(Direction::West, size, _, side)) => {
            debug!("get_focus_rect: Side, West, adjusting x and width");
            get_focus_rect(side, next, x, y, width - *size as u16, height)
        }
        (path, layout) => bail!("Invalid path, layout combo ({path:?}, {layout})"),
    }
}

pub fn menu_handle_keypress(
    state: &mut AppState,
    _: &AppEnv,
    key: &KeyEvent,
    index: usize,
) -> Result<()> {
    match (key.code, key.modifiers) {
        (KeyCode::Esc, KeyModifiers::NONE) => {
            state.mode = InputMode::Page;
        }
        (KeyCode::Enter, KeyModifiers::NONE) => {
            // Code to change focused panel to be as selected
            state.mode = InputMode::Page;
            let page = page_from_index(index)?;
            state.layout = state.layout.replace_at(
                &state.lfocus,
                &RWPath::Start,
                &Layout::Window(page, 0, 0),
            )?;
        }
        (KeyCode::Char('j'), KeyModifiers::NONE) => {
            state.mode = InputMode::Menu(increase_menu_selection(index, 1))
        }
        (KeyCode::Char('k'), KeyModifiers::NONE) => {
            state.mode = InputMode::Menu(decrease_menu_selection(index, 1))
        }
        _ => {
            // Do Nothing
        }
    }

    Ok(())
}

fn increase_menu_selection(sel: usize, amount: usize) -> usize {
    if sel + amount < MENU_NAMES.len() {
        sel + amount
    } else {
        MENU_NAMES.len() - 1
    }
}

fn decrease_menu_selection(sel: usize, amount: usize) -> usize {
    if sel < amount { 0 } else { sel - amount }
}
