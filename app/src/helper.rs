//! Background programs that stop together with the app.

use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// A running program. Dropping it stops the program.
pub struct Helper {
    child: Arc<Mutex<Child>>,
    input: Option<ChildStdin>,
}

impl Helper {
    /// Start a program. `on_line` gets each line it prints, `on_exit` whether it succeeded.
    /// Both run on another thread.
    pub fn start(
        mut command: Command,
        on_line: impl Fn(String) + Send + 'static,
        on_exit: impl FnOnce(bool) + Send + 'static,
    ) -> io::Result<Self> {
        let (reader, writer) = io::pipe()?;
        command
            .stdin(Stdio::piped())
            .stdout(writer.try_clone()?)
            .stderr(writer);
        let mut child = command.spawn()?;
        let input = child.stdin.take();
        let child = Arc::new(Mutex::new(child));
        drop(command); // closes our copies of the pipe, so that reading can end

        let waiting = Arc::clone(&child);
        thread::spawn(move || {
            for line in BufReader::new(reader).split(b'\n').map_while(Result::ok) {
                on_line(String::from_utf8_lossy(&line).trim_end().to_owned());
            }
            on_exit(loop {
                let status = waiting.lock().unwrap_or_else(PoisonError::into_inner).try_wait();
                match status {
                    Ok(Some(status)) => break status.success(),
                    Ok(None) => thread::sleep(Duration::from_millis(20)),
                    Err(_) => break false,
                }
            });
        });
        Ok(Self { child, input })
    }

    /// Write one line to the program.
    pub fn send(&mut self, line: &str) -> io::Result<()> {
        let input = self.input.as_mut().ok_or(io::ErrorKind::BrokenPipe)?;
        writeln!(input, "{line}")?;
        input.flush()
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        let mut child = self.child.lock().unwrap_or_else(PoisonError::into_inner);
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        // SAFETY: the child has not been waited for, so this is still its process id
        unsafe { libc::kill(child.id() as libc::pid_t, libc::SIGTERM) };
        let deadline = Instant::now() + Duration::from_secs(3);
        while matches!(child.try_wait(), Ok(None)) {
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                return;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn shell(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[test]
    fn reports_lines_and_result() {
        let (lines, received) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        let _helper = Helper::start(
            shell("echo one; echo two >&2; exit 3"),
            move |line| lines.send(line).unwrap(),
            move |ok| done.send(ok).unwrap(),
        )
        .unwrap();
        assert!(!finished.recv_timeout(Duration::from_secs(5)).unwrap());
        assert_eq!(received.iter().collect::<Vec<_>>(), ["one", "two"]);
    }

    #[test]
    fn passes_on_input() {
        let (lines, received) = mpsc::channel();
        let mut helper = Helper::start(
            shell("read x; echo got $x"),
            move |l| lines.send(l).unwrap(),
            |_| (),
        )
        .unwrap();
        helper.send("this").unwrap();
        assert_eq!(received.recv_timeout(Duration::from_secs(5)).unwrap(), "got this");
    }

    #[test]
    fn stops_when_dropped() {
        let (done, finished) = mpsc::channel();
        let started = Instant::now();
        let helper = Helper::start(shell("exec sleep 60"), |_| (), move |ok| done.send(ok).unwrap());
        drop(helper.unwrap());
        assert!(!finished.recv_timeout(Duration::from_secs(5)).unwrap());
        assert!(started.elapsed() < Duration::from_secs(3));
    }
}
