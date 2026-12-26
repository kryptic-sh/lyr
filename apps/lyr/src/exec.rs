//! Running a binding's `exec` command, and a custom module's script, through
//! the platform shell (`docs/config.md`). A config file is
//! code: the command runs as the user (SECURITY.md).

mod tree;

use std::io;
use std::process::{
    Child,
    Command,
    Stdio,
};

pub use tree::Tree;

/// Starts `command` through the platform shell and returns without waiting
/// for it ([`start`]).
///
/// # Errors
///
/// When the shell cannot be started.
pub fn spawn(command: &str) -> io::Result<()> {
    start(shell(command))
}

/// Starts `command` through the platform shell as a custom module's script
/// (`crate::custom`): with `env` added to its environment, its output piped
/// back, no input, its errors dropped, and in a process tree of its own
/// that [`Tree::kill`] stops.
///
/// # Errors
///
/// When the shell cannot be started, or its tree made.
pub fn script(command: &str, env: &[(&str, &str)]) -> io::Result<(Child, Tree)> {
    let mut shell = shell(command);
    shell
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    tree::prepare(&mut shell);
    let mut child = shell.spawn()?;
    let tree = tree::adopt(&mut child)?;
    Ok((child, tree))
}

/// Opens `url` in the user's browser through `xdg-open`, the URL its one
/// argument and no shell in between, so nothing in it is interpreted.
/// Which URLs may be opened is the caller's to decide.
///
/// # Errors
///
/// When `xdg-open` cannot be started.
#[cfg(target_os = "linux")]
pub fn open_url(url: &str) -> io::Result<()> {
    let mut command = child("xdg-open");
    command.arg(url);
    start(command)
}

/// Opens `target` through Explorer, as the shell opens what is typed into
/// Run: `target` is its one argument and no shell is in between. What may be
/// opened is the caller's to decide.
///
/// # Errors
///
/// When Explorer cannot be started.
#[cfg(windows)]
pub fn open_shell(target: &str) -> io::Result<()> {
    let mut command = child("explorer.exe");
    command.arg(target);
    start(command)
}

/// [`Command::new`], opening no console window for the child on Windows:
/// the workspace's `clippy.toml` disallows the plain constructor, so a new
/// child goes through here.
fn child(program: &str) -> Command {
    #[expect(
        clippy::disallowed_methods,
        reason = "the one place the plain constructor is wrapped"
    )]
    let command = Command::new(program);
    #[cfg(windows)]
    let command = {
        use std::os::windows::process::CommandExt as _;
        use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
        let mut command = command;
        command.creation_flags(CREATE_NO_WINDOW);
        command
    };
    command
}

/// Starts `command` with no input or output and returns without waiting
/// for it. A thread waits for it instead, so a finished command does not
/// linger as a zombie.
fn start(mut command: Command) -> io::Result<()> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::Builder::new()
        .name("lyr exec".to_owned())
        .spawn(move || {
            let _status = child.wait();
        })?;
    Ok(())
}

/// `sh -c` on Unix.
#[cfg(unix)]
fn shell(command: &str) -> Command {
    let mut shell = child("sh");
    shell.arg("-c").arg(command);
    shell
}

/// `cmd /C` on Windows, with no console window. The command goes to `cmd`
/// as written: `cmd` parses its own command line, so the usual argument
/// quoting would change what it runs.
#[cfg(windows)]
fn shell(command: &str) -> Command {
    use std::os::windows::process::CommandExt as _;
    let mut shell = child("cmd");
    shell.arg("/C").raw_arg(command);
    shell
}

#[cfg(test)]
mod tests {
    use std::time::{
        Duration,
        Instant,
    };

    use super::spawn;

    #[test]
    fn a_command_runs_through_the_shell() {
        let marker = std::env::temp_dir().join(format!("lyr-exec-{}", std::process::id()));
        let _ = std::fs::remove_file(&marker);
        let command = if cfg!(windows) {
            format!("echo ran > \"{}\"", marker.display())
        } else {
            format!("echo ran > '{}'", marker.display())
        };
        spawn(&command).expect("started");
        let deadline = Instant::now() + Duration::from_secs(10);
        while !marker.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(marker.exists(), "the command wrote its marker");
        let _ = std::fs::remove_file(&marker);
    }
}
