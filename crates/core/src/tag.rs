use std::{fmt::Display, path::PathBuf};

use serde::{Deserialize, Serialize};


pub const TAG: usize = 0;
pub const SUB_TAG: usize = 1;
pub const SUB_SUB_TAG: usize = 2;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum TagType {
    New,
    Existing
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Tag {
    pub alias: String,
    pub path: PathBuf
}

impl Tag {
    pub fn new(alias: String, path: PathBuf) -> Self {
        Tag { 
            alias, 
            path 
        }
    }

    pub fn string(&self) -> String {
        match self.path.clone().into_string() {
            Ok(str) => str,
            Err(_) => "?".to_owned(),
        }
    }

    pub fn enabled(&self) -> bool {
        !self.alias.is_empty()
    }
}

impl Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Tag({}, {:?})", &self.alias, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

use crate::rules::Rule;

use super::*; // Bring parent functions into scope

    // #[test]
    // fn test_match() {
    //     let mut rule = Rule::new("Test Rule".to_owned());
    //     rule.set_anchor(Tag::new("foo.txt".into(), None, PathBuf::from("")));

    //     let path = PathBuf::from("foo.txt");
    //     let matches = rule.matches(&path).expect("Failed to match path");
    //     assert!(matches)
    // }

    // #[test]
    // fn test_match_2() {
    //     let mut rule = Rule::new("Test Rule".to_owned());
    //     rule.add_tag(Tag::new("foo", PathBuf::from("")));
    //     rule.add_tag(Tag::new("bar.txt", PathBuf::from("")));

    //     let path = PathBuf::from("foo_bar.txt");
    //     let matches = rule.matches(&path).expect("Failed to match path");
    //     assert!(matches)
    // }
}