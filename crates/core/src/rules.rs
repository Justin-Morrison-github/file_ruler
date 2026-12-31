use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions}, io::{self, BufReader, Read, Write}, path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

use crate::tag::{Tag, TagType};

use crate::settings::Settings;

// const MAX_DEPTH: usize = 3;

pub struct TagEditor {
    pub show_modal: bool,
    pub tag_type: TagType,
    pub tag_text: String,
    pub tag_path: PathBuf,
} 

impl TagEditor {
    pub fn new() -> Self {
        TagEditor { 
            show_modal: false, 
            tag_type: TagType::New,
            tag_text: String::new(),
            tag_path: PathBuf::new(),
        }
    }
}

pub struct FileNamingTemplate {
    tag: String,
    subtag: Option<String>,
    subsubtag: Option<String>,
    description: String,
    date: Option<NaiveDate>,
    builder: TemplateStringBuilder,
    pub tag_editor: TagEditor
}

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

struct TemplateStringBuilder {
    parts: String
}

impl TemplateStringBuilder {
    fn new() -> Self {
        TemplateStringBuilder { parts: String::new() }
    }

    fn push(&mut self, part: &String, suffix: &str) {
        self.parts.push_str(part);
        self.parts.push_str(suffix);
    }
    
    fn clear(&mut self) {
        self.parts.clear();
    }

    fn to_string(&self) -> String {
        self.parts.clone()
    }
}

impl FileNamingTemplate {
    pub fn new() -> Self {
        FileNamingTemplate { 
            tag: String::new(), 
            subtag: None, 
            subsubtag: None, 
            description: String::new(), 
            date: None, 
            builder: TemplateStringBuilder::new(),
            tag_editor: TagEditor::new(),
        }
    }

    pub fn to_string(&mut self) -> String {
        self.builder.clear();
        self.builder.push(&self.tag, "_");
        if let Some(subtag) = &self.subtag {
            self.builder.push(&subtag, "_");
        }

        self.builder.to_string()
    }
}


#[derive(Deserialize, Serialize, Debug)]
pub struct Rule {
    pub enabled: bool,
    pub to: Option<PathBuf>,
    pub tags: Vec<Tag>,
}

impl Rule {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            to: None,
            tags: vec![]
        }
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

    pub fn add_tag(&mut self, tag: Tag) {
        self.tags.push(tag);
    }

    pub fn add(&mut self, editor: &TagEditor) {
        self.tags.push(Tag::new(&editor.tag_text, editor.tag_path.clone()));
    }

    pub fn matches(&self, path: &PathBuf) -> Result<bool> {
        let parts: Vec<&str> = path.to_str().context("Path contains non UTF-8 text")?.split("_").collect();
        println!("parts: {:?}", parts);

        if parts.len() != self.tags.len() {
            return Ok(false);
        }


        for (tag, part) in self.tags.iter().zip(parts.iter()) {
            println!("({}, {})", tag, part);
            if !tag.matches(part) {
                return Ok(false);
            }
        }

        Ok(true)
    }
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
