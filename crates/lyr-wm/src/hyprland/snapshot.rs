//! The initial state, from the JSON replies to `j/workspaces`,
//! `j/activeworkspace` and `j/clients`.
//!
//! Only the fields lyr reads are declared; serde skips the rest. The shapes
//! are `CHyprCtl`'s JSON output (`src/debug/HyprCtl.cpp`, read at Hyprland
//! v0.56.2), plus Hyprland 0.57's string-addressed workspaces (`address` and
//! `type`, with `id` omitted on named and special workspaces).

use serde::Deserialize;
use serde::de::Error as _;

use super::event::parse_workspace_id;
use super::{
    Tracker,
    Workspace,
    WorkspaceId,
};

#[derive(Deserialize)]
struct WorkspaceReply {
    #[serde(default)]
    id: Option<WorkspaceId>,
    #[serde(default)]
    address: Option<String>,
    name: String,
    monitor: String,
    #[serde(default, rename = "type")]
    kind: Option<String>,
}

#[derive(Deserialize)]
struct ActiveReply {
    #[serde(default)]
    id: Option<WorkspaceId>,
    #[serde(default)]
    address: Option<String>,
    monitor: String,
    /// The workspace's focused window and its title, what waybar's
    /// `hyprland/window` shows; `0x0` and empty with no window.
    #[serde(default)]
    lastwindow: String,
    #[serde(default)]
    lastwindowtitle: String,
}

#[derive(Deserialize)]
struct ClientReply {
    address: String,
    workspace: ClientWorkspace,
    #[serde(default)]
    class: String,
    /// How recently it had focus: 0 for the focused window, counting up,
    /// and -1 for one that never had it.
    #[serde(rename = "focusHistoryID", default = "never_focused")]
    focus_history: i64,
}

const fn never_focused() -> i64 {
    -1
}

#[derive(Deserialize)]
struct ClientWorkspace {
    #[serde(default)]
    id: Option<WorkspaceId>,
    #[serde(default)]
    address: Option<String>,
}

/// Resolves a workspace ID from either Hyprland <= 0.56's integer `id` or
/// Hyprland 0.57's string `address`.
fn resolve_id(id: Option<WorkspaceId>, address: Option<&str>) -> serde_json::Result<WorkspaceId> {
    id.or_else(|| address.and_then(parse_workspace_id))
        .ok_or_else(|| serde_json::Error::custom("missing workspace id and address"))
}

/// What Hyprland writes for a workspace with no monitor.
const NO_MONITOR: &str = "?";

/// The address of the window of the application `names` name
/// ([`crate::app::is_app`]) that had focus most recently, from a
/// `j/clients` reply; `None` when it has no window.
pub(super) fn app_window(clients: &str, names: &[&str]) -> serde_json::Result<Option<String>> {
    let clients: Vec<ClientReply> = serde_json::from_str(clients)?;
    Ok(clients
        .into_iter()
        .filter(|client| crate::app::is_app(&client.class, names))
        .min_by_key(|client| (client.focus_history < 0, client.focus_history))
        .map(|client| client.address))
}

/// Builds the state the three replies describe.
pub(super) fn parse(workspaces: &str, active: &str, clients: &str) -> serde_json::Result<Tracker> {
    let workspaces: Vec<WorkspaceReply> = serde_json::from_str(workspaces)?;
    let active: ActiveReply = serde_json::from_str(active)?;
    let clients: Vec<ClientReply> = serde_json::from_str(clients)?;
    let active_id = resolve_id(active.id, active.address.as_deref())?;
    // The focused window: its title from the active workspace, its class
    // from the client at that address.
    let window = (!active.lastwindowtitle.is_empty()).then(|| {
        let class = clients
            .iter()
            .find(|client| client.address == active.lastwindow)
            .map_or_default(|client| client.class.clone());
        (class, active.lastwindowtitle.clone())
    });
    let workspaces: Vec<Workspace> = workspaces
        .into_iter()
        .filter(|workspace| {
            workspace.kind.as_deref() != Some("special")
                && !workspace
                    .address
                    .as_deref()
                    .is_some_and(|address| address.starts_with("special:"))
        })
        .map(|workspace| {
            Ok(Workspace {
                id: resolve_id(workspace.id, workspace.address.as_deref())?,
                name: workspace.name,
                monitor: (workspace.monitor != NO_MONITOR).then_some(workspace.monitor),
                urgent: false,
            })
        })
        .collect::<serde_json::Result<_>>()?;
    // The JSON writes an address as `0x…`, events write the same pointer
    // as bare hex, and `urgent` events are matched against these keys.
    // Unmapped clients in Hyprland 0.57 have no workspace and report
    // `{"address": "", "name": ""}`; skip them instead of failing the snapshot.
    let windows: Vec<(String, WorkspaceId)> = clients
        .into_iter()
        .filter_map(|client| {
            if client.workspace.id.is_none() && client.workspace.address.as_deref() == Some("") {
                return None;
            }
            let id = match resolve_id(client.workspace.id, client.workspace.address.as_deref()) {
                Ok(id) => id,
                Err(err) => return Some(Err(err)),
            };
            let address = client
                .address
                .strip_prefix("0x")
                .map_or_else(|| client.address.clone(), str::to_owned);
            Some(Ok((address, id)))
        })
        .collect::<serde_json::Result<_>>()?;
    Ok(Tracker::seeded(
        workspaces,
        Some((active_id, active.monitor)),
        windows,
        window,
    ))
}

#[cfg(test)]
mod tests {
    use super::{
        app_window,
        parse,
    };
    use crate::hyprland::{
        Event,
        Workspace,
        parse_line,
    };

    const WORKSPACES: &str = r#"[
        {"id": 1, "name": "1", "monitor": "DP-1", "monitorID": 0, "windows": 2,
         "hasfullscreen": false, "lastwindow": "0x55d0c8a4b1e0",
         "lastwindowtitle": "kitty", "ispersistent": false},
        {"id": -1337, "name": "mail", "monitor": "HDMI-A-1", "monitorID": 1,
         "windows": 0, "hasfullscreen": false, "lastwindow": "0x0",
         "lastwindowtitle": "", "ispersistent": false},
        {"id": -98, "name": "special:scratch", "monitor": "?", "monitorID": null,
         "windows": 0, "hasfullscreen": false, "lastwindow": "0x0",
         "lastwindowtitle": "", "ispersistent": false}
    ]"#;
    const ACTIVE: &str = r#"{"id": 1, "name": "1", "monitor": "DP-1", "monitorID": 0,
        "windows": 2, "hasfullscreen": false, "lastwindow": "0x55d0c8a4b1e0",
        "lastwindowtitle": "kitty", "ispersistent": false}"#;
    const CLIENTS: &str = r#"[
        {"address": "0x55d0c8a4b1e0", "mapped": true,
         "workspace": {"id": -1337, "name": "mail"}, "class": "kitty"}
    ]"#;

    #[test]
    fn an_app_s_most_recently_focused_window_is_chosen() {
        let clients = r#"[
            {"address": "0x1", "workspace": {"id": 1}, "class": "kitty", "focusHistoryID": 0},
            {"address": "0x2", "workspace": {"id": 2}, "class": "thunderbird", "focusHistoryID": -1},
            {"address": "0x3", "workspace": {"id": 3}, "class": "thunderbird", "focusHistoryID": 4},
            {"address": "0x4", "workspace": {"id": 4}, "class": "thunderbird", "focusHistoryID": 2}
        ]"#;
        let names = ["Thunderbird", "org.mozilla.Thunderbird"];
        assert_eq!(
            app_window(clients, &names).expect("valid").as_deref(),
            Some("0x4"),
            "the lowest history, before one never focused"
        );
        let never = r#"[{"address": "0x2", "workspace": {"id": 2}, "class": "thunderbird"}]"#;
        assert_eq!(
            app_window(never, &names).expect("valid").as_deref(),
            Some("0x2")
        );
        assert_eq!(app_window(clients, &["firefox"]).expect("valid"), None);
        assert!(app_window("{}", &names).is_err());
    }

    #[test]
    fn the_replies_seed_workspaces_active_and_windows() {
        let mut tracker = parse(WORKSPACES, ACTIVE, CLIENTS).expect("valid replies");
        let state = tracker.state();
        assert_eq!(
            state.workspaces().cloned().collect::<Vec<_>>(),
            [
                Workspace {
                    id: -1337,
                    name: "mail".into(),
                    monitor: Some("HDMI-A-1".into()),
                    urgent: false
                },
                Workspace {
                    id: 1,
                    name: "1".into(),
                    monitor: Some("DP-1".into()),
                    urgent: false
                },
            ]
        );
        assert_eq!(state.active(), Some(1));
        assert_eq!(
            state.active_window(),
            Some(("kitty", "kitty")),
            "the active workspace's last window, its class from the clients"
        );

        // The client's `0x…` address matches the bare hex an event carries.
        assert!(tracker.apply(Event::Urgent {
            window: "55d0c8a4b1e0".into()
        }));
    }

    #[test]
    fn hyprland_0_57_string_addressed_replies_match_events_and_skip_special() {
        let workspaces = r#"[
            {"id": 1, "address": "1", "name": "1", "type": "normal", "monitor": "DP-1",
             "monitorID": 0, "windows": 0, "hasfullscreen": false, "lastwindow": "0x0",
             "lastwindowtitle": "", "ispersistent": false},
            {"address": "mail", "name": "mail", "type": "normal", "monitor": "HDMI-A-1",
             "monitorID": 1, "windows": 1, "hasfullscreen": false,
             "lastwindow": "0x55d0c8a4b1e0", "lastwindowtitle": "Inbox", "ispersistent": false},
            {"address": "special:scratch", "name": "scratch", "type": "special", "monitor": "?",
             "monitorID": null, "windows": 0, "hasfullscreen": false, "lastwindow": "0x0",
             "lastwindowtitle": "", "ispersistent": false},
            {"address": "special:notes", "name": "notes", "monitor": "?",
             "monitorID": null, "windows": 0, "hasfullscreen": false, "lastwindow": "0x0",
             "lastwindowtitle": "", "ispersistent": false}
        ]"#;
        let active = r#"{"address": "mail", "name": "mail", "type": "normal",
            "monitor": "HDMI-A-1", "monitorID": 1, "windows": 1, "hasfullscreen": false,
            "lastwindow": "0x55d0c8a4b1e0", "lastwindowtitle": "Inbox", "ispersistent": false}"#;
        let clients = r#"[
            {"address": "0x55d0c8a4b1e0", "mapped": true,
             "workspace": {"address": "mail", "name": "mail"},
             "class": "thunderbird", "focusHistoryID": 0}
        ]"#;

        let mail_event = parse_line("workspacev2>>mail,mail")
            .expect("valid line")
            .expect("handled event");
        let Event::Workspace { id: mail_id, .. } = &mail_event else {
            panic!("expected Event::Workspace, got {mail_event:?}");
        };
        let mail_id = *mail_id;
        assert!(mail_id < 0);

        let mut tracker = parse(workspaces, active, clients).expect("valid 0.57 replies");
        let state = tracker.state();
        assert_eq!(
            state.workspaces().cloned().collect::<Vec<_>>(),
            [
                Workspace {
                    id: mail_id,
                    name: "mail".into(),
                    monitor: Some("HDMI-A-1".into()),
                    urgent: false,
                },
                Workspace {
                    id: 1,
                    name: "1".into(),
                    monitor: Some("DP-1".into()),
                    urgent: false,
                },
            ]
        );
        assert_eq!(state.active(), Some(mail_id));
        assert_eq!(state.active_window(), Some(("thunderbird", "Inbox")));
        assert_eq!(
            app_window(clients, &["Thunderbird"])
                .expect("valid 0.57 clients")
                .as_deref(),
            Some("0x55d0c8a4b1e0")
        );

        // Switch away to workspace 1, then an urgent event for the client on
        // "mail" marks the seeded "mail" workspace urgent.
        let to_one = parse_line("workspacev2>>1,1")
            .expect("valid line")
            .expect("handled event");
        assert!(tracker.apply(to_one));
        assert_eq!(tracker.state().active(), Some(1));

        let urgent = parse_line("urgent>>55d0c8a4b1e0")
            .expect("valid line")
            .expect("handled event");
        assert!(tracker.apply(urgent));
        assert!(
            tracker
                .state()
                .workspaces()
                .find(|workspace| workspace.id == mail_id)
                .expect("mail workspace")
                .urgent
        );

        // Switching back via the string-addressed event clears urgency.
        assert!(tracker.apply(mail_event));
        assert_eq!(tracker.state().active(), Some(mail_id));
        assert!(
            !tracker
                .state()
                .workspaces()
                .find(|workspace| workspace.id == mail_id)
                .expect("mail workspace")
                .urgent
        );
    }

    #[test]
    fn hyprland_0_57_unmapped_and_special_workspace_clients_do_not_fail_snapshot() {
        let workspaces = r#"[
            {"id": 1, "address": "1", "name": "1", "type": "normal", "monitor": "DP-1"},
            {"address": "special:scratch", "name": "scratch", "type": "special", "monitor": "?"}
        ]"#;
        let active = r#"{"id": 1, "address": "1", "name": "1", "type": "normal",
            "monitor": "DP-1", "lastwindow": "0x0", "lastwindowtitle": ""}"#;
        let clients = r#"[
            {"address": "0xdeadbeef", "mapped": false,
             "workspace": {"address": "", "name": ""}, "class": "steam"},
            {"address": "0xfeedface", "mapped": true,
             "workspace": {"address": "special:scratch", "name": "scratch"}, "class": "kitty"}
        ]"#;

        let mut tracker = parse(workspaces, active, clients).expect("valid 0.57 snapshot");
        assert_eq!(
            tracker
                .state()
                .workspaces()
                .map(|workspace| workspace.name.as_str())
                .collect::<Vec<_>>(),
            ["1"]
        );
        assert!(!tracker.apply(Event::Urgent {
            window: "deadbeef".into()
        }));
        assert!(!tracker.apply(Event::Urgent {
            window: "feedface".into()
        }));
    }

    #[test]
    fn a_reply_of_the_wrong_shape_is_an_error() {
        assert!(parse("[]", "{}", "[]").is_err());
        assert!(parse("not json", ACTIVE, "[]").is_err());

        // Missing both `id` and `address` (or empty `address`) is an error.
        let missing_workspace_id = r#"[{"name": "mail", "monitor": "DP-1"}]"#;
        assert!(parse(missing_workspace_id, ACTIVE, "[]").is_err());

        let empty_workspace_address = r#"[{"address": "", "name": "mail", "monitor": "DP-1"}]"#;
        assert!(parse(empty_workspace_address, ACTIVE, "[]").is_err());

        let missing_active_id = r#"{"name": "mail", "monitor": "DP-1"}"#;
        assert!(parse("[]", missing_active_id, "[]").is_err());

        let missing_client_workspace_id =
            r#"[{"address": "0x1", "workspace": {"name": "mail"}, "class": "kitty"}]"#;
        assert!(parse("[]", ACTIVE, missing_client_workspace_id).is_err());
    }
}
