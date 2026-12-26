//! Parsing `.socket2.sock` event lines.
//!
//! The formats are the ones Hyprland's wiki lists for each event
//! (`content/ipc/_index.md` in hyprwm/hyprland-wiki). Fields are separated by
//! commas and nothing is escaped, so a name that contains a comma is only
//! recoverable when it is the one field whose position is fixed by the
//! others; each variant says how it splits.

use super::WorkspaceId;

/// An event lyr acts on. Every other event is skipped by [`parse_line`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// `workspacev2>>ID,NAME`: the focused monitor now shows this workspace.
    /// The name is everything after the first comma.
    Workspace { id: WorkspaceId, name: String },
    /// `createworkspacev2>>ID,NAME`, split like [`Event::Workspace`].
    CreateWorkspace { id: WorkspaceId, name: String },
    /// `destroyworkspacev2>>ID,NAME`.
    DestroyWorkspace { id: WorkspaceId },
    /// `renameworkspace>>ID,NEWNAME`, split like [`Event::Workspace`].
    RenameWorkspace { id: WorkspaceId, name: String },
    /// `focusedmonv2>>MONNAME,ID`: focus moved to this monitor, which shows
    /// this workspace. The id is everything after the last comma.
    FocusedMonitor {
        monitor: String,
        workspace: WorkspaceId,
    },
    /// `moveworkspacev2>>ID,NAME,MONNAME`: the workspace moved to this
    /// monitor. The monitor is everything after the last comma.
    MoveWorkspace { id: WorkspaceId, monitor: String },
    /// `openwindow>>ADDRESS,WORKSPACENAME,CLASS,TITLE`. The workspace name is
    /// the second field, so a workspace name containing a comma is cut short
    /// here and the window is not matched to it.
    OpenWindow {
        window: String,
        workspace_name: String,
    },
    /// `movewindowv2>>ADDRESS,ID,NAME`: the window moved to this workspace.
    MoveWindow {
        window: String,
        workspace: WorkspaceId,
    },
    /// `closewindow>>ADDRESS`.
    CloseWindow { window: String },
    /// `urgent>>ADDRESS`: a window asked for attention.
    Urgent { window: String },
    /// `activewindow>>CLASS,TITLE`: the focused window, or its title, changed.
    /// The title is everything after the first comma; both are empty when no
    /// window has focus.
    ActiveWindow { class: String, title: String },
}

/// An event line lyr acts on that does not have the shape its event's
/// documented format says it should.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("event line has no `>>`: {0:?}")]
    NoSeparator(String),
    #[error("malformed `{event}` event data: {data:?}")]
    Malformed { event: String, data: String },
}

/// Parses one event line, without its trailing newline.
///
/// Returns `Ok(None)` for an event lyr does not act on, so that new events in
/// a future Hyprland are skipped rather than reported as errors.
pub fn parse_line(line: &str) -> Result<Option<Event>, ParseError> {
    let (event, data) = line
        .split_once(">>")
        .ok_or_else(|| ParseError::NoSeparator(line.to_owned()))?;
    let parsed = match event {
        "workspacev2" => id_and_name(data).map(|(id, name)| Event::Workspace { id, name }),
        "createworkspacev2" => {
            id_and_name(data).map(|(id, name)| Event::CreateWorkspace { id, name })
        }
        "destroyworkspacev2" => id_and_name(data).map(|(id, _)| Event::DestroyWorkspace { id }),
        "renameworkspace" => {
            id_and_name(data).map(|(id, name)| Event::RenameWorkspace { id, name })
        }
        "focusedmonv2" => data.rsplit_once(',').and_then(|(monitor, id)| {
            if monitor.is_empty() {
                return None;
            }
            Some(Event::FocusedMonitor {
                monitor: monitor.to_owned(),
                workspace: parse_workspace_id(id)?,
            })
        }),
        "moveworkspacev2" => data.split_once(',').and_then(|(id, rest)| {
            let (_name, monitor) = rest.rsplit_once(',')?;
            if monitor.is_empty() {
                return None;
            }
            Some(Event::MoveWorkspace {
                id: parse_workspace_id(id)?,
                monitor: monitor.to_owned(),
            })
        }),
        "openwindow" => {
            let mut fields = data.splitn(4, ',');
            match (fields.next(), fields.next(), fields.next(), fields.next()) {
                (Some(window), Some(workspace_name), Some(_class), Some(_title)) => {
                    Some(Event::OpenWindow {
                        window: window.to_owned(),
                        workspace_name: workspace_name.to_owned(),
                    })
                }
                _ => None,
            }
        }
        "movewindowv2" => {
            let mut fields = data.splitn(3, ',');
            match (fields.next(), fields.next(), fields.next()) {
                (Some(window), Some(id), Some(_name)) if !window.is_empty() => {
                    parse_workspace_id(id).map(|workspace| Event::MoveWindow {
                        window: window.to_owned(),
                        workspace,
                    })
                }
                _ => None,
            }
        }
        "closewindow" => Some(Event::CloseWindow {
            window: data.to_owned(),
        }),
        "urgent" => Some(Event::Urgent {
            window: data.to_owned(),
        }),
        "activewindow" => data
            .split_once(',')
            .map(|(class, title)| Event::ActiveWindow {
                class: class.to_owned(),
                title: title.to_owned(),
            }),
        _ => return Ok(None),
    };
    parsed.map(Some).ok_or_else(|| ParseError::Malformed {
        event: event.to_owned(),
        data: data.to_owned(),
    })
}

/// Parses a workspace identifier from a Hyprland `v2` event or JSON snapshot.
///
/// Hyprland <= 0.56 emits integer IDs (positive for numbered workspaces,
/// negative for named workspaces); Hyprland 0.57 emits the workspace's
/// addressable name (decimal digits for numbered workspaces, arbitrary strings
/// for named and special workspaces). Numeric strings keep their integer value;
/// non-numeric strings map deterministically to a negative [`WorkspaceId`] so
/// [`super::focus_request`] addresses them via `name:` rather than by number.
pub(super) fn parse_workspace_id(raw: &str) -> Option<WorkspaceId> {
    if raw.is_empty() {
        return None;
    }
    Some(
        raw.parse::<WorkspaceId>()
            .unwrap_or_else(|_| named_workspace_id(raw)),
    )
}

/// Deterministic negative [`WorkspaceId`] for a string-addressed workspace,
/// computed with 64-bit FNV-1a and the sign bit forced on.
fn named_workspace_id(address: &str) -> WorkspaceId {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;

    let mut hash = OFFSET_BASIS;
    for byte in address.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    (hash | (1_u64 << 63)) as WorkspaceId
}

/// `ID,NAME`, where the name is everything after the first comma.
///
/// Hyprland 0.57 emits `special:<name>,<name>` for special workspaces, putting
/// the `special:` prefix only on the addressable identifier. Preserve that
/// prefix on the returned name so downstream `special:` checks still recognise
/// the workspace as special.
fn id_and_name(data: &str) -> Option<(WorkspaceId, String)> {
    let (id, name) = data.split_once(',')?;
    let parsed_id = parse_workspace_id(id)?;
    let name = if id.starts_with("special:") && !name.starts_with("special:") {
        id.to_owned()
    } else {
        name.to_owned()
    };
    Some((parsed_id, name))
}

#[cfg(test)]
mod tests {
    use super::{
        Event,
        ParseError,
        named_workspace_id,
        parse_line,
        parse_workspace_id,
    };
    use crate::hyprland::Tracker;

    fn parsed(line: &str) -> Event {
        match parse_line(line) {
            Ok(Some(event)) => event,
            other => panic!("{line:?} parsed to {other:?}"),
        }
    }

    #[test]
    fn workspace_events_take_the_name_after_the_first_comma() {
        assert_eq!(
            parsed("workspacev2>>3,3"),
            Event::Workspace {
                id: 3,
                name: "3".into()
            }
        );
        assert_eq!(
            parsed("createworkspacev2>>-1337,mail, chat"),
            Event::CreateWorkspace {
                id: -1337,
                name: "mail, chat".into()
            }
        );
        assert_eq!(
            parsed("renameworkspace>>2,web"),
            Event::RenameWorkspace {
                id: 2,
                name: "web".into()
            }
        );
        assert_eq!(
            parsed("destroyworkspacev2>>4,4"),
            Event::DestroyWorkspace { id: 4 }
        );
    }

    #[test]
    fn monitor_events_take_the_monitor_from_its_fixed_end() {
        assert_eq!(
            parsed("focusedmonv2>>DP-1,2"),
            Event::FocusedMonitor {
                monitor: "DP-1".into(),
                workspace: 2
            }
        );
        assert_eq!(
            parsed("moveworkspacev2>>5,a,b,HDMI-A-1"),
            Event::MoveWorkspace {
                id: 5,
                monitor: "HDMI-A-1".into()
            }
        );
    }

    #[test]
    fn window_events_keep_the_address() {
        assert_eq!(
            parsed("openwindow>>5f1e2a,3,kitty,~/src, again"),
            Event::OpenWindow {
                window: "5f1e2a".into(),
                workspace_name: "3".into()
            }
        );
        assert_eq!(
            parsed("movewindowv2>>5f1e2a,4,4"),
            Event::MoveWindow {
                window: "5f1e2a".into(),
                workspace: 4
            }
        );
        assert_eq!(
            parsed("closewindow>>5f1e2a"),
            Event::CloseWindow {
                window: "5f1e2a".into()
            }
        );
        assert_eq!(
            parsed("urgent>>5f1e2a"),
            Event::Urgent {
                window: "5f1e2a".into()
            }
        );
    }

    #[test]
    fn events_lyr_does_not_act_on_are_skipped() {
        for line in [
            "workspace>>3",
            "activewindowv2>>5f1e2a",
            "activespecialv2>>,,DP-1",
            "some_future_event>>x",
        ] {
            assert_eq!(parse_line(line), Ok(None), "{line}");
        }
    }

    #[test]
    fn the_active_window_s_title_is_after_the_first_comma() {
        assert_eq!(
            parse_line("activewindow>>kitty,~/src: vim, a,b"),
            Ok(Some(Event::ActiveWindow {
                class: "kitty".into(),
                title: "~/src: vim, a,b".into(),
            }))
        );
        assert_eq!(
            parse_line("activewindow>>,"),
            Ok(Some(Event::ActiveWindow {
                class: String::new(),
                title: String::new(),
            })),
            "no window"
        );
    }

    #[test]
    fn named_workspace_id_uses_fnv1a_with_forced_negative_sign() {
        // Known 64-bit FNV-1a spec vectors, with the sign bit forced on.
        assert_eq!(
            named_workspace_id(""),
            (0xcbf2_9ce4_8422_2325_u64 | (1_u64 << 63)) as i64
        );
        assert_eq!(
            named_workspace_id("a"),
            (0xaf63_dc4c_8601_ec8c_u64 | (1_u64 << 63)) as i64
        );
        assert_eq!(
            named_workspace_id("foobar"),
            (0x8594_4171_f739_67e8_u64 | (1_u64 << 63)) as i64
        );
        // "mail" has raw FNV-1a 0x1f59_64a2_ce98_072e (MSB = 0), verifying the sign bit is set.
        assert_eq!(
            named_workspace_id("mail"),
            (0x1f59_64a2_ce98_072e_u64 | (1_u64 << 63)) as i64
        );
        for address in [
            "",
            "a",
            "foobar",
            "mail",
            "lyr e2e ]] one; two",
            "special:scratch",
        ] {
            let id = named_workspace_id(address);
            assert!(id < 0, "{address:?} hashed to non-negative {id}");
            assert_eq!(id, named_workspace_id(address));
        }
        assert_eq!(parse_workspace_id(""), None);
        assert_eq!(parse_workspace_id("7"), Some(7));
        assert_eq!(parse_workspace_id("-1337"), Some(-1337));
        assert_eq!(parse_workspace_id("mail"), Some(named_workspace_id("mail")));
    }

    #[test]
    fn hyprland_0_57_string_addressed_events_share_a_negative_id() {
        let e2e_name = "lyr e2e ]] one; two";
        let e2e_id = named_workspace_id(e2e_name);
        assert!(e2e_id < 0);
        assert_eq!(
            parsed("createworkspacev2>>lyr e2e ]] one; two,lyr e2e ]] one; two"),
            Event::CreateWorkspace {
                id: e2e_id,
                name: e2e_name.into(),
            }
        );

        let mail_id = named_workspace_id("mail");
        assert!(mail_id < 0);
        assert_eq!(
            parsed("workspacev2>>mail,mail"),
            Event::Workspace {
                id: mail_id,
                name: "mail".into(),
            }
        );
        assert_eq!(
            parsed("destroyworkspacev2>>mail,mail"),
            Event::DestroyWorkspace { id: mail_id }
        );
        assert_eq!(
            parsed("renameworkspace>>mail,inbox"),
            Event::RenameWorkspace {
                id: mail_id,
                name: "inbox".into(),
            }
        );
        assert_eq!(
            parsed("focusedmonv2>>HEADLESS-1,mail"),
            Event::FocusedMonitor {
                monitor: "HEADLESS-1".into(),
                workspace: mail_id,
            }
        );
        assert_eq!(
            parsed("moveworkspacev2>>mail,mail,HDMI-A-1"),
            Event::MoveWorkspace {
                id: mail_id,
                monitor: "HDMI-A-1".into(),
            }
        );
        assert_eq!(
            parsed("movewindowv2>>5f1e2a,mail,mail"),
            Event::MoveWindow {
                window: "5f1e2a".into(),
                workspace: mail_id,
            }
        );
    }

    #[test]
    fn hyprland_0_57_special_workspace_events_stay_marked_special() {
        let scratch_id = named_workspace_id("special:scratch");
        assert!(scratch_id < 0);

        let created = parsed("createworkspacev2>>special:scratch,scratch");
        assert_eq!(
            created,
            Event::CreateWorkspace {
                id: scratch_id,
                name: "special:scratch".into(),
            }
        );

        let focused = parsed("workspacev2>>special:scratch,scratch");
        assert_eq!(
            focused,
            Event::Workspace {
                id: scratch_id,
                name: "special:scratch".into(),
            }
        );

        let mut tracker = Tracker::default();
        assert!(!tracker.apply(created));
        tracker.apply(focused);
        assert_eq!(tracker.state().workspaces().count(), 0);
    }

    #[test]
    fn a_known_event_with_bad_data_is_an_error() {
        for line in [
            "activewindow>>kitty",
            "workspacev2>>,3",
            "workspacev2>>3",
            "focusedmonv2>>DP-1",
            "focusedmonv2>>DP-1,",
            "focusedmonv2>>,2",
            "moveworkspacev2>>5,HDMI-A-1",
            "moveworkspacev2>>,a,HDMI-A-1",
            "moveworkspacev2>>5,name,",
            "openwindow>>5f1e2a,3,kitty",
            "movewindowv2>>5f1e2a,,4",
            "movewindowv2>>,4,4",
        ] {
            assert!(
                matches!(parse_line(line), Err(ParseError::Malformed { .. })),
                "{line}"
            );
        }
        assert_eq!(
            parse_line("workspacev2 3"),
            Err(ParseError::NoSeparator("workspacev2 3".into()))
        );
    }
}
