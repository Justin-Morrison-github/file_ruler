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
}
