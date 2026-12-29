////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Log window page
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::Result;
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

use crate::lambda::{path::LPath, term::Term, tui::state::AppState};

pub fn render_termnav(
    state: &AppState,
    frame: &mut Frame,
    rect: &Rect,
    block: Block,
    focus: &LPath,
) -> Result<()> {
    let layout = TermLayout::from(&state.term)?;

    render_layout(&layout, frame, rect, block, focus)?;

    Ok(())
}

#[derive(Clone, Debug)]
enum TermStatus {
    Normal,
}

#[derive(Clone, Debug)]
struct TermExpr {
    status: TermStatus,
    width: u16,
    term: Term,
}

struct TermLayout {
    // TODO : Fill in with data about
    vec: Vec<Vec<TermExpr>>,
}

impl TermLayout {
    fn new() -> TermLayout {
        TermLayout { vec: Vec::new() }
    }

    fn from(term: &Term) -> Result<TermLayout> {
        let mut layout = TermLayout::new();

        layout.process(term)?;

        Ok(layout)
    }

    fn process(&mut self, term: &Term) -> Result<()> {
        // Set up initial
        let term_expr = match term {
            Term::Var(_) => TermExpr {
                status: TermStatus::Normal,
                width: 1,
                term: term.clone(),
            },
            Term::Name(_) => TermExpr {
                status: TermStatus::Normal,
                width: 1,
                term: term.clone(),
            },
            Term::Abs(_, b) => {
                let width = 3 + format!("{b}").chars().count() as u16;
                TermExpr {
                    status: TermStatus::Normal,
                    width,
                    term: term.clone(),
                }
            }
            Term::Appl(_, _) => {
                let width = 2 + format!("{term}").chars().count() as u16;
                TermExpr {
                    status: TermStatus::Normal,
                    width,
                    term: term.clone(),
                }
            }
        };

        self.vec = vec![vec![term_expr]];

        Ok(())
    }
}

fn render_layout(
    layout: &TermLayout,
    frame: &mut Frame,
    rect: &Rect,
    block: Block,
    focus: &LPath,
) -> Result<()> {
    frame.render_widget(Clear, *rect);
    frame.render_widget(Paragraph::new("").block(block), *rect);
    let mut row = 0;
    let mut col = 0;

    for v in &layout.vec {
        // TODO: Organize row. Loop through and gather info, then layout the widgets
        let y = 3 + 1 + 3 * row;

        for t in v {
            let tstring = format!(" {} ", t.term);
            // info!("Render {tstring}");

            let x = rect.x + (rect.width - tstring.chars().count() as u16) / 2;

            let block = Block::new()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded);
            let paragraph = Paragraph::new(tstring.as_str()).block(block);
            let rect = Rect {
                x,
                y,
                width: 2 + tstring.chars().count() as u16,
                height: 3,
            };

            frame.render_widget(paragraph, rect);
            col = col + 1;
        }

        row = row + 1;
        col = 0;
    }
    Ok(())
}
