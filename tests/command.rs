//! Commands through the pure core: the text each one sends, and telling
//! success from refusal.

use hyprland_socket::{Error, Raw, Request, command, dispatch};

#[test]
fn switching_layout_names_the_keyboard_and_the_layout() {
  let command = command::SwitchXkbLayout::new("example-keyboard", "next");

  assert_eq!(command.encode(), "switchxkblayout example-keyboard next");
}

#[test]
fn a_raw_dispatcher_is_sent_as_written() {
  assert_eq!(
    dispatch::Dispatch::raw(r#"hl.dsp.focus({ workspace = "2" })"#).encode(),
    r#"dispatch hl.dsp.focus({ workspace = "2" })"#
  );
  assert_eq!(
    dispatch::Dispatch::raw("workspace 2").encode(),
    "dispatch workspace 2"
  );
}

#[test]
fn ok_means_the_command_succeeded() {
  command::SwitchXkbLayout::new("example-keyboard", "next")
    .decode("ok")
    .unwrap();
  dispatch::Dispatch::raw("workspace 2")
    .decode("ok\n")
    .unwrap();
}

#[test]
fn a_refusal_names_the_command_and_keeps_hyprlands_message() {
  let message = "current config provider doesn't support dispatch";
  let error = dispatch::Dispatch::raw("workspace 2")
    .decode(message)
    .unwrap_err();

  assert!(error.to_string().contains(message), "{error}");

  match error {
    Error::Rejected { command, reply } => {
      assert_eq!(command, "dispatch workspace 2");
      assert_eq!(reply, message);
    }
    other => panic!("expected a rejection, got {other:?}"),
  }
}

#[test]
fn a_raw_request_and_its_reply_are_untouched() {
  let request = Raw::new("[[BATCH]]j/status;version");

  assert_eq!(request.encode(), "[[BATCH]]j/status;version");
  assert_eq!(
    request.decode("  unknown request\n\n").unwrap(),
    "  unknown request\n\n"
  );
}
