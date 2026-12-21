//! Queries about workspaces, monitors, windows and layers: every field, and
//! the format before Hyprland 0.57.

use hyprland_socket::{
  Edges, Error, FullscreenMode, Request, WindowSelector, WorkspaceKind, query,
};

#[test]
fn queries_ask_for_json() {
  assert_eq!(query::AllMonitors.encode(), "j/monitors all");
  assert_eq!(query::ActiveWindow.encode(), "j/activewindow");
  assert_eq!(query::WorkspaceRules.encode(), "j/workspacerules");
  assert_eq!(query::Layers.encode(), "j/layers");
  assert_eq!(
    query::Decorations::new(WindowSelector::address("0x5581c0a10040"))
      .unwrap()
      .encode(),
    "j/decorations address:0x5581c0a10040"
  );
}

#[test]
fn named_workspaces_have_an_address_but_no_id() {
  let workspaces = query::Workspaces
    .decode(include_str!("fixtures/composed/workspaces.json"))
    .unwrap();

  let named = &workspaces[0];

  assert_eq!(named.address, "code, misc");
  assert_eq!(named.id, None);
  assert_eq!(named.kind, WorkspaceKind::Normal);
  assert_eq!(named.name, "code, misc");
  assert_eq!(named.monitor, "DP-3");
  assert_eq!(named.monitor_id, Some(1));
  assert_eq!(named.windows, 2);
  assert!(named.has_fullscreen);
  assert_eq!(named.last_window, "0x5581c0a10050");
  assert_eq!(named.last_window_title, r#"say "hi""#);
  assert!(named.is_persistent);
  assert_eq!(named.tiled_layout, "master");

  let special = &workspaces[2];

  assert_eq!(special.address, "special:notes, drafts");
  assert_eq!(special.kind, WorkspaceKind::Special);

  let active = query::ActiveWorkspace
    .decode(include_str!("fixtures/composed/activeworkspace.json"))
    .unwrap();

  assert_eq!(active, *named);
}

#[test]
fn a_workspace_can_have_no_monitor_and_a_misleading_name() {
  let workspaces = query::Workspaces
    .decode(include_str!("fixtures/composed/workspaces.json"))
    .unwrap();

  let renamed = &workspaces[1];

  assert_eq!(renamed.address, "3");
  assert_eq!(renamed.name, "special:not really");
  assert!(!renamed.is_special());
  assert_eq!(renamed.monitor_id, None);
}

#[test]
fn the_active_workspace_before_057_uses_the_id_as_address() {
  let active = query::ActiveWorkspace
    .decode(include_str!("fixtures/legacy/activeworkspace.json"))
    .unwrap();

  assert_eq!(active.address, "-1337");

  assert_eq!(active.id, Some(-1337));
  assert_eq!(active.name, "code, misc");
  assert_eq!(active.kind, WorkspaceKind::Normal);
}

#[test]
fn no_active_workspace_is_a_decode_error() {
  let error = query::ActiveWorkspace.decode("unsafe state").unwrap_err();

  assert!(matches!(error, Error::Decode { reply, .. } if reply == "unsafe state"));
}

#[test]
fn monitors_report_their_mode_and_state() {
  let monitors = query::AllMonitors
    .decode(include_str!("fixtures/composed/monitors all.json"))
    .unwrap();

  let monitor = &monitors[0];

  assert_eq!(monitor.id, 1);
  assert_eq!(monitor.name, "DP-3");
  assert_eq!(monitor.description, "Example Corp Display 27 0x00000001");
  assert_eq!(monitor.make, "Example Corp");
  assert_eq!(monitor.model, "Display 27");
  assert_eq!(monitor.serial, "0x00000001");
  assert_eq!((monitor.width, monitor.height), (3840, 2160));
  assert_eq!(
    (monitor.physical_width, monitor.physical_height),
    (590, 330)
  );
  assert_eq!(monitor.refresh_rate, 119.999);
  assert_eq!((monitor.x, monitor.y), (0, -2160));
  assert_eq!(monitor.scale, 1.5);
  assert_eq!(monitor.transform, 3);
  assert!(monitor.focused);
  assert!(monitor.dpms_status);
  assert!(monitor.vrr);
  assert!(monitor.actively_tearing);
  assert!(!monitor.disabled);
  assert_eq!(monitor.current_format, "XRGB8888");
  assert_eq!(monitor.available_modes, ["3840x2160@120.00Hz"]);
  assert_eq!(monitor.color_management_preset, "srgb");
  assert_eq!(monitor.sdr_brightness, 1.0);
  assert_eq!(monitor.sdr_saturation, 1.0);
  assert_eq!(monitor.sdr_min_luminance, 0.2);
  assert_eq!(monitor.sdr_max_luminance, 80);
  assert!(monitor.hardware_cursors_in_use);
  assert_eq!(monitor.hardware_details.backend, "drm");
  assert!(!monitor.hardware_details.hdr);
  assert!(monitor.hardware_details.chroma);
  assert!(!monitor.hardware_details.bt2020);
  assert!(monitor.hardware_details.vrr_capable);
}

#[test]
fn reserved_space_is_read_in_hyprlands_left_first_order() {
  let monitors = query::AllMonitors
    .decode(include_str!("fixtures/composed/monitors all.json"))
    .unwrap();

  assert_eq!(monitors[0].reserved, Edges::new(2, 3, 4, 1));
}

#[test]
fn monitors_name_the_window_shown_directly_or_why_there_is_none() {
  let shown = query::AllMonitors
    .decode(include_str!("fixtures/composed/monitors all.json"))
    .unwrap();

  assert_eq!(shown[0].solitary.as_deref(), Some("0x5581c0a10050"));

  assert_eq!(
    shown[0].direct_scanout_to.as_deref(),
    Some("0x5581c0a10050")
  );
  assert!(shown[0].solitary_blocked_by.is_empty());
  assert!(shown[0].tearing_blocked_by.is_empty());
  assert!(shown[0].direct_scanout_blocked_by.is_empty());

  let blocked = query::Monitors
    .decode(include_str!("fixtures/queries/monitors.json"))
    .unwrap();

  assert_eq!(blocked[0].solitary, None);

  assert_eq!(blocked[0].direct_scanout_to, None);
  assert_eq!(blocked[0].solitary_blocked_by, ["WINDOWED", "CANDIDATE"]);
  assert_eq!(
    blocked[0].tearing_blocked_by,
    ["NOT_TORN", "USER", "CANDIDATE"]
  );
  assert_eq!(
    blocked[0].direct_scanout_blocked_by,
    ["USER", "SW", "CANDIDATE"]
  );
}

#[test]
fn monitors_show_named_and_special_workspaces_by_address() {
  let monitors = query::AllMonitors
    .decode(include_str!("fixtures/composed/monitors all.json"))
    .unwrap();

  assert_eq!(monitors[0].active_workspace.address, "code, misc");

  assert_eq!(monitors[0].active_workspace.kind, WorkspaceKind::Normal);

  let special = monitors[0].special_workspace.as_ref().unwrap();

  assert_eq!(special.address, "special:notes, drafts");
  assert_eq!(special.id, None);
  assert_eq!(special.kind, WorkspaceKind::Special);
}

#[test]
fn disabled_and_mirroring_monitors_are_listed_too() {
  let monitors = query::AllMonitors
    .decode(include_str!("fixtures/composed/monitors all.json"))
    .unwrap();

  assert_eq!(monitors[0].mirror_of, None);

  assert!(monitors[1].disabled);
  assert_eq!(monitors[1].mirror_of, Some(1));
  assert_eq!(monitors[1].active_workspace.address, "");
  assert_eq!(monitors[1].special_workspace, None);
}

#[test]
fn windows_report_every_property() {
  let clients = query::Clients
    .decode(include_str!("fixtures/composed/clients.json"))
    .unwrap();

  let window = &clients[0];

  assert_eq!(window.address, "0x5581c0a10050");
  assert!(window.mapped);
  assert!(!window.hidden);
  assert!(window.visible);
  assert!(window.accepts_input);
  assert_eq!(window.at, [-1920, 50]);
  assert_eq!(window.size, [1896, 1018]);
  assert_eq!(window.workspace.address, "code, misc");
  assert_eq!(window.workspace.id, None);
  assert!(!window.floating);
  assert_eq!(window.monitor, Some(1));
  assert_eq!(window.class, "org.example.player");
  assert_eq!(window.title, r#"say "hi""#);
  assert_eq!(window.initial_class, "org.example.player");
  assert_eq!(window.initial_title, "Player");
  assert_eq!(window.pid, 4005);
  assert!(window.xwayland);
  assert!(!window.pinned);
  assert!(window.pin_fullscreened);
  assert_eq!(window.fullscreen, FullscreenMode::Maximized);
  assert_eq!(window.fullscreen_client, FullscreenMode::Fullscreen);
  assert_eq!(window.fullscreen_handler, "scrolling");
  assert!(!window.allowed_over_fullscreen);
  assert_eq!(window.grouped, ["0x5581c0a10050", "0x5581c0a10060"]);
  assert_eq!(window.tags, ["media", "wide*"]);
  assert_eq!(window.swallowing.as_deref(), Some("0x5581c0a10070"));
  assert_eq!(window.focus_history_id, Some(0));
  assert!(window.inhibiting_idle);
  assert_eq!(window.xdg_tag, "main");
  assert_eq!(window.xdg_description, "Main window");
  assert_eq!(window.content_type, "video");
  assert!(window.tearing_hint);
  assert_eq!(window.stable_id, "18000070");
}

#[test]
fn a_window_that_is_nowhere_has_no_monitor_history_or_swallowed_window() {
  let clients = query::Clients
    .decode(include_str!("fixtures/composed/clients.json"))
    .unwrap();

  let window = &clients[1];

  assert_eq!(window.monitor, None);
  assert_eq!(window.focus_history_id, None);
  assert_eq!(window.swallowing, None);
  assert_eq!(window.fullscreen, FullscreenMode::None);
  assert_eq!(window.workspace.address, "");
}

#[test]
fn tags_that_break_the_json_are_a_decode_error() {
  let reply = r#"[{"address":"0x1","workspace":{"id":1,"name":"1"},"tags":["a"b"]}]"#;
  let error = query::Clients.decode(reply).unwrap_err();

  assert!(matches!(error, Error::Decode { reply: kept, .. } if kept == reply));
}

#[test]
fn the_active_window_is_absent_when_nothing_has_focus() {
  let active = query::ActiveWindow
    .decode(include_str!("fixtures/queries/activewindow.json"))
    .unwrap()
    .unwrap();

  assert_eq!(active.address, "0x5581c0a10010");

  assert_eq!(active.workspace.address, "1");

  assert_eq!(query::ActiveWindow.decode("{}").unwrap(), None);
  assert!(query::ActiveWindow.decode("unknown request").is_err());
}

#[test]
fn the_active_window_before_057_is_read() {
  let active = query::ActiveWindow
    .decode(include_str!("fixtures/legacy/activewindow.json"))
    .unwrap()
    .unwrap();

  assert_eq!(active.workspace.address, "-1337");

  assert_eq!(active.workspace.id, Some(-1337));
  assert_eq!(active.fullscreen, FullscreenMode::Fullscreen);
}

#[test]
fn a_maximized_window_before_042_is_not_fullscreen() {
  let modes = [
    (
      r#""fullscreen":true,"fullscreenMode":1"#,
      FullscreenMode::Maximized,
    ),
    (
      r#""fullscreen":true,"fullscreenMode":0"#,
      FullscreenMode::Fullscreen,
    ),
    (
      r#""fullscreen":false,"fullscreenMode":1"#,
      FullscreenMode::None,
    ),
    (r#""fullscreen":true"#, FullscreenMode::Fullscreen),
    (r#""fullscreen":1"#, FullscreenMode::Maximized),
    (r#""fullscreen":2"#, FullscreenMode::Fullscreen),
    (r#""title":"""#, FullscreenMode::None),
  ];

  for (fields, mode) in modes {
    let reply = format!(r#"[{{"address":"0x1","workspace":{{"id":1,"name":"1"}},{fields}}}]"#);
    let clients = query::Clients.decode(&reply).unwrap();

    assert_eq!(clients[0].fullscreen, mode, "{fields}");
  }
}

#[test]
fn workspace_rules_hold_only_what_they_set() {
  let rules = query::WorkspaceRules
    .decode(include_str!("fixtures/composed/workspacerules.json"))
    .unwrap();

  let full = &rules[0];

  assert_eq!(full.selector, "name:code, misc");
  assert!(full.enabled);
  assert_eq!(
    full.monitor.as_deref(),
    Some("desc:Example Corp Display 27")
  );
  assert_eq!(full.default, Some(true));
  assert_eq!(full.persistent, Some(false));
  assert_eq!(full.gaps_in, Some(Edges::new(1, 2, 3, 4)));
  assert_eq!(full.gaps_out, Some(Edges::new(5, 6, 7, 8)));
  assert_eq!(full.border_size, Some(2));
  assert_eq!(full.border, Some(true));
  assert_eq!(full.rounding, Some(false));
  assert_eq!(full.decorate, Some(true));
  assert_eq!(full.shadow, Some(false));
  assert_eq!(full.default_name.as_deref(), Some("code"));
  assert_eq!(
    full.on_created_empty.as_deref(),
    Some(r#"example-editor "main""#)
  );

  let bare = &rules[1];

  assert_eq!(bare.selector, "special:notes");
  assert!(!bare.enabled);
  assert_eq!(bare.monitor, None);
  assert_eq!(bare.gaps_in, None);

  let none = query::WorkspaceRules
    .decode(include_str!("fixtures/queries/workspacerules.json"))
    .unwrap();

  assert!(none.is_empty());
}

#[test]
fn workspace_rules_before_057_are_enabled() {
  let rules = query::WorkspaceRules
    .decode(include_str!("fixtures/legacy/workspacerules.json"))
    .unwrap();

  assert_eq!(rules[0].selector, "special:magic");

  assert!(rules[0].enabled);
  assert_eq!(rules[0].gaps_out, Some(Edges::new(5, 5, 5, 5)));
}

#[test]
fn layers_are_grouped_by_monitor_and_level() {
  let monitors = query::Layers
    .decode(include_str!("fixtures/queries/layers.json"))
    .unwrap();

  let levels = &monitors["DP-3"];

  assert_eq!(levels.background[0].namespace, "example-wallpaper");
  assert_eq!(levels.top[0].namespace, "example-bar");
  assert!(levels.bottom.is_empty());
  assert!(levels.overlay.is_empty());

  let monitors = query::Layers
    .decode(include_str!("fixtures/composed/layers.json"))
    .unwrap();

  let widget = &monitors["DP-3"].bottom[0];

  assert_eq!(widget.address, "0x5581c0c30030");
  assert_eq!((widget.x, widget.y), (-10.5, 4.0));
  assert_eq!((widget.width, widget.height), (100.25, 20.0));
  assert_eq!(widget.alpha, 0.75);
  assert_eq!(widget.pid, 4012);
  assert_eq!(monitors["DP-3"].overlay[0].namespace, "example-osd");
  assert!(monitors["HDMI-A-1"].top.is_empty());
}

#[test]
fn decorations_are_absent_when_no_window_matches() {
  let query = query::Decorations::new(WindowSelector::Active).unwrap();
  let decorations = query
    .decode(include_str!(
      "fixtures/queries/decorations activewindow.json"
    ))
    .unwrap()
    .unwrap();

  let shown: Vec<_> = decorations
    .iter()
    .map(|d| (d.name.as_str(), d.priority))
    .collect();

  assert_eq!(
    shown,
    [("Drop Shadow", 10), ("Border", 10000), ("Inner Glow", 10)]
  );

  assert_eq!(query.decode("none").unwrap(), None);
}
