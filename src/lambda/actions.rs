////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Lambda Calculus Action definitions
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use crate::lambda::{shell::AppState, term::Term};

use color_eyre::eyre::{Result, bail};
use log::warn;
use std::fmt::{Display, Formatter, Result as FmtResult};

#[derive(Debug)]
pub enum ArgValue {
    LTerm(Term),
    Value(String),
    Number(usize),
}

impl Display for ArgValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            ArgValue::LTerm(t) => write!(f, "{t}"),
            ArgValue::Value(t) => write!(f, "{t}"),
            ArgValue::Number(t) => write!(f, "{t}"),
        }
    }
}

#[derive(Clone, Debug)]
pub enum ArgType {
    LTerm,
    Value,
    Number,
}

#[derive(Debug)]
pub struct CmdForm {
    pub args: Vec<ArgType>,
}

impl CmdForm {
    pub fn new() -> CmdForm {
        CmdForm { args: Vec::new() }
    }

    pub fn from(spec: &[ArgType]) -> Result<CmdForm> {
        Ok(CmdForm {
            args: Vec::from(spec),
        })
    }
}

#[derive(Debug)]
pub struct CmdArgs {
    pub vals: Vec<ArgValue>,
}

#[derive(Debug)]
pub enum ShellCmd {
    Exit,
    NoOp,
    Clear,
    Error(String),
    Action(fn(&mut AppState, &Vec<String>) -> Result<()>, Vec<String>),
}

impl ShellCmd {
    pub fn execute(&self, state: &mut AppState) -> Result<()> {
        match self {
            Self::Exit => {
                state.running = false;
                Ok(())
            }
            Self::NoOp => {
                // Do Nothing
                Ok(())
            }
            Self::Clear => match clearscreen::clear() {
                Err(e) => {
                    warn!("{e}");
                    Ok(())
                }
                Ok(_) => {
                    // Do Nothing
                    Ok(())
                }
            },
            Self::Error(e) => {
                eprintln!("Error: {e}");
                Ok(())
            }
            Self::Action(f, a) => {
                // eprintln!("Error: {f:?} on {a:?}");
                f(state, &a)?;
                Ok(())
            }
        }
    }
}

pub fn resolve(input: &str, state: &AppState) -> Result<Term> {
    // eprintln!("resolve: input = {input}");
    let term = Term::parse(input)?.as_ref().clone();
    // eprintln!("resolve: term = {term}");

    if state.dict.defined('_') {
        // eprintln!("resolve: last term IS defined");
        let new_term = term.replace_name('_', state.dict.lookup('_')?.as_ref())?;
        // eprintln!("new_term = {new_term}");
        Ok(new_term)
    } else {
        // eprintln!("resolve: last term is NOT defined");
        Ok(term.clone())
    }
}

pub fn action_define_term(state: &mut AppState, args: &Vec<String>) -> Result<()> {
    if args.len() != 2 {
        bail!(
            "Exactly 2 arguments required for def, the name (a string) and the definition (a term)"
        );
    }

    if args[0].len() > 1 {
        bail!(
            "The name parameter ({}) must be one character long",
            args[0]
        );
    }

    let name = args[0].to_string().chars().nth(0).unwrap();
    if !name.is_ascii_uppercase() {
        bail!("The name parameter ({name}) must be an uppercase alphabetic character");
    }

    let term = Term::parse(args[1].as_str())?;

    state.dict.update_last(&term)?;
    state.dict.insert_session(name, term)?;

    Ok(())
}

pub fn action_print_term(state: &mut AppState, args: &Vec<String>) -> Result<()> {
    if args.len() != 1 {
        bail!("Exactly 1 arguments required for pprint, a term to print");
    }
    let term = resolve(args[0].as_str(), state)?;

    println!("{term}");

    state.dict.update_last(&Box::new(term))?;
    Ok(())
}

pub fn action_list_free(state: &mut AppState, args: &Vec<String>) -> Result<()> {
    if args.len() != 1 {
        bail!("Exactly 1 arguments required for free, a term to list the free variables in");
    }

    let term = resolve(args[0].as_str(), state)?;
    let mut free = term.free();
    free.sort();
    let mut sep = "";
    for x in free {
        print!("{sep}{x}");
        sep = " ";
    }
    println!();

    Ok(())
}

pub fn action_unfold_term(state: &mut AppState, args: &Vec<String>) -> Result<()> {
    if args.len() != 2 {
        bail!("Exactly 2 arguments required for free, a name to unfold and a term to unfold it in");
    }

    if args[0].len() > 1 {
        bail!(
            "The name parameter ({}) must be one character long",
            args[0]
        );
    }

    let name = args[0].to_string().chars().nth(0).unwrap();
    if !name.is_ascii_uppercase() {
        bail!("The name parameter ({name}) must be an uppercase alphabetic character");
    }

    let source = resolve(args[1].as_str(), state)?;
    // let source = Term::parse(args[1].as_str())?;
    let term = state.dict.lookup(name)?;

    let new_term = source.replace(name, term)?;
    println!("{new_term}");

    state.dict.update_last(&Box::new(new_term))?;

    Ok(())
}

pub fn action_unfold_all(state: &mut AppState, args: &Vec<String>) -> Result<()> {
    if args.len() != 1 {
        bail!(
            "Exactly 1 argument required for unfold-all, a term to unfold the values in the dictionary from"
        );
    }

    // let source = Term::parse(args[0].as_str())?;
    let source = resolve(args[0].as_str(), state)?;

    let new_term = source.replace_all(&state.dict)?;
    println!("{new_term}");

    state.dict.update_last(&Box::new(new_term))?;

    Ok(())
}

pub fn action_beta_transform(state: &mut AppState, args: &Vec<String>) -> Result<()> {
    if args.len() != 1 {
        bail!(
            "Exactly 1 argument required for unfold-all, a term to unfold the values in the dictionary from"
        );
    }

    // let term = Term::parse(args[0].as_str())?;
    let term = resolve(args[0].as_str(), state)?;

    let new_term = term.beta_reduce()?;

    println!("{new_term}");

    state.dict.update_last(&Box::new(new_term))?;

    Ok(())
}
