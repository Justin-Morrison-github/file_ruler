use std::{fs::{self, OpenOptions}};

use anyhow::Result;
use chrono::{DateTime, Local};
use rand::{RngExt, distr::Alphanumeric};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct HistoryItem {
    pub time: DateTime<Local>,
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
            time: Local::now(),
            run_hash: generate_hash_32(),
            id: generate_hash_32(),
            selected: false
        }
    }

    pub fn format_time(&self) -> String {
        self.time.format(" %I:%M %p").to_string()
    }

    pub fn format_date(&self) -> String {
        self.time.format("%b %e, %Y").to_string()
    }

    pub fn undo(&mut self) -> Result<()> {

        Ok(())
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct History {
    pub items: Vec<HistoryItem>,
    pub num_items_selected: usize,
}

const HISTORY_PATH: &str = "history/history.bin";
const HISTORY_PARENT: &str = "history";

impl History {
    pub fn new() -> Result<Self> {
        Ok(History {
            items: History::read()?,
            num_items_selected: 0
        })
    }

    pub fn read() -> Result<Vec<HistoryItem>> {
        let bytes = fs::read(History::path())?;
        let history: Vec<HistoryItem> = postcard::from_bytes(&bytes)?;
        Ok(history)
    }

    pub fn write(&self) -> Result<()> {
        fs::create_dir_all(History::parent())?;
        OpenOptions::new().append(true).create(true).open(History::path())?;

        let bytes: Vec<u8> = postcard::to_stdvec(&self.items).unwrap();
        fs::write(History::path(), bytes)?;
        
        Ok(())
    }

    pub fn path() -> &'static str {
        HISTORY_PATH
    }

    pub fn parent() -> &'static str {
        HISTORY_PARENT
    }

    pub fn add(&mut self, item: &HistoryItem) -> Result<()> {
        self.items.push(item.clone());
        self.write()
    }

    pub fn remove(&mut self, item: &HistoryItem) -> Result<()> {
        if let Some(index) = self.items.iter().position(|x| x.id == item.id) {
            self.items.remove(index);
        }
        self.write()
    }
}


fn main() -> Result<()> {
    let history = History::new()?;
    println!("{history:#?}");

    Ok(())
}
