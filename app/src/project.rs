//! The project folder, its models and its exports.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn setting() -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(|home| Path::new(&home).join(".config"));
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(home)?;
    Some(config.join("cadchat/project"))
}

pub fn is_project(dir: &Path) -> bool {
    dir.join("watch.py").is_file() && dir.join("models").is_dir()
}

/// Whether a new project can have this name.
pub fn is_folder_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && !name.contains(['/', '\0'])
}

/// The chosen project folder, if it is still usable. install.sh makes the first choice.
pub fn load() -> Option<PathBuf> {
    let folder = PathBuf::from(fs::read_to_string(setting()?).ok()?.trim_end_matches('\n'));
    is_project(&folder).then_some(folder)
}

/// Remember another project folder.
pub fn save(folder: &Path) -> std::io::Result<()> {
    let file = setting().ok_or(std::io::ErrorKind::NotFound)?;
    fs::create_dir_all(file.parent().unwrap_or(Path::new("/")))?;
    fs::write(file, folder.as_os_str().as_encoded_bytes())
}

fn files(dir: &Path, extension: &str) -> Vec<(String, SystemTime)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension()? != extension {
                return None;
            }
            let changed = entry.metadata().ok()?.modified().ok()?;
            Some((path.file_stem()?.to_str()?.to_owned(), changed))
        })
        .collect()
}

/// Names of the models, last changed first. Names starting with "_" are helpers.
pub fn models(project: &Path) -> Vec<String> {
    let mut found = files(&project.join("models"), "py");
    found.retain(|(name, _)| !name.starts_with('_'));
    found.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    found.into_iter().map(|(name, _)| name).collect()
}

/// Names of the exported STL files, in alphabetical order.
pub fn exports(project: &Path) -> Vec<String> {
    let mut names: Vec<_> = files(&project.join("exports"), "stl")
        .into_iter()
        .map(|f| f.0)
        .collect();
    names.sort();
    names
}

/// What a line of watch.py's output means.
#[derive(Debug, PartialEq)]
pub enum Event<'a> {
    Started(&'a str),
    Finished { ok: bool },
}

pub fn watcher_event(line: &str) -> Option<Event<'_>> {
    if line == "OK" {
        return Some(Event::Finished { ok: true });
    }
    if line.starts_with("FAILED (exit ") {
        return Some(Event::Finished { ok: false });
    }
    // "[12:34:56] name.py"
    let (time, file) = line.strip_prefix('[')?.split_once("] ")?;
    let is_time = time.len() == 8 && time.chars().all(|c| c.is_ascii_digit() || c == ':');
    is_time.then_some(())?;
    file.strip_suffix(".py").map(Event::Started)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_the_watcher() {
        assert_eq!(
            watcher_event("[16:01:53] my part.py"),
            Some(Event::Started("my part"))
        );
        assert_eq!(watcher_event("OK"), Some(Event::Finished { ok: true }));
        assert_eq!(
            watcher_event("FAILED (exit 1)"),
            Some(Event::Finished { ok: false })
        );
        for other in [
            "",
            "OK then",
            "[note] part.py",
            "[16:01:53] part.txt",
            "Size: 4 x 2",
        ] {
            assert_eq!(watcher_event(other), None, "{other}");
        }
    }

    #[test]
    fn checks_names() {
        assert!(is_folder_name("Keuken spullen é"));
        for bad in ["", ".", "..", ".hidden", "a/b", "../a"] {
            assert!(!is_folder_name(bad), "{bad}");
        }
    }

    #[test]
    fn recognises_a_project_and_lists_models() {
        let root = std::env::temp_dir().join(format!("cadchat-test-{}", std::process::id()));
        fs::create_dir_all(root.join("models")).unwrap();
        for file in ["watch.py", "models/b.py", "models/_helper.py", "models/notes.txt"] {
            fs::write(root.join(file), "").unwrap();
        }
        let (found, other) = (is_project(&root), is_project(&root.join("models")));
        let listed = models(&root);
        let none = exports(&root);
        fs::remove_dir_all(&root).unwrap();
        assert!(found && !other);
        assert_eq!(listed, ["b"]);
        assert!(none.is_empty());
    }
}
