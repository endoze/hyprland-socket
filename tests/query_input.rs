//! Queries about input: devices, key bindings, global shortcuts, the submap
//! and the cursor.

use hyprland_socket::{Error, Request, Tablet, query};

#[test]
fn queries_ask_for_json() {
  assert_eq!(query::Binds.encode(), "j/binds");
  assert_eq!(query::GlobalShortcuts.encode(), "j/globalshortcuts");
  assert_eq!(query::Submap.encode(), "j/submap");
  assert_eq!(query::CursorPosition.encode(), "j/cursorpos");
}

#[test]
fn every_kind_of_device_is_listed() {
  let devices = query::Devices
    .decode(include_str!("fixtures/composed/devices.json"))
    .unwrap();

  let mouse = &devices.mice[0];

  assert_eq!(mouse.address, "0x5581c0b20010");
  assert_eq!(mouse.name, "example-mouse");
  assert_eq!(mouse.default_speed, -0.25);
  assert_eq!(mouse.scroll_factor, Some(1.5));

  let keyboard = &devices.keyboards[0];

  assert_eq!(keyboard.address, "0x5581c0b20040");
  assert_eq!(keyboard.rules, "evdev");
  assert_eq!(keyboard.model, "pc105");
  assert_eq!(keyboard.layout, "us,de");
  assert_eq!(keyboard.variant, ",nodeadkeys");
  assert_eq!(keyboard.options, "grp:alt_shift_toggle");
  assert_eq!(keyboard.active_layout_index, Some(1));
  assert_eq!(keyboard.active_keymap, "German (no dead keys)");
  assert!(keyboard.caps_lock);
  assert!(keyboard.num_lock);
  assert!(keyboard.main);

  assert_eq!(devices.touch[0].address, "0x5581c0b20090");
  assert_eq!(devices.touch[0].name, "example-touchscreen");
  assert_eq!(devices.switches[0].address, "0x5581c0b200a0");
  assert_eq!(devices.switches[0].name, "example-lid-switch");
}

#[test]
fn an_unset_scroll_factor_is_absent() {
  let devices = query::Devices
    .decode(include_str!("fixtures/queries/devices.json"))
    .unwrap();

  assert_eq!(devices.mice[0].scroll_factor, None);

  assert!(devices.tablets.is_empty());
}

#[test]
fn tablets_pads_and_tools_are_told_apart() {
  let devices = query::Devices
    .decode(include_str!("fixtures/composed/devices.json"))
    .unwrap();
  let [
    Tablet::Pad {
      belongs_to: Some(owner),
      ..
    },
    Tablet::Pad {
      belongs_to: None, ..
    },
    Tablet::Tablet { address, name, .. },
    Tablet::Tool { address: tool, .. },
  ] = devices.tablets.as_slice()
  else {
    panic!("unexpected tablets: {:?}", devices.tablets);
  };

  assert_eq!(owner.address, *address);
  assert_eq!(owner.name, "example-tablet");
  assert_eq!(name, "example-tablet");
  assert_eq!(tool, "0x5581c0b20080");
}

#[test]
fn a_kind_of_tablet_added_later_is_kept() {
  let devices = query::Devices
    .decode(r#"{"tablets":[{"address":"0x1","type":"tabletDial"}]}"#)
    .unwrap();

  assert!(matches!(
    &devices.tablets[0],
    Tablet::Other { address, kind, .. } if address == "0x1" && kind == "tabletDial"
  ));
}

#[test]
fn a_keyboard_without_an_active_layout_is_a_decode_error() {
  let reply = include_str!("fixtures/queries/devices.json").replace(
    r#""active_layout_index": 0"#,
    r#""active_layout_index": none"#,
  );
  let error = query::Devices.decode(&reply).unwrap_err();

  assert!(matches!(error, Error::Decode { reply: kept, .. } if kept == reply));
}

#[test]
fn binds_report_their_key_and_flags() {
  let binds = query::Binds
    .decode(include_str!("fixtures/queries/binds.json"))
    .unwrap();

  assert_eq!(binds[0].key, "Q");

  assert_eq!(binds[0].modmask, 64);
  assert_eq!(binds[0].submap, "");
  assert!(!binds[0].submap_universal);
  assert_eq!(binds[0].dispatcher, "HL.Dispatcher(close)");
  assert_eq!(binds[0].arg, "7");
  assert_eq!((binds[1].key.as_str(), binds[1].keycode), ("", 20));
  assert!(binds[2].mouse);
  assert!(binds[3].locked);
  assert!(binds[3].repeat);
}

#[test]
fn binds_report_their_submap_and_description() {
  let binds = query::Binds
    .decode(include_str!("fixtures/composed/binds.json"))
    .unwrap();

  let bind = &binds[0];

  assert!(bind.release);
  assert!(bind.long_press);
  assert!(bind.non_consuming);
  assert!(bind.auto_consuming);
  assert!(bind.catch_all);
  assert!(bind.allow_input_capture);
  assert_eq!(bind.modmask, 65);
  assert_eq!(bind.submap, "resize, fine");
  assert!(bind.submap_universal);
  assert_eq!(bind.description.as_deref(), Some(r#"Leave "resize""#));

  let plain = query::Binds
    .decode(include_str!("fixtures/queries/binds.json"))
    .unwrap();

  assert_eq!(plain[0].description, None);
}

#[test]
fn global_shortcuts_may_name_their_trigger() {
  let shortcuts = query::GlobalShortcuts
    .decode(include_str!("fixtures/composed/globalshortcuts.json"))
    .unwrap();

  assert_eq!(shortcuts[0].name, "org.example.chat:toggle-mute");

  assert_eq!(shortcuts[0].description, "Toggle mute");
  assert_eq!(shortcuts[0].app_id, None);
  assert_eq!(shortcuts[0].trigger, None);
  assert_eq!(shortcuts[1].app_id.as_deref(), Some("org.example.player"));
  assert_eq!(shortcuts[1].trigger.as_deref(), Some("SUPER + P"));

  let none = query::GlobalShortcuts
    .decode(include_str!("fixtures/queries/globalshortcuts.json"))
    .unwrap();

  assert!(none.is_empty());
}

#[test]
fn the_default_submap_is_absent() {
  let default = query::Submap
    .decode(include_str!("fixtures/queries/submap.json"))
    .unwrap();

  assert_eq!(default, None);

  let resize = query::Submap.decode("\"resize, \\\"fine\\\"\"\n").unwrap();

  assert_eq!(resize.as_deref(), Some(r#"resize, "fine""#));
}

#[test]
fn the_cursor_position_is_in_layout_coordinates() {
  let cursor = query::CursorPosition
    .decode(include_str!("fixtures/queries/cursorpos.json"))
    .unwrap();

  assert_eq!((cursor.x, cursor.y), (1280, 720));
}
