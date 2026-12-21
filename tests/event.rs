//! Event lines through the pure core.

use hyprland_socket::{Event, EventWorkspace};

/// Shorthand for the workspace an event names.
fn ws(address: &str, name: &str) -> EventWorkspace {
  EventWorkspace::new(address, name)
}

#[test]
fn workspace_events_carry_the_address() {
  assert_eq!(
    Event::parse("workspacev2>>2,2"),
    Event::Workspace(ws("2", "2"))
  );
  assert_eq!(
    Event::parse("createworkspacev2>>special:chat,special:chat"),
    Event::CreateWorkspace(ws("special:chat", "special:chat"))
  );
  assert_eq!(
    Event::parse("destroyworkspacev2>>special:chat,special:chat"),
    Event::DestroyWorkspace(ws("special:chat", "special:chat"))
  );
  assert_eq!(
    Event::parse("moveworkspacev2>>3,3,HDMI-A-1"),
    Event::MoveWorkspace {
      workspace: ws("3", "3"),
      monitor: "HDMI-A-1".to_owned()
    }
  );
  assert_eq!(
    Event::parse("focusedmonv2>>DP-1,special:chat"),
    Event::FocusedMonitor {
      monitor: "DP-1".to_owned(),
      workspace: "special:chat".to_owned()
    }
  );
}

#[test]
fn workspace_events_before_057_carry_the_id_as_address() {
  assert_eq!(
    Event::parse("destroyworkspacev2>>-98,special:magic"),
    Event::DestroyWorkspace(ws("-98", "special:magic"))
  );
  assert_eq!(
    Event::parse("focusedmonv2>>DP-1,4"),
    Event::FocusedMonitor {
      monitor: "DP-1".to_owned(),
      workspace: "4".to_owned()
    }
  );
}

#[test]
fn names_containing_commas_come_through_whole() {
  assert_eq!(
    Event::parse("moveworkspacev2>>3,code, misc,HDMI-A-1"),
    Event::MoveWorkspace {
      workspace: ws("3", "code, misc"),
      monitor: "HDMI-A-1".to_owned()
    }
  );
  assert_eq!(
    Event::parse("renameworkspace>>3,code, misc"),
    Event::RenameWorkspace {
      address: "3".to_owned(),
      name: "code, misc".to_owned()
    }
  );
  assert_eq!(
    Event::parse("activelayout>>example-keyboard,English (US, intl., with dead keys)"),
    Event::ActiveLayout {
      keyboard: "example-keyboard".to_owned(),
      layout: "English (US, intl., with dead keys)".to_owned()
    }
  );
}

#[test]
fn urgent_names_the_window_as_queries_do() {
  let urgent = Event::Urgent {
    window: "0x5581c0a10040".to_owned(),
  };

  assert_eq!(Event::parse("urgent>>5581c0a10040"), urgent);
  assert_eq!(Event::parse("urgent>>0x5581c0a10040"), urgent);
}

#[test]
fn the_default_submap_is_empty() {
  assert_eq!(Event::parse("submap>>"), Event::Submap(String::new()));
  assert_eq!(
    Event::parse("submap>>resize"),
    Event::Submap("resize".to_owned())
  );
}

#[test]
fn unreadable_lines_become_unknown_events_with_their_raw_text() {
  for (line, name, data) in [
    ("destroyworkspacev2>>", "destroyworkspacev2", ""),
    ("moveworkspacev2>>1", "moveworkspacev2", "1"),
    ("workspacev2>>,2", "workspacev2", ",2"),
    ("urgent>>", "urgent", ""),
    ("addedlater>>a,b>>c", "addedlater", "a,b>>c"),
    ("garbage", "garbage", ""),
    ("", "", ""),
  ] {
    assert_eq!(
      Event::parse(line),
      Event::Unknown {
        name: name.to_owned(),
        data: data.to_owned()
      },
      "{line:?}"
    );
  }
}
