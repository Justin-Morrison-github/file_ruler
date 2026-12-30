use std::fmt::Display;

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
    pub text: String
}

impl Tag {
    pub fn new(text: &str) -> Self {
        Tag { text: text.to_owned() }
    }

    pub fn enabled(&self) -> bool {
        !self.text.is_empty()
    }

    pub fn matches(&self, text: &str) -> bool {
        text == self.text
    }
}

impl Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Tag({})", &self.text)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

use crate::rules::Rule;

use super::*; // Bring parent functions into scope

    #[test]
    fn test_match() {
        let mut rule = Rule::new(false);
        rule.add_tag(Tag::new("foo.txt"));

        let path = PathBuf::from("foo.txt");
        let matches = rule.matches(&path).expect("Failed to match path");
        assert!(matches)
    }

    #[test]
    fn test_match_2() {
        let mut rule = Rule::new(false);
        rule.add_tag(Tag::new("foo"));
        rule.add_tag(Tag::new("bar.txt"));

        let path = PathBuf::from("foo_bar.txt");
        let matches = rule.matches(&path).expect("Failed to match path");
        assert!(matches)
    }
}