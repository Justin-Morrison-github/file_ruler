use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions}, io::{self, BufReader, Read, Write}, path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

use crate::tag::Tag;

use crate::settings::Settings;

// const MAX_DEPTH: usize = 3;

#[derive(Debug, Deserialize, Serialize)]
pub struct MappingItem {
    text: String,
    path: PathBuf
}

impl MappingItem {
    pub fn new(text: &str, path: PathBuf) -> Self {
        MappingItem { text: text.to_owned(), path }
    }
}

#[derive(Debug)]
pub struct Mapping {
    items: Vec<MappingItem>,
    path: PathBuf
}

const MAPPING_FILE: &str = "mapping";

impl Mapping {
    pub fn new(settings: &Settings) -> Self {
        Mapping { 
            items: vec![],
            path: settings.project_dirs.config_dir().join(MAPPING_FILE)
        }
    }

    pub fn write(&self) -> Result<()> {
        println!("{:?}", self.path);

        
        if self.path.parent().is_none() {
            println!("parent does not exist: {:?}", self.path);
            anyhow::bail!("parent does not exist: {:?}", self.path);
        }

        fs::create_dir_all(self.path.parent().unwrap())?;
        OpenOptions::new().append(true).create(true).open(&self.path)?;

        let bytes: Vec<u8> = postcard::to_stdvec(&self.items).unwrap();
        fs::write(&self.path, bytes)?;
        Ok(())
    }

    pub fn read(&mut self) -> Result<()> {
        let bytes = fs::read(&self.path)?;
        self.items = postcard::from_bytes(&bytes)?;

        Ok(())
    }

    pub fn add(&mut self, item: MappingItem) -> Result<()> {
        self.items.push(item);
        self.write()
    }
}

#[derive(Debug)]
pub enum RuleAction {
    Edit,
    Save,
    Cancel,
    Delete,
    EnableChanged
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct SubTag {
    pub real: String,   // Full subfolder name
    pub alias: String,  // Shortened text in filename
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Rule {
    pub name: String,
    pub enabled: bool,
    pub collapsed: bool,
    pub to: Option<PathBuf>,
    pub anchor: Option<Tag>,
    pub sub_tags: Vec<SubTag>,
}

impl Rule {
    pub fn new(name: String) -> Self {
        Self {
            name,
            enabled: true,
            collapsed: false,
            to: None,
            anchor: None,
            sub_tags: vec![]
        }
    }

    pub fn get_sub_tag(&self, i: usize) -> Option<SubTag> {
        self.sub_tags.get(i).cloned()
    }

    pub fn format_to(&self) -> String {
        let Some(path) = self.to.as_deref() else {
            return "Pick Destination".to_owned();
        };

        if let Some(home) = std::env::home_dir()
            && let Ok(relative) = path.strip_prefix(home)
        {
            return Path::new("~").join(relative).display().to_string();
        }

        path.display().to_string()
    }

    pub fn set_anchor(&mut self, tag: Tag) {
        self.anchor.replace(tag);
    }

    pub fn add_sub_tag(&mut self, sub_tag: SubTag) {
        self.sub_tags.push(sub_tag);
    }

    // pub fn matches(&self, path: &PathBuf) -> Result<bool> {
    //     let parts: Vec<&str> = path.to_str().context("Path contains non UTF-8 text")?.split("_").collect();
    //     println!("parts: {:?}", parts);

    //     if parts.len() != self.tags.len() {
    //         return Ok(false);
    //     }


    //     for (tag, part) in self.tags.iter().zip(parts.iter()) {
    //         println!("({}, {})", tag, part);
    //         if !tag.matches(part) {
    //             return Ok(false);
    //         }
    //     }

    //     Ok(true)
    // }
}

pub struct RuleHandler {
    pub rules: Vec<Rule>,
    rules_path: PathBuf
}

impl RuleHandler {
    const STORE_FILENAME: &str = "rules.json";

    pub fn new(settings: &Settings) -> Result<Self> {
        let mut handler = RuleHandler { 
            rules: vec![], 
            rules_path: settings.project_dirs.config_dir().join(RuleHandler::STORE_FILENAME)
        };

        handler.load()?;
        Ok(handler)
    }

    pub fn to_string(&self) -> Result<String>{
        let file = File::open(&self.rules_path)?;
        let mut json = String::new();

        BufReader::new(file).read_to_string(&mut json)?;
        Ok(json)
    }

    fn _read_store(&self, store_path: &Path) -> Result<Vec<Rule>> {
        let file = match File::open(store_path) {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => {
                return Err(err)
                    .with_context(|| format!("Could not open {}", store_path.display()));
            }
        };
        serde_json::from_reader(BufReader::new(file))
            .with_context(|| format!("Could not parse rules in {}", store_path.display()))
    }

    fn _write_store(&self, store_path: &Path) -> Result<()> {
        let parent = store_path
            .parent()
            .context("Rules path has no parent directory")?;

        fs::create_dir_all(parent)
            .with_context(|| format!("Could not create {}", parent.display()))?;

        let json = serde_json::to_vec_pretty(&self.rules).context("Could not serialize rules")?;
        let mut temp = NamedTempFile::new_in(parent).with_context(|| {
            format!("Could not create a temporary file in {}", parent.display())
        })?;
        temp.write_all(&json)
            .context("Could not write rules to the temporary file")?;
        temp.persist(store_path)
            .with_context(|| format!("Could not replace {}", store_path.display()))?;
        Ok(())
    }

    pub fn load(&mut self) -> Result<()> {
        let store_path = &self.rules_path;
        self.rules = self._read_store(&store_path)?;
        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        let store_path = &self.rules_path;
        self._write_store(&store_path)?;
        Ok(())
    }
}
