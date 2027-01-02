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
use log::{error, info};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    // prelude::Stylize,
    widgets::{Block, Borders, Clear, Padding, Paragraph},
};

use std::{
    collections::HashMap,
    fmt::{Display, Formatter, Result as FmtResult},
};

use crate::lambda::{path::LPath, term::Term, tui::state::AppState};

const TERM_H_SPACE: u16 = 8;

pub fn render_termnav(
    state: &AppState,
    frame: &mut Frame,
    rect: &Rect,
    block: Block,
    focus: &LPath,
) -> Result<()> {
    info!("render_termnav: called");

    let levels = process_term_levels(&state.term, focus)?;

    let rects = process_levels(&levels, rect)?;

    let focused = false;
    let item_block = Block::new().padding(Padding::new(1, 1, 1, 1));
    let focus_block = Block::new()
        .borders(Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded);

    frame.render_widget(Clear, *rect);
    frame.render_widget(Paragraph::new("").block(block), *rect);
    for (r, s, t) in &rects {
        render_term_rect(
            t,
            r,
            frame,
            &(rect.x, rect.y),
            if *s { &focus_block } else { &item_block },
            focused,
        )?;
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
    // let tstring = match term {
    //     Term::Abs(v, b) => format!("{v}\u{1fb6e}{b}"),
    //     _ => format!("{term}"),
    // };
    // let tstring = format!("{term}");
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

    let line = match term {
        Term::Var(_) => vec![Span::raw(format!("{term}"))],
        Term::Name(_) => vec![Span::raw(format!("{term}"))],
        Term::Appl(_, _) => vec![Span::styled(
            format!("{term}"),
            Style::new().add_modifier(Modifier::UNDERLINED),
        )],
        Term::Abs(v, b) => vec![
            Span::raw(format!("{v}")),
            Span::styled("*".to_string(), Style::new().fg(Color::LightGreen)),
            Span::styled(
                format!("{b}"),
                Style::new().add_modifier(Modifier::UNDERLINED),
            ),
        ],
    };

    frame.render_widget(Paragraph::new(Line::from(line)).block(new_block), new_rect);
    Ok(())
}

fn process_levels(levels: &Vec<Vec<LineItem>>, rect: &Rect) -> Result<Vec<(Rect, bool, Term)>> {
    let len = levels.len();
    let mut map: HashMap<(u16, u16), usize> = HashMap::new();
    let last_lev = &levels[len - 1];
    let span = (last_lev.len() as u16 + 1) / 2;

    // Populate map (u16, u16) -> offset
    eprintln!("span = {span}, one less than that is {}", len - 1);
    for i in 0..(span - 1) {
        let item = last_lev[(2 * i as usize) + 1].clone();
        if let LineItem::Split(rank, index) = item {
            let offset = i;
            map.insert((rank as u16, index as u16), offset as usize);
        } else {
            bail!("Expected split line item, found {:?}", item);
        }
    }

    {
        let mut map_output = String::new();
        let mut cnt = 1;
        for (x, y) in &map {
            map_output.push_str(format!("{cnt:>3} : {x:?} => {y}\n").as_str());
            cnt = cnt + 1;
        }
        eprint!("Map:\n{map_output}");
    }

    let mut cells: Vec<(Rect, bool, Term)> = Vec::new();

    for i in 0..len {
        let row_index = len - (i + 1);
        let row = &levels[row_index];
        eprintln!("row {:>2} = {}", row_index, line_item_row_to_string(row));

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
                LineItem::Item(t, selected) => match t {
                    Term::Var(_) => {
                        add_terminal_item(
                            &t, &mut cells, &map, row, len, i, index, span, rect.width, *selected,
                        )?;
                    }
                    Term::Name(_) => {
                        add_terminal_item(
                            &t, &mut cells, &map, row, len, i, index, span, rect.width, *selected,
                        )?;
                    }
                    Term::Appl(_, _) => {
                        add_terminal_item(
                            &t, &mut cells, &map, row, len, i, index, span, rect.width, *selected,
                        )?;
                    }
                    Term::Abs(_, _) => {
                        add_terminal_item(
                            &t, &mut cells, &map, row, len, i, index, span, rect.width, *selected,
                        )?;
                    }
                },
            }
        }
    }

    Ok(cells)
}

#[derive(Clone, Debug)]
enum LineItem {
    Item(Term, bool),
    Done(char),
    Split(usize, usize),
}

impl Display for LineItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Item(t, _) => write!(f, "[{t}]"),
            Self::Split(d, i) => write!(f, "[({d}:{i})]"),
            Self::Done(c) => write!(f, "{c}"),
        }
    }
}

fn process_term_levels(term: &Term, path: &LPath) -> Result<Vec<Vec<LineItem>>> {
    let root = LineItem::Item(term.clone(), *path == LPath::End);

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
                LineItem::Item(t, _) => {
                    match t {
                        Term::Abs(v, b) => {
                            still_going = true;
                            line.push(LineItem::Item(b.as_ref().clone(), false));
                            let index = (last_row.len() / 2) - col;
                            // info!("Adding split at ({row}, {index})");
                            line.push(LineItem::Split(row, index));
                            line.push(LineItem::Item(Term::Var(*v), false));
                        }
                        Term::Appl(l, r) => {
                            still_going = true;
                            line.push(LineItem::Item(r.as_ref().clone(), false));
                            let index = (last_row.len() / 2) - col;
                            // info!("Adding split at ({row}, {index})");
                            line.push(LineItem::Split(row, index));
                            line.push(LineItem::Item(l.as_ref().clone(), false));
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

fn find_x(index: u16, center: u16, width: u16, tlen: u16) -> Result<u16> {
    info!("find_x: index = {index}, center = {center}, width = {width}, tlen = {tlen}");
    let leftmost_edge = center - (TERM_H_SPACE * width) / 2;
    info!(
        "find_x: center - (TERM_H_SPACE * width) / 2 = {center} - ({TERM_H_SPACE} * {width}) = {}",
        center - (TERM_H_SPACE * width) / 2
    );
    let midpoint = leftmost_edge + TERM_H_SPACE * index;
    info!(
        "find_x: leftmost_edge + TERM_H_SPACE * index = {leftmost_edge} + {TERM_H_SPACE} * {index} = {}",
        leftmost_edge + TERM_H_SPACE * index
    );
    let left_edge = midpoint - (tlen / 2);
    info!(
        "find_x: midpoint - (tlen / 2) = {midpoint} - ({tlen} / 2) = {}",
        midpoint - (tlen / 2)
    );
    Ok(left_edge)
}

fn add_terminal_item(
    term: &Term,
    cells: &mut Vec<(Rect, bool, Term)>,
    map: &HashMap<(u16, u16), usize>,
    row: &Vec<LineItem>,
    len: usize,
    row_index: usize,
    index: usize,
    width: u16,
    term_width: u16,
    selected: bool,
) -> Result<()> {
    let tstring = format!("{term}");
    let tlen = tstring.chars().count() as u16;
    let center = term_width / 2;
    // info!("center = {center}");

    let xoffset = if row.len() == 1 {
        let main_break = (0 as u16, 0 as u16);

        match map.get(&main_break) {
            Option::Some(i) => find_x(*i as u16, center, width, tlen)?,
            Option::None => center - tlen / 2,
        }
    } else if index == 0 {
        let pair = get_split_at(row, index + 1)?;
        let offset = map.get(&pair).unwrap();
        let offset = *offset;
        find_x(offset as u16, center, width, tlen)?
    } else if index == row.len() - 1 {
        let pair = get_split_at(row, index - 1)?;
        let offset = map.get(&pair).unwrap();
        let offset = offset + 1;
        find_x(offset as u16, center, width, tlen)?
    } else {
        let left = get_split_at(row, index - 1)?;
        let right = get_split_at(row, index + 1)?;
        let (ld, _) = left;
        let (rd, _) = right;
        let offset = map
            .get(if rd < ld {
                eprintln!("getting left side  {tstring:>24} {left:?}");
                &left
            } else {
                eprintln!("getting right side {tstring:>24} {right:?}");
                &right
            })
            .unwrap();
        let offset = if rd < ld { offset + 1 } else { *offset };
        find_x(offset as u16, center, width, tlen)?
    };

    let rect = Rect {
        x: xoffset,
        y: 3 * (len - (row_index + 1)) as u16,
        height: 3,
        width: 2 + tlen,
    };
    info!(
        "Adding term {:<32} xoffset = {xoffset:>3} at x ={:>3}, y ={:>3} with tlen ={tlen:>3}",
        format!("{term}"),
        rect.x,
        rect.y,
    );
    cells.push((rect, selected, term.clone()));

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
            LineItem::Item(t, _) => {
                out.push_str(format!("({t})").as_str());
            }
            LineItem::Split(d, i) => {
                out.push_str(format!(" <{d}, {i}> ").as_str());
            }
        }
    }

    out
}
