////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Lambda Expression Paths
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};

use crate::lambda::term::{LAMBDA_CHAR, Term};

use std::fmt::{Display, Formatter, Result as FmtResult};

#[derive(Clone, Debug, PartialEq)]
pub enum LPath {
    End,               // Nothing more
    Var,               // Variable part of an abstraction
    Left(Box<LPath>),  // Left half of an application
    Right(Box<LPath>), // Right half of an application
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
            Self::Var => match term {
                Term::Abs(x, _) => Ok(Term::Var(*x)),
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
        let mut start: usize = 0;

        let mut rev = input.chars().rev();

        if input.len() > 0 && rev.nth(0).unwrap() == 'v' {
            path = Box::new(LPath::Var);
            start = 1;
        }

        // for c in rev.len()
        while start < input.len() {
            let c = rev.nth(start).unwrap();
            match c {
                'v' => bail!("v only be the final element in a path"),
                'l' => path = Box::new(LPath::Left(path)),
                'r' => path = Box::new(LPath::Right(path)),
                'b' => path = Box::new(LPath::Body(path)),
                _ => bail!(
                    "LPath::parse, unexpected input {c:?}, only accepts l, r, v or b (for left, right, variable and body)"
                ),
            }
        }

        Ok(path)
    }
}

const PATH_TARGET: char = '@';
// const PATH_LAMBDA: char = '\\';
const PATH_LAMBDA: char = LAMBDA_CHAR;

fn as_string(path: &LPath) -> String {
    match path {
        LPath::End => format!("{PATH_TARGET}"),
        LPath::Var => format!("{PATH_LAMBDA}{PATH_TARGET}._"),
        LPath::Body(n) => format!("{PATH_LAMBDA}{}", as_string(n.as_ref())),
        LPath::Left(n) => format!("({}_)", as_string(n.as_ref())),
        LPath::Right(n) => format!("(_{})", as_string(n.as_ref())),
    }
}

impl Display for LPath {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}", as_string(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_parser() -> Result<()> {
        let path1 = LPath::parse("llr")?;

        assert_eq!(
            &LPath::Left(Box::new(LPath::Left(Box::new(LPath::Right(Box::new(
                LPath::End
            )))))),
            path1.as_ref()
        );

        Ok(())
    }
}
