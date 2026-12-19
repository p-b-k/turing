////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Dictionary for names
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::{collections::HashMap, fs::read_to_string};

use color_eyre::eyre::{Result, bail};

use crate::lambda::term::Term;

#[derive(Clone, Debug)]
pub struct DictEntry {
    term: Box<Term>,
    pub source: Option<String>,
}

#[derive(Debug)]
pub struct Dictionary {
    map: HashMap<char, DictEntry>,
}

impl Dictionary {
    pub fn new() -> Dictionary {
        Dictionary {
            map: HashMap::new(),
        }
    }

    pub fn insert_session(&mut self, name: char, term: Box<Term>) -> Result<()> {
        if self.map.contains_key(&name) {
            bail!("Dictionary::insert: failed because {name} is already defined")
        } else {
            self.map.insert(
                name,
                DictEntry {
                    term,
                    source: Option::None,
                },
            );
            Ok(())
        }
    }

    pub fn insert_file(&mut self, name: char, term: Box<Term>, file: &String) -> Result<()> {
        if self.map.contains_key(&name) {
            bail!("Dictionary::insert: failed because {name} is already defined")
        } else {
            let entry = DictEntry {
                term,
                source: Option::Some(file.clone()),
            };
            self.map.insert(name, entry);
            Ok(())
        }
    }

    pub fn lookup(&self, name: char) -> Result<&Box<Term>> {
        match self.map.get(&name) {
            Option::None => bail!("Dictionary::lookup: {name} not found"),
            Option::Some(t) => Ok(&t.term),
        }
    }

    pub fn source(&mut self, file: &str) -> Result<()> {
        let file_data_result = read_to_string(file);
        match file_data_result {
            Ok(file_data) => {
                // TODO
                for l in file_data.lines() {
                    // Read Def
                    let comment_start = l.find('#');
                    let line = match comment_start {
                        Option::None => l.to_string(),
                        Option::Some(i) => l[0..i].to_string(),
                    }
                    .trim()
                    .to_string();

                    if line.len() > 0 {
                        // TODO Parse Line and insert def into dict
                        println!("Read Line: {line}");
                    }
                    // let line = if l.
                }
                Ok(())
            }
            Err(e) => bail!("{e}"),
        }
    }

    pub fn update_last(&mut self, term: &Box<Term>) -> Result<()> {
        self.map.insert(
            '_',
            DictEntry {
                term: term.clone(),
                source: Option::None,
            },
        );
        Ok(())
    }

    pub fn defined(&self, name: char) -> bool {
        self.map.contains_key(&name)
    }
}

#[cfg(test)]
mod tests {
    use crate::lambda::term::_var;

    use super::*;

    #[test]
    fn insert_term_test() {
        let mut dict = Dictionary::new();

        match dict.lookup('N') {
            Ok(_) => assert_eq!(true, false),
            _ => {}
        }

        match dict.insert_session('N', _var('x')) {
            Err(_) => assert_eq!(true, false),
            _ => {}
        }

        match dict.lookup('N') {
            Ok(t) => assert_eq!(_var('x'), *t),
            _ => assert_eq!(true, false),
        }
    }
}
