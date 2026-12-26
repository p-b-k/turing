////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Layout logic
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use log::info;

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

#[derive(Clone, Debug, PartialEq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    pub fn opposite(&self) -> Direction {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    pub fn horizontal(&self) -> bool {
        match self {
            Self::East => true,
            Self::West => true,
            _ => false,
        }
    }

    pub fn parse(input: &str) -> Result<Direction> {
        let dir = match input.to_string().to_lowercase().as_str() {
            "north" => Direction::North,
            "south" => Direction::South,
            "east" => Direction::East,
            "west" => Direction::West,
            _ => bail!("Unable to parse dirction from '{}'", input),
        };

        Ok(dir)
    }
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

    pub fn reverse(&self) -> RWPath {
        match self {
            Self::End => RWPath::Start,
            Self::Main(next) => RWPath::Main(Box::new(next.reverse())),
            Self::Side(next) => RWPath::Side(Box::new(next.reverse())),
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
        wpath: &RWPath,
        rpath: RWPath,
    ) -> Result<()> {
        match self {
            // Render the specified page
            Self::Window(page, roff, coff) => {
                let outline_color = if &rpath == wpath && state.mode == InputMode::Page {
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

    pub fn replace_at(&self, path: &RWPath, rpath: &RWPath, layout: &Layout) -> Result<Layout> {
        if rpath == path {
            Ok(layout.clone())
        } else {
            match self {
                Layout::Window(_, _, _) => Ok(self.clone()),
                Layout::Split(d, a, m, s) => Ok(Layout::Split(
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
                )),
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

    pub fn get_next_focus(&self, from: &RWPath, dir: &Direction) -> Result<Option<WPath>> {
        info!("Layout::get_next_focus: from = {from:?}, dir = {dir:?}");
        match move_new_focus(self, from, dir, &RWPath::Start)? {
            Option::Some(p) => Ok(Some(p.reverse())),
            Option::None => {
                info!("No way to go {dir:?} from {:?}", from.reverse());
                Ok(None)
            }
        }
    }

    fn prev_slice(&self, from: &RWPath, dir: &Direction) -> Result<Option<RWPath>> {
        let layout = from.reverse().extract(self)?;
        info!("prev_slice: dir = {dir:?}, from = {from:?}, layout = {layout:?}");

        match (from, &layout) {
            (RWPath::Start, Layout::Window(_, _, _)) => Ok(None),
            (RWPath::Start, _) => {
                // bail!("Layout;:prev_slice: Can't get here (a) ({from:?}, {layout})")
                Ok(Some(from.clone()))
            }
            (RWPath::Main(_), Layout::Window(_, _, _)) => {
                bail!("Layout;:prev_slice: Can't get here (b) ({from:?}, {layout})")
            }
            (RWPath::Main(next), Layout::Split(layout_dir, _, _, _)) => {
                if layout_dir.horizontal() == dir.horizontal() {
                    Ok(Some(from.clone()))
                } else {
                    self.prev_slice(next, dir)
                }
            }
            (RWPath::Side(_), Layout::Window(_, _, _)) => {
                bail!("Layout;:prev_slice: Can't get here (c) ({from:?}, {layout})")
            }
            (RWPath::Side(next), Layout::Split(layout_dir, _, _, _)) => {
                if layout_dir.horizontal() == dir.horizontal() {
                    Ok(Some(from.clone()))
                } else {
                    self.prev_slice(next, dir)
                }
            }
        }
    }

    fn edge_window(&self, from: &RWPath, dir: &Direction, path: &RWPath) -> Result<Option<RWPath>> {
        let layout = from.reverse().extract(self)?;
        match layout {
            Layout::Window(_, _, _) => Ok(Some(from.clone())),
            Layout::Split(layout_dir, _, _main, _side) => {
                info!(
                    "edge_window: dir = {dir:?} ({}), layout dir = {layout_dir:?} ({}), path = {path:?}",
                    dir.horizontal(),
                    layout_dir.horizontal()
                );
                if dir.horizontal() == layout_dir.horizontal() {
                    info!("edge_window: same orientation");
                    bail!("Layout::edge_window: Not Implemented {from:?}")
                } else {
                    info!("edge_window: different orientation");
                    bail!("Layout::edge_window: Not Implemented {from:?}")
                }
            }
        }
    }
}

fn move_new_focus(
    layout: &Layout,
    from: &RWPath,
    dir: &Direction,
    current: &RWPath,
) -> Result<Option<RWPath>> {
    info!("move_new_focus: from = {from:?}, dir = {dir:?}, current = {current:?}");
    match from {
        RWPath::Start => {
            info!("move_new_focus: from = Start, returning current");
            Ok(Some(current.clone()))
        }
        RWPath::Main(next) => {
            info!("move_new_focus: from = Main, returning recursing");
            match layout.prev_slice(next, dir)? {
                Option::None => Ok(Option::None),
                Option::Some(p) => layout.edge_window(&p, &dir.opposite(), next),
            }
        }
        RWPath::Side(next) => {
            info!("move_new_focus: from = Side, returning recursing");
            match layout.prev_slice(next, dir)? {
                Option::None => Ok(Option::None),
                Option::Some(p) => layout.edge_window(&p, &dir.opposite(), next),
            }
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
    wpath: &RWPath,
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

#[cfg(test)]
mod tests {

    use super::*;

    fn _page() -> Box<Layout> {
        Box::new(Layout::Window(Page::Help, 0, 0))
    }
    fn _north(main: Box<Layout>, side: Box<Layout>) -> Box<Layout> {
        Box::new(Layout::Split(Direction::North, 10, main, side))
    }
    fn _south(main: Box<Layout>, side: Box<Layout>) -> Box<Layout> {
        Box::new(Layout::Split(Direction::South, 10, main, side))
    }
    fn _east(main: Box<Layout>, side: Box<Layout>) -> Box<Layout> {
        Box::new(Layout::Split(Direction::East, 10, main, side))
    }
    fn _west(main: Box<Layout>, side: Box<Layout>) -> Box<Layout> {
        Box::new(Layout::Split(Direction::West, 10, main, side))
    }

    fn _main(next: Box<WPath>) -> Box<WPath> {
        Box::new(WPath::Main(next))
    }
    fn _side(next: Box<WPath>) -> Box<WPath> {
        Box::new(WPath::Side(next))
    }
    fn _end() -> Box<WPath> {
        Box::new(WPath::End)
    }

    #[test]
    fn navigation_test() -> Result<()> {
        // Set up the layout
        let layout = _south(
            _east(_west(_page(), _page()), _page()),
            _east(_north(_page(), _page()), _page()),
        );

        // Set up the paths
        let as_path = _main(_side(_end()));
        let bm_path = _main(_main(_main(_end())));
        let bs_path = _main(_main(_side(_end())));
        let cs_path = _side(_side(_end()));
        let dm_path = _side(_main(_main(_end())));
        let ds_path = _side(_main(_side(_end())));

        // Verify paths point to the pages in the layout
        assert_eq!(
            Layout::Window(Page::Help, 0, 0),
            as_path.extract(layout.as_ref())?
        );

        assert_eq!(
            Layout::Window(Page::Help, 0, 0),
            bm_path.extract(layout.as_ref())?
        );

        assert_eq!(
            Layout::Window(Page::Help, 0, 0),
            bs_path.extract(layout.as_ref())?
        );

        assert_eq!(
            Layout::Window(Page::Help, 0, 0),
            cs_path.extract(layout.as_ref())?
        );

        assert_eq!(
            Layout::Window(Page::Help, 0, 0),
            dm_path.extract(layout.as_ref())?
        );

        assert_eq!(
            Layout::Window(Page::Help, 0, 0),
            ds_path.extract(layout.as_ref())?
        );

        // Validate nagivation ----------------------------------------------------------------

        // Test from As
        let wdest = layout.get_next_focus(&as_path.as_ref().reverse(), &Direction::West)?;
        let ndest = layout.get_next_focus(&as_path.as_ref().reverse(), &Direction::North)?;
        let sdest = layout.get_next_focus(&as_path.as_ref().reverse(), &Direction::South)?;
        let edest = layout.get_next_focus(&as_path.as_ref().reverse(), &Direction::East)?;

        assert_eq!(Option::None, wdest);
        match ndest {
            Option::Some(path) => {
                assert_eq!(cs_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        assert_eq!(Option::None, sdest);
        match edest {
            Option::Some(path) => {
                assert_eq!(bm_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }

        // Test from Bm
        let wdest = layout.get_next_focus(&bm_path.as_ref().reverse(), &Direction::West)?;
        let ndest = layout.get_next_focus(&bm_path.as_ref().reverse(), &Direction::North)?;
        let sdest = layout.get_next_focus(&bm_path.as_ref().reverse(), &Direction::South)?;
        let edest = layout.get_next_focus(&bm_path.as_ref().reverse(), &Direction::East)?;

        match wdest {
            Option::Some(path) => {
                assert_eq!(as_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        match ndest {
            Option::Some(path) => {
                assert_eq!(cs_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        assert_eq!(Option::None, sdest);
        match edest {
            Option::Some(path) => {
                assert_eq!(bs_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }

        // Test from Bs
        let wdest = layout.get_next_focus(&bs_path.as_ref().reverse(), &Direction::West)?;
        let ndest = layout.get_next_focus(&bs_path.as_ref().reverse(), &Direction::North)?;
        let sdest = layout.get_next_focus(&bs_path.as_ref().reverse(), &Direction::South)?;
        let edest = layout.get_next_focus(&bs_path.as_ref().reverse(), &Direction::East)?;

        match wdest {
            Option::Some(path) => {
                assert_eq!(bm_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        match ndest {
            Option::Some(path) => {
                assert_eq!(cs_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        assert_eq!(Option::None, sdest);
        assert_eq!(Option::None, edest);

        // Test from Cs
        let wdest = layout.get_next_focus(&cs_path.as_ref().reverse(), &Direction::West)?;
        let ndest = layout.get_next_focus(&cs_path.as_ref().reverse(), &Direction::North)?;
        let sdest = layout.get_next_focus(&cs_path.as_ref().reverse(), &Direction::South)?;
        let edest = layout.get_next_focus(&cs_path.as_ref().reverse(), &Direction::East)?;

        assert_eq!(Option::None, wdest);
        assert_eq!(Option::None, ndest);
        match sdest {
            Option::Some(path) => {
                assert_eq!(bm_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        match edest {
            Option::Some(path) => {
                assert_eq!(dm_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }

        // Test from Dm
        let wdest = layout.get_next_focus(&dm_path.as_ref().reverse(), &Direction::West)?;
        let ndest = layout.get_next_focus(&dm_path.as_ref().reverse(), &Direction::North)?;
        let sdest = layout.get_next_focus(&dm_path.as_ref().reverse(), &Direction::South)?;
        let edest = layout.get_next_focus(&dm_path.as_ref().reverse(), &Direction::East)?;

        match wdest {
            Option::Some(path) => {
                assert_eq!(cs_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        assert_eq!(Option::None, ndest);
        match sdest {
            Option::Some(path) => {
                assert_eq!(ds_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        assert_eq!(Option::None, edest);

        // Test from Ds
        let wdest = layout.get_next_focus(&ds_path.as_ref().reverse(), &Direction::West)?;
        let ndest = layout.get_next_focus(&ds_path.as_ref().reverse(), &Direction::North)?;
        let sdest = layout.get_next_focus(&ds_path.as_ref().reverse(), &Direction::South)?;
        let edest = layout.get_next_focus(&ds_path.as_ref().reverse(), &Direction::East)?;

        match wdest {
            Option::Some(path) => {
                assert_eq!(cs_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        match ndest {
            Option::Some(path) => {
                assert_eq!(dm_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        match sdest {
            Option::Some(path) => {
                assert_eq!(bm_path.as_ref(), &path);
            }
            _ => {
                assert_eq!(true, false);
            }
        }
        assert_eq!(Option::None, edest);

        Ok(())
    }
}
