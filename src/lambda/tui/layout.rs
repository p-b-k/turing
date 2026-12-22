////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Layout logic
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};

use std::fmt::{Display, Formatter, Result as FmtResult};

use ratatui::{
    Frame,
    layout::{Constraint, Direction as RatDir, Layout as RatLayout, Rect},
    prelude::Stylize,
    style::Style,
    text::Line,
    widgets::{Block, BorderType, Borders},
};

use crate::lambda::tui::{
    page::Page,
    state::{AppState, InputMode},
};

use log::info;

#[derive(Clone, Debug, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Layout {
    Split(Direction, usize, Box<Layout>, Box<Layout>),
    Window(Page, usize, usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum WPath {
    End,
    Main(Box<WPath>),
    Side(Box<WPath>),
}

impl WPath {
    pub fn extract(&self, layout: &Layout) -> Result<Layout> {
        match self {
            Self::End => match layout {
                _ => Ok(layout.clone()),
            },
            Self::Main(next) => match layout {
                Layout::Split(_, _, main, _) => next.as_ref().extract(main),
                _ => bail!("extract of Main failed, expected Split, found {layout:?}"),
            },
            Self::Side(next) => match layout {
                Layout::Split(_, _, _, side) => next.as_ref().extract(side),
                _ => bail!("extract of Side failed, expected Split, found {layout:?}"),
            },
        }
    }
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
                let outline_color = if &path == wpath && state.mode == InputMode::Page {
                    state.cfg.menu_hl
                } else {
                    state.cfg.main_fg
                };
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

    pub fn replace_at(&self, path: &WPath, rpath: &RWPath, layout: &Layout) -> Result<Layout> {
        info!("Layout::replace_at: calling at {rpath:?}");
        let lpath = rpath.reverse();

        if lpath == *path {
            Ok(layout.clone())
        } else {
            match self {
                Layout::Window(page, _, _) => {
                    info!("replace_at: Path = {lpath:?}, Window {page:?}");
                    Ok(self.clone())
                }
                Layout::Split(d, a, m, s) => {
                    info!("replace_at: Split {m:?}, {s:?}");
                    Ok(Layout::Split(
                        d.clone(),
                        a.clone(),
                        Box::new(m.as_ref().replace_at(
                            path,
                            &RWPath::Main(Box::new(rpath.clone())),
                            layout,
                        )?),
                        Box::new(s.as_ref().replace_at(
                            path,
                            &RWPath::Side(Box::new(rpath.clone())),
                            layout,
                        )?),
                    ))
                }
            }
        }
    }

    pub fn accumulate_string(&self) -> String {
        match self {
            Layout::Window(page, _, _) => format!("{page:?}"),
            Layout::Split(Direction::North, _, main, side) => format!(
                "[{} < {}]",
                main.accumulate_string(),
                side.accumulate_string()
            ),
            Layout::Split(Direction::South, _, main, side) => format!(
                "[{} > {}]",
                main.accumulate_string(),
                side.accumulate_string()
            ),
            Layout::Split(Direction::East, _, main, side) => format!(
                "({} < {})",
                main.accumulate_string(),
                side.accumulate_string()
            ),
            Layout::Split(Direction::West, _, main, side) => format!(
                "({} > {})",
                main.accumulate_string(),
                side.accumulate_string()
            ),
        }
    }
}

impl Display for Layout {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let output = self.accumulate_string();

        write!(f, "{output}")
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
            .constraints([Constraint::Fill(1), Constraint::Length(size as u16)])
            .areas(rect),
        Direction::West => {
            let [side, main] = RatLayout::default()
                .direction(RatDir::Horizontal)
                .constraints([Constraint::Length(size as u16), Constraint::Fill(1)])
                .areas(rect);
            [main, side]
        }
        Direction::East => RatLayout::default()
            .direction(RatDir::Horizontal)
            .constraints([Constraint::Fill(1), Constraint::Length(size as u16)])
            .areas(rect),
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
