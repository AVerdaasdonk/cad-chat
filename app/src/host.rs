//! Running programs on the host: Claude Code and the project's Python live there.

use crate::{APP_ID, port};
use std::path::{Path, PathBuf};
use std::process::Command;

/// A folder that has the same path here and on the host.
pub fn shared_folder() -> Option<PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")?;
    Some(Path::new(&runtime).join("app").join(APP_ID))
}

/// A command that runs on the host, in `folder`, and ends when this app does.
pub fn command(folder: &Path) -> Command {
    let mut command = Command::new("flatpak-spawn");
    command
        .args(["--host", "--watch-bus"])
        .arg(format!("--directory={}", folder.display()))
        // Models, the watcher and the chat use this to find our viewer.
        .arg(format!("--env=OCP_PORT={}", port()));
    if let Some(shared) = shared_folder() {
        command.arg(format!("--env=CAD_STATE_DIR={}", shared.display()));
    }
    command
}

/// The same, with the PATH of a terminal, which the desktop doesn't always have.
pub fn login_command(folder: &Path) -> Command {
    let mut command = command(folder);
    command.args([
        "bash",
        "-lc",
        "PATH=\"$HOME/.local/bin:$PATH\"; exec \"$@\"",
        "bash",
    ]);
    command
}
