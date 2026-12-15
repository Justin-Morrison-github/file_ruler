use anyhow::{Context, Result};
use chrono::NaiveDate;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, BufReader, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

const MAX_DEPTH: usize = 3;
struct FileNamingTemplate {
    tag: String,
    subtag: Option<String>,
    subsubtag: Option<String>,
    description: String,
    date: NaiveDate,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Rule {
    pub enabled: bool,
}

impl Rule {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
        }
    }
}

pub struct RuleHandler {
    pub rules: Vec<Rule>,
    project_dirs: ProjectDirs
}

impl RuleHandler {
    const STORE_FILENAME: &str = "rules.json";

    pub fn new() -> Result<Self> {
        let project_dirs = ProjectDirs::from("", "", "FileRuler").unwrap();
        let mut handler = RuleHandler { 
            rules: vec![], 
            project_dirs,
        };

        handler.load()?;
        Ok(handler)
    }

    fn rules_path(&self) -> PathBuf {
        self.project_dirs.config_dir().join(RuleHandler::STORE_FILENAME)
    }

    pub fn to_string(&self) -> Result<String>{
        let file = File::open(self.rules_path())?;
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
        let store_path = self.rules_path();
        self.rules = self._read_store(&store_path)?;
        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        let store_path = self.rules_path();
        self._write_store(&store_path)?;
        Ok(())
    }
}