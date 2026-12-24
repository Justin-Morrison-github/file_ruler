use std::{fs::{self, OpenOptions}, path::PathBuf};

use anyhow::Result;
use chrono::{DateTime, Local};
use rand::{RngExt, distr::Alphanumeric};
use serde::{Deserialize, Serialize};

use crate::settings::Settings;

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
    path: PathBuf
}

const HISTORY_PATH: &str = "history";

impl History {
    pub fn new(settings: &Settings) -> Self {
        History {
            items: vec![],
            num_items_selected: 0,
            path: settings.project_dirs.config_dir().join(HISTORY_PATH)
        }
    }

    pub fn read(&mut self) -> Result<()> {
        let bytes = fs::read(&self.path)?;
        self.items = postcard::from_bytes(&bytes)?;
        Ok(())
    }

    pub fn write(&self) -> Result<()> {
        if self.path.parent().is_none() {
            anyhow::bail!("History parent doesn't exist: {:?}", self.path)
        }

        fs::create_dir_all(self.path.parent().unwrap())?;
        OpenOptions::new().append(true).create(true).open(&self.path)?;

        let bytes: Vec<u8> = postcard::to_stdvec(&self.items).unwrap();
        fs::write(&self.path, bytes)?;
        
        Ok(())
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