//! Queries through the pure core: the text each one sends and the reply it
//! decodes, from fixtures.

use hyprland_socket::{Error, Request, query};

#[test]
fn queries_ask_for_json() {
  assert_eq!(query::Workspaces.encode(), "j/workspaces");
  assert_eq!(query::ActiveWorkspace.encode(), "j/activeworkspace");
  assert_eq!(query::Monitors.encode(), "j/monitors");
  assert_eq!(query::Clients.encode(), "j/clients");
  assert_eq!(query::Devices.encode(), "j/devices");
  assert_eq!(query::Status.encode(), "j/status");
}

#[test]
fn workspaces_carry_an_address_and_an_optional_id() {
  let workspaces = query::Workspaces
    .decode(include_str!("fixtures/queries/workspaces.json"))
    .unwrap();

  assert_eq!(workspaces.len(), 3);

  let numbered = &workspaces[0];

  assert_eq!(numbered.address, "1");
  assert_eq!(numbered.id, Some(1));
  assert_eq!(numbered.name, "1");
  assert_eq!(numbered.monitor, "DP-3");
  assert_eq!(numbered.windows, 2);
  assert!(!numbered.has_fullscreen);
  assert_eq!(numbered.last_window, "0x5581c0a10020");
  assert_eq!(numbered.last_window_title, "Picture-in-Picture");
  assert!(!numbered.is_special());

  let special = &workspaces[2];

  assert_eq!(special.address, "special:chat");
  assert_eq!(special.id, None);
  assert!(special.is_special());
}

#[test]
fn workspaces_before_057_use_the_id_as_address() {
  let workspaces = query::Workspaces
    .decode(include_str!("fixtures/legacy/workspaces.json"))
    .unwrap();

  let identities: Vec<_> = workspaces
    .iter()
    .map(|w| (w.address.as_str(), w.id, w.name.as_str()))
    .collect();

  assert_eq!(
    identities,
    [
      ("1", Some(1), "1"),
      ("-98", Some(-98), "special:magic"),
      ("-1337", Some(-1337), "code, misc"),
    ]
  );

  assert!(workspaces[1].is_special());
}

#[test]
fn active_workspace_is_a_single_workspace() {
  let active = query::ActiveWorkspace
    .decode(include_str!("fixtures/queries/activeworkspace.json"))
    .unwrap();

  assert_eq!(active.address, "1");
}

#[test]
fn monitors_show_a_workspace_and_maybe_a_special_one() {
  let monitors = query::Monitors
    .decode(include_str!("fixtures/queries/monitors.json"))
    .unwrap();

  assert_eq!(monitors[0].id, 1);

  assert_eq!(monitors[0].name, "DP-3");
  assert!(monitors[0].focused);
  assert_eq!(monitors[0].active_workspace.address, "1");
  assert_eq!(monitors[0].special_workspace, None);

  let legacy = query::Monitors
    .decode(include_str!("fixtures/legacy/monitors.json"))
    .unwrap();

  assert_eq!(legacy[0].active_workspace.address, "-1337");

  assert_eq!(legacy[0].special_workspace, None);

  let special = legacy[1].special_workspace.as_ref().unwrap();

  assert_eq!(special.address, "-98");
  assert_eq!(special.name, "special:magic");
}

#[test]
fn clients_name_the_workspace_holding_them() {
  let clients = query::Clients
    .decode(include_str!("fixtures/queries/clients.json"))
    .unwrap();

  let chat = &clients[0];

  assert_eq!(chat.address, "0x5581c0a10040");
  assert_eq!(chat.class, "org.example.chat");
  assert_eq!(chat.title, "Chat");
  assert_eq!(chat.pid, 4001);
  assert_eq!(chat.workspace.address, "special:chat");
  assert_eq!(chat.workspace.id, None);
  assert_eq!(clients[2].title, "Example page, with a comma");

  let legacy = query::Clients
    .decode(include_str!("fixtures/legacy/clients.json"))
    .unwrap();

  assert_eq!(legacy[0].workspace.address, "-98");
}

#[test]
fn devices_name_the_main_keyboard_and_its_layout() {
  let devices = query::Devices
    .decode(include_str!("fixtures/queries/devices.json"))
    .unwrap();

  let main = devices.keyboards.iter().find(|k| k.main).unwrap();

  assert_eq!(main.name, "example-keyboard");
  assert_eq!(main.active_keymap, "English (US)");
}

#[test]
fn status_names_the_config_provider() {
  let status = query::Status
    .decode(include_str!("fixtures/queries/status.json"))
    .unwrap();

  assert_eq!(status.config_provider, "lua");
}

#[test]
fn fields_added_by_a_newer_hyprland_are_ignored() {
  let status = query::Status
    .decode(r#"{"configProvider":"lua","addedLater":{"nested":[1,2]}}"#)
    .unwrap();

  assert_eq!(status.config_provider, "lua");
}

#[test]
fn an_undecodable_reply_names_the_request_and_keeps_the_reply() {
  let error = query::Status.decode("unknown request").unwrap_err();

  assert!(error.to_string().contains("j/status"), "{error}");
  assert!(error.to_string().contains("unknown request"), "{error}");

  match error {
    Error::Decode { request, reply, .. } => {
      assert_eq!(request, "j/status");
      assert_eq!(reply, "unknown request");
    }
    other => panic!("expected a decode error, got {other:?}"),
  }
}

#[test]
fn a_long_undecodable_reply_is_shortened_in_the_message_only() {
  let reply = "é".repeat(5000);
  let error = query::Clients.decode(&reply).unwrap_err();

  assert!(error.to_string().len() < 1000);
  assert!(matches!(error, Error::Decode { reply: kept, .. } if kept == reply));
}

#[test]
fn an_open_special_workspace_is_identified_by_address() {
  let monitors = query::Monitors
        .decode(
            r#"[{"id":1,"name":"DP-3","focused":false,
                "activeWorkspace":{"address":"1","id":1,"type":"normal","name":"1"},
                "specialWorkspace":{"address":"special:chat","type":"special","name":"special:chat"}}]"#,
        )
        .unwrap();

  let special = monitors[0].special_workspace.as_ref().unwrap();

  assert_eq!(special.address, "special:chat");
  assert_eq!(special.id, None);
}

#[test]
fn plugins_carry_what_they_say_about_themselves() {
  assert_eq!(query::Plugins.encode(), "j/plugin list");

  let plugins = query::Plugins
    .decode(include_str!("fixtures/composed/plugin list.json"))
    .unwrap();

  assert_eq!(plugins.len(), 2);

  assert_eq!(plugins[0].name, "example-bars");
  assert_eq!(plugins[0].author, "Example Author");
  assert_eq!(plugins[0].handle, "5581c0b20040");
  assert_eq!(plugins[0].version, "1.2");
  assert_eq!(plugins[0].description, "Adds \"title bars\" to windows");
  assert_eq!(plugins[1].name, "example-expo");

  assert_eq!(query::Plugins.decode("[]").unwrap(), []);
}
