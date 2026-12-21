
use std::{fs, path::{Path, PathBuf}};
use anyhow::Result;

use directories::ProjectDirs;

pub struct Version {
    pub tag: Option<String>,
    path: PathBuf

}

impl Version {
    pub fn to_string(&self) -> String {
        match &self.tag {
            Some(x) => x.to_owned(),
            None => "N/A".to_owned()
        }
    }

    fn path() -> &'static str {
        ".version"
    }

    pub fn new(project_dirs: &ProjectDirs) -> Self {
        let path = project_dirs.config_dir().join(Version::path());
        
        Version {
            tag: Version::read(&path),
            path
        }
    }

    fn read(path: &PathBuf) -> Option<String> {
        if let Err(_) = path.try_exists() {
            return None;
        }

        let a = fs::read_to_string(Version::path());

        if let Err(_) = a {
            return None;
        }

        Some(a.unwrap())
    }
}

pub struct Settings {
    pub version: Version,
    pub project_dirs: ProjectDirs
}

impl Default for Settings {
    fn default() -> Self {
        let project_dirs = ProjectDirs::from("", "", "FileRuler").unwrap();

        Settings {
            version:  Version::new(&project_dirs),
            project_dirs
        }
    }
}