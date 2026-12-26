//! `--completions`, `--man` and `--man-dir`: the completion scripts and man
//! pages, generated from the command line's own definition. Packagers run them
//! while building a package, so nothing here reads a config, opens a display or
//! reaches for the control socket.

use std::io::{
    self,
    Write,
};
use std::path::Path;
use std::process::ExitCode;

use clap::CommandFactory as _;
use clap_complete::Shell;

use crate::Cli;

/// Does what `--completions`, `--man` or `--man-dir` asks for and returns the
/// exit status, or `None` when `cli` has none of them.
pub fn run(cli: &Cli) -> Option<ExitCode> {
    let written = if let Some(shell) = cli.completions {
        write_completions(shell, &mut io::stdout().lock())
            .map_err(|error| format!("--completions: {error}"))
    } else if cli.man {
        write_man(&mut io::stdout().lock()).map_err(|error| format!("--man: {error}"))
    } else {
        let dir = cli.man_dir.as_deref()?;
        write_man_dir(dir).map_err(|error| format!("--man-dir {}: {error}", dir.display()))
    };
    Some(match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("lyr: {error}");
            ExitCode::FAILURE
        }
    })
}

/// Writes the completion script for `shell` to `out`.
fn write_completions(shell: Shell, out: &mut impl Write) -> io::Result<()> {
    // `generate` panics on a failed write, such as to a closed pipe, so it
    // writes into a buffer.
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut Cli::command(), "lyr", &mut script);
    out.write_all(&script)
}

/// Writes the man page `lyr.1`, as [`write_man_dir`] writes it, to `out`.
fn write_man(out: &mut impl Write) -> io::Result<()> {
    // No `help` subcommand, as in `generate_to`: it has no page to point at.
    clap_mangen::Man::new(Cli::command().disable_help_subcommand(true)).render(out)
}

/// Writes `lyr.1` and a page for each subcommand into `dir`, which must exist.
fn write_man_dir(dir: &Path) -> io::Result<()> {
    clap_mangen::generate_to(Cli::command(), dir)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use clap::ValueEnum as _;

    use super::*;

    /// The pages `--man-dir` owes: one for `command` and one for each visible
    /// subcommand under it, each named after the path to its command.
    fn man_page_names(command: &clap::Command, name: &str, names: &mut BTreeSet<String>) {
        let page = format!("{name}.1");
        assert!(names.insert(page), "two commands share the page {name}.1");
        for sub in command.get_subcommands().filter(|sub| !sub.is_hide_set()) {
            man_page_names(sub, &format!("{name}-{}", sub.get_name()), names);
        }
    }

    #[test]
    fn every_shell_gets_a_completion_script() {
        for &shell in Shell::value_variants() {
            let mut script = Vec::new();
            write_completions(shell, &mut script).expect("written");
            let script = String::from_utf8(script).expect("utf-8");
            assert!(script.contains("lyr"), "{shell}: {script:?}");
            assert!(script.contains("import-waybar"), "{shell}: {script:?}");
            assert!(script.contains("man-dir"), "{shell}: {script:?}");
        }
    }

    #[test]
    fn man_prints_the_root_page_man_dir_writes() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_man_dir(dir.path()).expect("written");
        let mut page = Vec::new();
        write_man(&mut page).expect("written");
        let page = String::from_utf8(page).expect("utf-8");
        assert!(page.starts_with(".ie "), "got: {page:?}");
        assert!(page.contains("\n.TH lyr 1 "), "got: {page:?}");
        assert_eq!(
            page,
            std::fs::read_to_string(dir.path().join("lyr.1")).expect("read")
        );
    }

    #[test]
    fn man_dir_writes_a_page_for_every_command_and_nothing_else() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_man_dir(dir.path()).expect("written");

        let mut expected = BTreeSet::new();
        man_page_names(&Cli::command(), "lyr", &mut expected);
        // One from the flattened commands and one beside them.
        assert!(expected.contains("lyr-reload.1"), "got {expected:?}");
        assert!(expected.contains("lyr-import-waybar.1"), "got {expected:?}");
        let written: BTreeSet<String> = std::fs::read_dir(dir.path())
            .expect("listed")
            .map(|entry| {
                let name = entry.expect("entry").file_name();
                name.into_string().expect("utf-8")
            })
            .collect();
        assert_eq!(written, expected);

        for name in &written {
            let page = std::fs::read_to_string(dir.path().join(name)).expect("read");
            let title = name.strip_suffix(".1").expect("a section 1 page");
            assert!(
                page.contains(&format!("\n.TH {title} 1 ")),
                "{name}: {page:?}"
            );
        }
    }

    #[test]
    fn man_dir_fails_when_the_directory_is_missing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let missing = dir.path().join("missing");
        let error = write_man_dir(&missing).expect_err("no directory");
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert!(!missing.exists());
    }
}
