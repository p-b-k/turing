////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Layout logic
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::Result;

use ratatui::{
    Frame,
    layout::{Constraint, Direction as RatDir, Layout as RatLayout, Rect},
    prelude::Stylize,
    style::{Color, Style},
    text::Line,
    widgets::{Block, BorderType, Borders},
};

use crate::lambda::tui::{page::Page, state::{AppState, InputMode}};

#[derive(Clone, Debug, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WPath {
    End,
    Main(Box<WPath>),
    Side(Box<WPath>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum RWPath {
    Start,
    Main(Box<RWPath>),
    Side(Box<RWPath>),
}

impl RWPath {
    pub fn reverse(&self) -> WPath {
        Self::reverse_walk(&self, WPath::End)
    }

    fn reverse_walk(&self, sofar: WPath) -> WPath {
        match self {
            Self::Start => sofar,
            Self::Main(prev) => prev.reverse_walk(WPath::Main(Box::new(sofar))),
            Self::Side(prev) => prev.reverse_walk(WPath::Side(Box::new(sofar))),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Layout {
    Split(Direction, usize, Box<Layout>, Box<Layout>),
    Window(Page, usize, usize),
}

impl Layout {
    pub fn render(
        &self,
        state: &AppState,
        frame: &mut Frame,
        rect: Rect,
        wpath: &WPath,
        rpath: RWPath,
    ) -> Result<()> {
        match self {
            // Render the specified page
            Self::Window(page, roff, coff) => {
                let path = rpath.reverse();
                let outline_color = if &path == wpath && state.mode == InputMode::Page {state.cfg.menu_hl} else {state.cfg.main_fg};
                let page_name = page.to_name();
                let block = get_block(state, page)
                    .bg(state.cfg.main_bg)
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(outline_color))
                    .title(Line::from(page_name).fg(state.cfg.main_fg));

                page.render(state, frame, rect, block, *roff, *coff)
            }
            // Render the split layout
            Self::Split(dir, size, main, side) => render_split(
                state,
                frame,
                rect,
                wpath,
                rpath,
                dir.clone(),
                *size,
                main,
                side,
            ),
        }
    }
}

fn render_split(
    state: &AppState,
    frame: &mut Frame,
    rect: Rect,
    wpath: &WPath,
    rpath: RWPath,
    dir: Direction,
    size: usize,
    main: &Layout,
    side: &Layout,
) -> Result<()> {
    let [main_rect, side_rect] = match dir {
        Direction::North => {
            let [side, main] = RatLayout::default()
                .direction(RatDir::Vertical)
                .constraints([Constraint::Length(size as u16), Constraint::Fill(1)])
                .areas(rect);
            [main, side]
        }
        Direction::South => RatLayout::default()
            .direction(RatDir::Vertical)
            .constraints([Constraint::Length(size as u16), Constraint::Fill(1)])
            .areas(frame.area()),
        Direction::West => {
            let [side, main] = RatLayout::default()
                .direction(RatDir::Horizontal)
                .constraints([Constraint::Length(size as u16), Constraint::Fill(1)])
                .areas(frame.area());
            [main, side]
        }
        Direction::East => RatLayout::default()
            .direction(RatDir::Horizontal)
            .constraints([Constraint::Length(size as u16), Constraint::Fill(1)])
            .areas(frame.area()),
    };

    main.render(
        state,
        frame,
        main_rect,
        wpath,
        RWPath::Main(Box::new(rpath.clone())),
    )?;

    side.render(
        state,
        frame,
        side_rect,
        wpath,
        RWPath::Side(Box::new(rpath)),
    )?;

    Ok(())
}

fn get_block<'a>(_state: &AppState, _page: &Page) -> Block<'a> {
    Block::new()
}
