use std::{fs::{self, OpenOptions}, io::{BufWriter, Write}, path::PathBuf};

use anyhow::Result;
use rand::{RngExt, distr::Alphanumeric};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct HistoryItem {
    pub id: String,
    pub run_hash: String,
    pub selected: bool
}

fn generate_hash_32() -> String {
    rand::rng()
        .sample_iter(&Alphanumeric)
        .take(16) // Desired string length
        .map(char::from)
        .collect()
}

impl HistoryItem {
    pub fn new() -> Self {
        HistoryItem {
            run_hash: generate_hash_32(),
            id: generate_hash_32(),
            selected: false
        }
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct History {
    pub items: Vec<HistoryItem>,
    pub num_items_selected: i32,
}

const HISTORY_PATH: &str = "history/history.bin";
const HISTORY_PARENT: &str = "history";

impl History {
    pub fn new() -> Self {
        History {
            items: vec![HistoryItem::new(), HistoryItem::new(), HistoryItem::new()],
            num_items_selected: 0
        }
    }

    pub fn path() -> &'static str {
        HISTORY_PATH
    }

    pub fn parent() -> &'static str {
        HISTORY_PARENT
    }
}


fn main() -> Result<()> {
    let history = History::new();

    fs::create_dir_all(History::parent())?;

    let file = OpenOptions::new().append(true).create(true).open(History::path())?;
    // let mut writer = BufWriter::new(file);
    let bytes: Vec<u8> = postcard::to_stdvec(&history).unwrap();
    // writer.write(&bytes)?;
    fs::write(History::path(), bytes)?;

    let bytes = fs::read(History::path())?;
    let history: History = postcard::from_bytes(&bytes)?;

    println!("{history:#?}");
    Ok(())
}
