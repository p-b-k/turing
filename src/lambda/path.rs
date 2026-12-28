////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Lambda Expression Paths
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use color_eyre::eyre::{Result, bail};

use crate::lambda::term::Term;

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
        // eprintln!("extract: self = {self}, term = {term}");
        match self {
            Self::End => match term {
                _ => Ok(term.clone()),
            },
            Self::Left(next) => match term {
                Term::Appl(x, _) => next.as_ref().extract(x),
                _ => bail!(
                    "extract of Left failed, expected Appl, found {}, ({term})",
                    term.type_name()
                ),
            },
            Self::Right(next) => match term {
                Term::Appl(_, x) => next.as_ref().extract(x),
                _ => bail!(
                    "extract of Right failed, expected Appl, found {} ({term})",
                    term.type_name()
                ),
            },
            Self::Var => match term {
                Term::Abs(x, _) => Ok(Term::Var(*x)),
                _ => bail!(
                    "extract of Var failed, expected Abs, found {} ({term})",
                    term.type_name()
                ),
            },
            Self::Body(next) => match term {
                Term::Abs(_, x) => next.as_ref().extract(x),
                _ => bail!(
                    "extract of Body failed, expected Abs, found {} ({term})",
                    term.type_name()
                ),
            },
        }
    }

    pub fn parse(input: &str) -> Result<Box<LPath>> {
        if input.len() == 0 {
            Ok(Box::new(LPath::End))
        } else {
            let mut path = Box::new(LPath::End);

            let mut rev = input.chars().rev();

            let initial = rev.nth(0).unwrap();

            match initial {
                'v' => path = Box::new(LPath::Var),
                'l' => path = Box::new(LPath::Left(path)),
                'r' => path = Box::new(LPath::Right(path)),
                'b' => path = Box::new(LPath::Body(path)),
                _ => bail!(
                    "LPath::parse, unexpected input {initial:?}, only accepts l, r, v or b (for left, right, variable and body)"
                ),
            }

            while let Option::Some(c) = rev.next() {
                match c {
                    'v' => bail!("v only be the final element in a path"),
                    'l' => path = Box::new(LPath::Left(path)),
                    'r' => path = Box::new(LPath::Right(path)),
                    'b' => path = Box::new(LPath::Body(path)),
                    _ => bail!(
                        "LPath::parse, unexpected input {c:?}, only accepts l, r or b (for left, right, variable and body)"
                    ),
                }
            }

            Ok(path)
        }
    }

    pub fn reverse(&self) -> RPath {
        Self::reverse_walk(&self, RPath::Start)
    }

    fn reverse_walk(&self, sofar: RPath) -> RPath {
        // eprintln!("reverse_walk: sofar = {sofar}");
        match &self {
            Self::End => sofar,
            Self::Left(prev) => prev.reverse_walk(RPath::Left(Box::new(sofar))),
            Self::Right(prev) => prev.reverse_walk(RPath::Right(Box::new(sofar))),
            Self::Body(prev) => prev.reverse_walk(RPath::Body(Box::new(sofar))),
            Self::Var => sofar,
        }
    }
}

fn as_string(path: &LPath) -> String {
    match path {
        LPath::End => format!(""),
        LPath::Var => format!("v"),
        LPath::Body(n) => format!("b{}", as_string(n.as_ref())),
        LPath::Left(n) => format!("l{}", as_string(n.as_ref())),
        LPath::Right(n) => format!("r{}", as_string(n.as_ref())),
    }
}

impl Display for LPath {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "[{}]", as_string(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lambda::term::{_abs, _appl, _var, Term};
    use color_eyre::eyre::Result;

    #[test]
    fn test_path_parser() -> Result<()> {
        println!("test_path_parser: calling 1");
        let path = LPath::parse("llr")?;
        println!("test_path_parser: spec = llr, path = {path}");
        assert_eq!(
            &LPath::Left(Box::new(LPath::Left(Box::new(LPath::Right(Box::new(
                LPath::End
            )))))),
            path.as_ref()
        );
        assert_eq!(format!("{path}"), format!("[llr]"));

        let term = Term::parse("axbc")?;
        println!("test_path_parser: term = {term}");
        assert_eq!(_var('x').as_ref(), &path.extract(term.as_ref())?);

        let term = Term::parse("ax(xy)c")?;
        println!("test_path_parser: term = {term}");
        assert_eq!(_var('x').as_ref(), &path.extract(term.as_ref())?);

        let term = Term::parse("(\\x.yxz)x(xy)c")?;
        println!("test_path_parser: term = {term}");
        assert_eq!(_var('x').as_ref(), &path.extract(term.as_ref())?);

        let term = Term::parse("(\\x.yxz)(\\z.yz)(xy)c")?;
        println!("test_path_parser: term = {term}");
        assert_eq!(
            _abs('z', _appl(_var('y'), _var('z'))).as_ref(),
            &path.extract(term.as_ref())?
        );
        //
        //   (\x.xy)c((\a.y)\a)\c.bc(abc)

        println!("test_path_parser: calling 2");
        let path = LPath::parse("llv")?;
        println!("test_path_parser: spec = llv, path = {path}");
        assert_eq!(
            &LPath::Left(Box::new(LPath::Left(Box::new(LPath::Var)))),
            path.as_ref()
        );
        assert_eq!(format!("{path}"), format!("[llv]"));

        println!("test_path_parser: spec = lbv, calling 3");
        let path = LPath::parse("lbv")?;
        println!("test_path_parser: path = {path}");
        assert_eq!(
            &LPath::Left(Box::new(LPath::Body(Box::new(LPath::Var)))),
            path.as_ref()
        );
        assert_eq!(format!("{path}"), format!("[lbv]"));

        // bail!("Forcing Failure");
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RPath {
    Start,
    Left(Box<RPath>),
    Right(Box<RPath>),
    Body(Box<RPath>),
}

impl RPath {
    pub fn reverse(&self) -> LPath {
        Self::reverse_walk(&self, LPath::End)
    }

    fn reverse_walk(&self, sofar: LPath) -> LPath {
        // eprintln!("reverse_walk: sofar = {sofar}");
        match self {
            Self::Start => sofar,
            Self::Left(prev) => prev.reverse_walk(LPath::Left(Box::new(sofar))),
            Self::Right(prev) => prev.reverse_walk(LPath::Right(Box::new(sofar))),
            Self::Body(prev) => prev.reverse_walk(LPath::Body(Box::new(sofar))),
        }
    }

    fn as_string(&self) -> String {
        match self {
            RPath::Start => format!(""),
            RPath::Body(n) => format!("b{}", n.as_string()),
            RPath::Left(n) => format!("l{}", n.as_string()),
            RPath::Right(n) => format!("r{}", n.as_string()),
        }
    }
}

impl Display for RPath {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}", self.as_string())
    }
}
