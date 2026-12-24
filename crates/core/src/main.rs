use std::path::PathBuf;

use anyhow::Result;
use organizer_core::{history::History, rules::{Mapping, MappingItem}, settings::Settings};
use serde::{Deserialize, Serialize};

fn main() -> Result<()> {
    let settings = Settings::default();
    let history = History::new(&settings);
    println!("{history:#?}");

    let mut mapping = Mapping::new(&settings);
    println!("{mapping:?}");
    mapping.read()?;
    println!("{mapping:?}");
    mapping.write()?;

    mapping.add(MappingItem::new("Test", PathBuf::from("/home/morri/test.txt")))?;
    println!("{mapping:?}");


    Ok(())
}
