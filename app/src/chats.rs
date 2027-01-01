//! Earlier chats. Claude Code keeps what it needs itself; this is what the user saw.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    /// "user", "assistant", "tool" or "error"
    pub kind: String,
    pub text: String,
}

#[derive(Serialize, Deserialize, Default, Debug, PartialEq)]
pub struct Chat {
    pub session: String,
    pub project: PathBuf,
    pub entries: Vec<Entry>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Summary {
    pub session: String,
    pub title: String,
}

pub fn folder() -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(|home| Path::new(&home).join(".local/share"));
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(home)?;
    Some(data.join("cadchat/chats"))
}

fn file(folder: &Path, session: &str) -> io::Result<PathBuf> {
    // Becomes a file name, so accept nothing but an id.
    let valid = !session.is_empty() && session.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    valid
        .then(|| folder.join(format!("{session}.json")))
        .ok_or(io::ErrorKind::InvalidInput.into())
}

impl Chat {
    pub fn save(&self, folder: &Path) -> io::Result<()> {
        let target = file(folder, &self.session)?;
        fs::create_dir_all(folder)?;
        let new = target.with_extension("new");
        fs::write(&new, serde_json::to_vec(self)?)?;
        fs::rename(new, target)
    }

    pub fn load(folder: &Path, session: &str) -> io::Result<Self> {
        Ok(serde_json::from_slice(&fs::read(file(folder, session)?)?)?)
    }

    fn title(&self) -> String {
        let first = self.entries.iter().find(|entry| entry.kind == "user");
        first
            .map_or("", |entry| &entry.text)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// The chats about `project`, newest first.
pub fn list(folder: &Path, project: &Path) -> Vec<Summary> {
    let mut found: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|e| e == "json"))
        .filter_map(|entry| {
            let changed = entry.metadata().ok()?.modified().ok()?;
            let chat: Chat = serde_json::from_slice(&fs::read(entry.path()).ok()?).ok()?;
            (chat.project == project).then(|| {
                (
                    changed,
                    Summary {
                        title: chat.title(),
                        session: chat.session,
                    },
                )
            })
        })
        .collect();
    found.sort_by_key(|found| std::cmp::Reverse(found.0));
    found.into_iter().map(|(_, summary)| summary).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_chats() {
        let folder = std::env::temp_dir().join(format!("cadchat-chats-{}", std::process::id()));
        let entry = Entry {
            kind: "user".into(),
            text: "make a\n  hook".into(),
        };
        let chat = Chat {
            session: "a-1".into(),
            project: "/p".into(),
            entries: vec![entry],
        };
        chat.save(&folder).unwrap();
        let loaded = Chat::load(&folder, "a-1");
        let (ours, others) = (list(&folder, Path::new("/p")), list(&folder, Path::new("/q")));
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(loaded.unwrap(), chat);
        assert_eq!(
            ours,
            [Summary {
                session: "a-1".into(),
                title: "make a hook".into()
            }]
        );
        assert!(others.is_empty());
    }

    #[test]
    fn refuses_other_file_names() {
        for session in ["", "../secret", "a/b"] {
            assert!(Chat::load(Path::new("/tmp"), session).is_err());
        }
    }
}
