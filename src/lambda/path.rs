////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Lambda Expression Paths
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};

use crate::lambda::term::Term;

#[derive(Clone, Debug, PartialEq)]
pub enum LPath {
    End,               // Nothing more
    Left(Box<LPath>),  // Left half of an application
    Right(Box<LPath>), // Right half of an application
    Var(Box<LPath>),   // Variable part of an abstraction
    Body(Box<LPath>),  // Body part of an abstraction
}

impl LPath {
    pub fn extract(&self, term: &Term) -> Result<Term> {
        match self {
            Self::End => match term {
                _ => Ok(term.clone()),
            },
            Self::Left(next) => match term {
                Term::Appl(x, _) => next.as_ref().extract(x),
                _ => bail!("extract failed, expected Appl"),
            },
            Self::Right(next) => match term {
                Term::Appl(_, x) => next.as_ref().extract(x),
                _ => bail!("extract failed, expected Appl"),
            },
            Self::Var(next) => match term {
                Term::Abs(x, _) => match next.as_ref() {
                    Self::End => Ok(Term::Var(*x)),
                    _ => bail!("extract failed, extra LPath after Var"),
                },
                _ => bail!("extract failed, expected Abs"),
            },
            Self::Body(next) => match term {
                Term::Abs(_, x) => next.as_ref().extract(x),
                _ => bail!("extract failed, expected Abs"),
            },
        }
    }

    pub fn parse(input: &str) -> Result<Box<LPath>> {
        let mut path = Box::new(LPath::End);

        for c in input.chars().rev() {
            match c {
                'l' => path = Box::new(LPath::Left(path)),
                'r' => path = Box::new(LPath::Right(path)),
                'v' => path = Box::new(LPath::Var(path)),
                'b' => path = Box::new(LPath::Body(path)),
                _ => bail!(
                    "LPath::parse, unexpected input {c:?}, only accepts l, r, v or b (for left, right, variable and body)"
                ),
            }
        }

        Ok(path)
    }
}
