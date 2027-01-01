////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Terminal Navigator Window Page
//
// for aba(da)(xy)(yx) the first pass would look like this
//
// 0: <aba(da)(xy)(yx)>
// 1: <aba(da)(xy)>[0:0]<yx>
// 2: <aba(da)>[1:0]<xy>[0:1]<y>[1]<x>
// 3: <aba>[2:0]<da>[1:0]<x>[2:1]<y>
// 4: <ab>[3:0]<a>[2:0]<d>[3:1]<a>
// 5: <a>[4:0]<b>
//
// Where we have a vector of linked lists, one for each depth of the parse tree.
// The lists altername with terns and pairs of usizes describing (a) the depth of the split, and (b) the index
// of the original object that is being split on this split.
//
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};
use log::{debug, error, info};
use ratatui::{
    Frame,
    layout::Rect,
    // prelude::Stylize,
    widgets::{Block, Borders, Clear, Paragraph},
};
use std::{
    collections::HashMap,
    fmt::{Display, Formatter, Result as FmtResult},
    io::{self, Write},
};

use crate::lambda::{
    path::LPath,
    term::Term,
    tui::state::{AppConfig, AppState},
};

pub fn render_termnav(
    state: &AppState,
    frame: &mut Frame,
    rect: &Rect,
    block: Block,
    focus: &LPath,
) -> Result<()> {
    info!("render_termnav: called");

    let levels = process_term_levels(&state.term)?;

    let rects = process_levels(&levels)?;

    let focused = false;
    let item_block = Block::new();

    frame.render_widget(Clear, *rect);
    frame.render_widget(Paragraph::new("").block(block), *rect);
    for (r, t) in &rects {
        render_term_rect(t, r, frame, &(rect.x, rect.y), &item_block, focused)?;
    }

    Ok(())
}

pub fn render_term_rect(
    term: &Term,
    rect: &Rect,
    frame: &mut Frame,
    (x, y): &(u16, u16),
    block: &Block,
    focus: bool,
) -> Result<()> {
    let tstring = match term {
        Term::Abs(v, b) => format!("{v}\u{1fb6e}{b}"),
        _ => format!("{term}"),
    };
    // info!("tstring = {tstring}, rect = {rect:?}");
    let new_rect = Rect {
        x: rect.x + x + if focus { 0 } else { 1 },
        y: rect.y + y + if focus { 0 } else { 1 },
        ..*rect
    };

    let new_block = if focus {
        block.clone().borders(Borders::ALL)
    } else {
        block.clone()
    };
    frame.render_widget(Paragraph::new(tstring).block(new_block), new_rect);
    Ok(())
}

fn process_levels(levels: &Vec<Vec<LineItem>>) -> Result<Vec<(Rect, Term)>> {
    let len = levels.len();
    let mut map: HashMap<(u16, u16), usize> = HashMap::new();
    let last_lev = &levels[len - 1];

    // Populate map (u16, u16) -> offset
    for i in 0..(last_lev.len() / 2) {
        let item = last_lev[(2 * i) + 1].clone();
        if let LineItem::Split(rank, index) = item {
            let offset = i;
            map.insert((rank as u16, index as u16), offset);
        } else {
            bail!("Expected split line item, found {:?}", item);
        }
    }

    {
        let mut map_output = String::new();
        let mut first = true;
        for (x, y) in &map {
            if !first {
                map_output.push_str(", ");
            } else {
                first = false;
            }

            map_output.push_str(format!("{x:?}->{y}").as_str());
        }
        info!("Map = {map_output}");
    }

    let mut cells: Vec<(Rect, Term)> = Vec::new();

    for i in 0..levels.len() {
        let row = &levels[levels.len() - (i + 1)];
        // info!("row = {}", line_item_row_to_string(row));

        for j in 0..((row.len() + 1) / 2) {
            // debug!("process_levels: j = {j}, row size = {}", row.len());
            let index = 2 * j;

            match &row[index] {
                LineItem::Split(_, _) => {
                    // Can't Get Here
                    error!("process_levels: can't get here");
                }
                LineItem::Done(_) => {
                    // Do > Nothing
                }
                LineItem::Item(t) => match t {
                    Term::Var(_) => {
                        add_terminal_item(&t, &mut cells, &map, row, levels.len(), i, index)?;
                    }
                    Term::Name(_) => {
                        add_terminal_item(&t, &mut cells, &map, row, levels.len(), i, index)?;
                    }
                    // Term::Appl(_, _) => {
                    //     add_terminal_item(&t, &mut cells, &map, row, levels.len(), i, index)?;
                    // }
                    _ => {
                        // TODO: Handle
                    }
                },
            }
        }
    }

    Ok(cells)
}

#[derive(Clone, Debug)]
enum LineItem {
    Item(Term),
    Done(char),
    Split(usize, usize),
}

impl Display for LineItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Item(t) => write!(f, "[{t}]"),
            Self::Split(d, i) => write!(f, "[({d}:{i})]"),
            Self::Done(c) => write!(f, "{c}"),
        }
    }
}

fn process_term_levels(term: &Term) -> Result<Vec<Vec<LineItem>>> {
    let root = LineItem::Item(term.clone());

    let mut levels = vec![vec![root]];

    let mut still_going = true;
    let mut row: usize = 0;
    while still_going {
        still_going = false;
        let mut col = 0;

        let row_idx = levels.len() - 1;
        let last_row: Vec<LineItem> = levels[row_idx].iter().rev().cloned().collect();
        let mut line: Vec<LineItem> = Vec::new();

        for i in &last_row {
            match i {
                LineItem::Item(t) => {
                    match t {
                        Term::Abs(_, b) => {
                            still_going = true;
                            line.push(LineItem::Item(b.as_ref().clone()));
                        }
                        Term::Appl(l, r) => {
                            still_going = true;
                            line.push(LineItem::Item(r.as_ref().clone()));
                            let index = (last_row.len() / 2) - col;
                            // info!("Adding split at ({row}, {index})");
                            line.push(LineItem::Split(row, index));
                            line.push(LineItem::Item(l.as_ref().clone()));
                        }
                        Term::Var(c) => {
                            line.push(LineItem::Done(*c));
                        }
                        Term::Name(c) => {
                            line.push(LineItem::Done(*c));
                        }
                    }
                    col = col + 1;
                }
                LineItem::Split(_, _) => {
                    line.push(i.clone());
                }
                LineItem::Done(c) => {
                    line.push(LineItem::Done(*c));
                    col = col + 1;
                }
            }
        }

        levels.push(line.iter().rev().cloned().collect());
        // levels.push(line);

        row = row + 1;
    }

    Ok(levels)
}

fn add_terminal_item(
    term: &Term,
    cells: &mut Vec<(Rect, Term)>,
    map: &HashMap<(u16, u16), usize>,
    row: &Vec<LineItem>,
    len: usize,
    row_index: usize,
    index: usize,
) -> Result<()> {
    let tstring = format!("{term}");
    let tlen = tstring.chars().count() as u16;
    if row.len() == 1 {
        info!("Top row not implemented yet");
    } else if index == 0 {
        let pair = get_split_at(row, index + 1)?;
        let offset = map.get(&pair).unwrap();
        let offset = *offset;
        eprintln!(
            "term = {term:20} 2 * (len - (row_index + 1)) = {}, tlen / 2 = {}",
            2 * (len - (row_index + 1)),
            tlen / 2,
        );
        let rect = Rect {
            x: 3 * offset as u16,
            y: 2 * (len - (row_index + 1)) as u16 - (tlen / 2),
            height: 1,
            width: tlen,
        };
        info!(
            "Adding term ({term}), offset = {offset}, ({:?} - ______) at x={}, y={}",
            pair, rect.x, rect.y
        );
        cells.push((rect, term.clone()));
    } else if index == row.len() - 1 {
        let pair = get_split_at(row, index - 1)?;
        let offset = map.get(&pair).unwrap();
        let offset = offset + 1;
        let rect = Rect {
            x: 3 * offset as u16,
            y: 2 * (len - (row_index + 1)) as u16 - (tlen / 2),
            height: 1,
            width: tlen,
        };
        info!(
            "Adding term ({term}), offset = {offset}, (______ - {:?}) at x={}, y={}",
            pair, rect.x, rect.y
        );
        cells.push((rect, term.clone()));
    } else {
        let left = get_split_at(row, index - 1)?;
        let right = get_split_at(row, index + 1)?;
        let (ld, _) = left;
        let (rd, _) = right;
        let offset = map.get(if rd < ld { &left } else { &right }).unwrap();
        let offset = if rd < ld { offset + 1 } else { *offset };

        let rect = Rect {
            x: 3 * offset as u16,
            y: 2 * (len - (row_index + 1)) as u16 - (tlen / 2),
            height: 1,
            width: tlen,
        };
        info!(
            "Adding term ({term}), offset = {offset}, ({:?} - {:?}) at x={}, y={}",
            left, right, rect.x, rect.y
        );
        cells.push((rect, term.clone()));
    }
    Ok(())
}

fn get_split_at(row: &Vec<LineItem>, index: usize) -> Result<(u16, u16)> {
    if index < row.len() {
        match row[index] {
            LineItem::Split(d, i) => Ok((d as u16, i as u16)),
            _ => bail!("Expected split, found {:?}", row[index]),
        }
    } else {
        bail!("index ({index}) out of bounds ({})", row.len())
    }
}

fn line_item_row_to_string(row: &Vec<LineItem>) -> String {
    let mut out = String::new();

    for item in row {
        match item {
            LineItem::Done(c) => {
                out.push_str(format!("[{c}]").as_str());
            }
            LineItem::Item(t) => {
                out.push_str(format!("({t})").as_str());
            }
            LineItem::Split(d, i) => {
                out.push_str(format!(" <{d}, {i}> ").as_str());
            }
        }
    }

    out
}
