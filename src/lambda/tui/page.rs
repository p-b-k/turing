////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// GUI Terminal for lambda caclulating
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::Result;
use log::{Level, warn};
use ratatui::{Frame, layout::Rect, widgets::Block};

use crate::lambda::tui::{layout::RWPath, pages::logs::render_logs, state::AppState};

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Help,
    Logs(Level, Option<String>),
    Hist,
    Term,
}

pub fn render_page_window(state: &AppState, frame: &mut Frame, rect: Rect) -> Result<()> {
    state
        .layout
        .render(state, frame, rect, &state.lfocus, RWPath::Start)?;

    Ok(())
}

impl Page {
    pub fn render(
        &self,
        state: &AppState,
        frame: &mut Frame,
        rect: Rect,
        block: Block,
        _roff: usize,
        _coff: usize,
    ) -> Result<()> {
        match self {
            Self::Logs(level, filter) => render_logs(state, frame, &rect, block, *level, filter),
            _ => {
                // TODO: Implement
                warn!("Page rendering not implemented: {self:?}");
                Ok(())
            }
        }
    }

    pub fn to_name(&self) -> &str {
        match self {
            Self::Help => "Help",
            Self::Logs(_, _) => "Logs",
            Self::Hist => "History",
            Self::Term => "Term Analyzer",
        }
    }
}
