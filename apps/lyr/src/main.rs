//! `lyr` — desktop status bar for Linux (Wayland), Windows and macOS.
//!
//! With no command it runs the bar ([`bar::run`]); any other command is sent
//! to the running bar over its control socket ([`control`]). `--completions`,
//! `--man` and `--man-dir` do neither: they print or write and exit
//! ([`docs`]). See `docs/plan/` for the design and
//! `docs/plan/15-milestones.md` for the build order.

mod audio_menu;
mod bar;
mod bluetooth_menu;
mod clock_panel;
mod control;
mod custom;
mod docs;
mod exec;
mod gpu;
mod input;
mod keys;
mod list_popup;
mod log;
mod memory;
mod menu_panel;
mod modules;
mod power_menu;
#[cfg(any(windows, target_os = "macos", test))]
mod settings;
mod sources;
mod stats;
mod toasts;
mod tooltips;
mod tray_menu;
mod wifi_menu;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use lyr_core::control::{Event, Panel, Request};

/// Command-line interface: `lyr [-c config] [command]`.
#[derive(Debug, Parser)]
#[command(
    name = "lyr",
    version,
    about,
    after_help = "With no command, lyr starts the bar."
)]
struct Cli {
    /// Config file to use instead of ~/.config/lyr/config.toml.
    #[arg(short = 'c', long = "config", value_name = "FILE")]
    config: Option<PathBuf>,

    /// Log the bar's wake-ups, events and presents once a minute.
    #[arg(long)]
    stats: bool,

    /// Print the completion script for SHELL and exit.
    #[arg(long, value_enum, value_name = "SHELL", exclusive = true)]
    completions: Option<Shell>,

    /// Print the roff man page and exit.
    #[arg(long, exclusive = true)]
    man: bool,

    /// Write the man pages of lyr and its subcommands into DIR and exit.
    #[arg(long, value_name = "DIR", exclusive = true)]
    man_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Command>,
}

impl Cli {
    /// Refuses a subcommand beside `--completions`, `--man` or `--man-dir`,
    /// which clap's `exclusive` lets through.
    fn validate(self) -> Result<Self, clap::Error> {
        if self.command.is_none() {
            return Ok(self);
        }
        let flag = if self.completions.is_some() {
            "--completions <SHELL>"
        } else if self.man {
            "--man"
        } else if self.man_dir.is_some() {
            "--man-dir <DIR>"
        } else {
            return Ok(self);
        };
        Err(Self::command().error(
            ErrorKind::ArgumentConflict,
            format!("the argument '{flag}' cannot be used with a subcommand"),
        ))
    }
}

/// What `lyr` was asked to do.
#[derive(Debug, Subcommand, PartialEq, Eq)]
enum Command {
    #[command(flatten)]
    Bar(BarCommand),
    /// Print a waybar config.jsonc as a lyr config.toml. What lyr cannot
    /// carry is listed at the top; waybar's style.css is not read.
    ImportWaybar {
        /// The waybar config, such as ~/.config/waybar/config.jsonc.
        #[arg(value_name = "FILE")]
        config: PathBuf,
    },
}

/// Commands sent to a running bar over its control socket.
#[derive(Debug, Subcommand, PartialEq, Eq)]
enum BarCommand {
    /// Reload the config file.
    Reload,
    /// Hide or show the bars.
    Toggle,
    /// Stop the running bar.
    Quit,
    /// Open a panel on the focused output, or close it if it is open.
    Panel {
        #[arg(value_enum)]
        panel: PanelArg,
    },
    /// Turn do-not-disturb on or off.
    Dnd,
    /// Clear the notification history.
    Clear,
    /// Tell the bar something outside it changed, as AeroSpace's
    /// on-focus-changed does with `exec-and-forget lyr event workspace`.
    Event {
        #[arg(value_enum)]
        event: EventArg,
    },
    /// Run every custom module whose `signal` is N again, as waybar's
    /// `pkill -RTMIN+N waybar` does.
    Signal {
        #[arg(value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        number: u32,
    },
}

impl BarCommand {
    /// The request this command sends to the running bar.
    const fn request(&self) -> Request {
        match self {
            Self::Reload => Request::Reload,
            Self::Toggle => Request::Toggle,
            Self::Quit => Request::Quit,
            Self::Panel { panel } => Request::Panel(panel.panel()),
            Self::Dnd => Request::Dnd,
            Self::Clear => Request::Clear,
            Self::Event { event } => Request::Event(event.event()),
            Self::Signal { number } => Request::Signal(*number),
        }
    }
}

/// The events `lyr event` takes, as command-line values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum EventArg {
    Workspace,
}

impl EventArg {
    const fn event(self) -> Event {
        match self {
            Self::Workspace => Event::Workspace,
        }
    }
}

/// The panels `lyr panel` takes, as command-line values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum PanelArg {
    Clock,
    Wifi,
    Bluetooth,
    Audio,
}

impl PanelArg {
    const fn panel(self) -> Panel {
        match self {
            Self::Clock => Panel::Clock,
            Self::Wifi => Panel::Wifi,
            Self::Bluetooth => Panel::Bluetooth,
            Self::Audio => Panel::Audio,
        }
    }
}

/// `lyr import-waybar`: prints `config` converted, or says why it cannot.
fn import_waybar(config: &std::path::Path) -> ExitCode {
    let converted = std::fs::read_to_string(config)
        .map_err(|error| error.to_string())
        .and_then(|text| lyr_config::waybar::import(&text).map_err(|error| error.to_string()));
    match converted {
        Ok(imported) => {
            print!("{}", imported.toml);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("lyr: import-waybar: {}: {error}", config.display());
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse().validate().unwrap_or_else(|error| error.exit());
    // Before anything else: packagers run these where there is no display.
    if let Some(status) = docs::run(&cli) {
        return status;
    }
    let Some(command) = cli.command else {
        memory::configure();
        if let Err(error) = log::init() {
            eprintln!("lyr: logging to stderr only: {error}");
        }
        return match bar::run(cli.config.as_deref(), cli.stats) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                tracing::error!("{error:#}");
                ExitCode::FAILURE
            }
        };
    };
    let command = match command {
        Command::Bar(command) => command,
        Command::ImportWaybar { config } => return import_waybar(&config),
    };
    let request = command.request();
    let reply = control::path().and_then(|path| control::send(path, request));
    match reply {
        Ok(reply) if reply == control::OK => ExitCode::SUCCESS,
        Ok(reply) => {
            eprintln!("lyr: {request}: {reply}");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("lyr: {request}: no running bar answered ({error})");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod cli_tests {
    use super::*;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn no_command_starts_the_bar() {
        let cli = Cli::parse_from(["lyr", "-c", "/tmp/lyr.toml"]);
        assert_eq!(cli.config, Some(PathBuf::from("/tmp/lyr.toml")));
        assert_eq!(cli.command, None);
        assert!(!cli.stats);
        assert!(Cli::parse_from(["lyr", "--stats"]).stats);
    }

    #[test]
    fn control_commands_parse() {
        let cli = Cli::parse_from(["lyr", "reload"]);
        assert_eq!(cli.command, Some(Command::Bar(BarCommand::Reload)));
        let cli = Cli::parse_from(["lyr", "import-waybar", "config.jsonc"]);
        assert_eq!(
            cli.command,
            Some(Command::ImportWaybar {
                config: PathBuf::from("config.jsonc")
            })
        );
    }

    /// The request a command line sends to the running bar, if it sends one.
    fn request_of(args: &[&str]) -> Option<Request> {
        match Cli::parse_from(args).command? {
            Command::Bar(command) => Some(command.request()),
            Command::ImportWaybar { .. } => None,
        }
    }

    #[test]
    fn each_command_sends_its_request() {
        let request = |args: &[&str]| request_of(args).map(|request| request.to_string());
        assert_eq!(
            request(&["lyr", "panel", "wifi"]).as_deref(),
            Some("panel wifi")
        );
        assert_eq!(request(&["lyr", "dnd"]).as_deref(), Some("dnd"));
        assert_eq!(request(&["lyr", "clear"]).as_deref(), Some("clear"));
        assert_eq!(request(&["lyr", "quit"]).as_deref(), Some("quit"));
        assert_eq!(
            request(&["lyr", "signal", "8"]).as_deref(),
            Some("signal 8")
        );
        assert!(Cli::try_parse_from(["lyr", "signal", "0"]).is_err());
        assert!(Cli::try_parse_from(["lyr", "signal", "x"]).is_err());
    }

    #[test]
    fn every_panel_can_be_named_on_the_command_line() {
        for panel in Panel::ALL {
            assert_eq!(
                request_of(&["lyr", "panel", panel.name()]),
                Some(Request::Panel(panel))
            );
        }
        assert!(Cli::try_parse_from(["lyr", "panel", "tray"]).is_err());
    }

    #[test]
    fn every_event_can_be_named_on_the_command_line() {
        for event in Event::ALL {
            assert_eq!(
                request_of(&["lyr", "event", event.name()]),
                Some(Request::Event(event))
            );
        }
        assert!(Cli::try_parse_from(["lyr", "event", "window"]).is_err());
    }

    #[test]
    fn completions_and_man_pages_refuse_other_arguments() {
        let parse = |args: &[&str]| Cli::try_parse_from(args).and_then(Cli::validate);
        for args in [
            &["lyr", "--completions", "bash", "--man"][..],
            &["lyr", "--man", "--man-dir", "d"],
            &["lyr", "--man-dir", "d", "--completions", "zsh"],
            &["lyr", "--man", "--stats"],
            &["lyr", "-c", "lyr.toml", "--man-dir", "d"],
            &[
                "lyr",
                "--completions",
                "fish",
                "import-waybar",
                "config.jsonc",
            ],
            &["lyr", "--man", "reload"],
            &["lyr", "--man-dir", "d", "panel", "wifi"],
        ] {
            let error = parse(args).expect_err("refused");
            assert_eq!(error.kind(), ErrorKind::ArgumentConflict, "{args:?}");
        }
        // Each alone is taken, and so is a subcommand with the other options.
        assert!(parse(&["lyr", "--completions", "powershell"]).is_ok());
        assert!(parse(&["lyr", "--man"]).is_ok());
        assert!(parse(&["lyr", "--man-dir", "d"]).is_ok());
        assert!(parse(&["lyr", "-c", "lyr.toml", "reload"]).is_ok());
    }

    #[test]
    fn unknown_command_is_rejected() {
        let err = Cli::try_parse_from(["lyr", "frobnicate"]).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidSubcommand);
    }
}
