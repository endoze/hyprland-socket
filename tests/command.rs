//! Commands through the pure core: the text each one sends, and telling
//! success from refusal.

use hyprland_socket::command::{NotifyIcon, OutputBackend, XkbLayout};
use hyprland_socket::{Color, Error, Raw, Request, command, dispatch};
use std::time::Duration;

#[test]
fn switching_layout_names_the_keyboard_and_the_layout() {
  let command = command::SwitchXkbLayout::new("example-keyboard", "next").unwrap();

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
    .unwrap()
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

#[test]
fn reloading_can_reset_everything() {
  assert_eq!(command::Reload::new().encode(), "reload");
  assert_eq!(command::Reload::full_reset().encode(), "reload full-reset");
}

#[test]
fn shaders_reload_from_the_defaults_or_a_directory() {
  assert_eq!(command::ReloadShaders::new().encode(), "reloadshaders");
  assert_eq!(
    command::ReloadShaders::from_dir("/tmp/shaders")
      .unwrap()
      .encode(),
    "/reloadshaders /tmp/shaders"
  );
}

#[test]
fn a_notification_has_an_icon_a_duration_and_a_message() {
  let notify = command::Notify::new(
    NotifyIcon::Ok,
    Duration::from_millis(2500),
    "Saved  to disk",
  );

  assert_eq!(
    notify.encode(),
    "notify 5 2500 0 fontsize:13 Saved  to disk"
  );
  assert_eq!(
    notify.color(Color::rgb(255, 128, 0)).font_size(20).encode(),
    "notify 5 2500 rgba(ff8000ff) fontsize:20 Saved  to disk"
  );
}

#[test]
fn notification_icons_are_sent_as_hyprlands_numbers() {
  let icons = [
    (NotifyIcon::Warning, "0"),
    (NotifyIcon::Info, "1"),
    (NotifyIcon::Hint, "2"),
    (NotifyIcon::Error, "3"),
    (NotifyIcon::Confused, "4"),
    (NotifyIcon::Ok, "5"),
    (NotifyIcon::None, "6"),
  ];

  for (icon, number) in icons {
    let notify = command::Notify::new(icon, Duration::from_secs(1), "hi");

    assert_eq!(
      notify.encode(),
      format!("notify {number} 1000 0 fontsize:13 hi")
    );
  }
}

#[test]
fn notifications_are_dismissed_all_at_once_or_oldest_first() {
  assert_eq!(command::DismissNotify::all().encode(), "dismissnotify");
  assert_eq!(
    command::DismissNotify::oldest(2).encode(),
    "dismissnotify 2"
  );
}

#[test]
fn the_error_banner_is_set_and_cleared() {
  assert_eq!(
    command::SetError::new(Color::rgba(1, 2, 3, 128), "bad a/b option").encode(),
    "/seterror rgba(01020380) bad a/b option"
  );
  assert_eq!(command::SetError::clear().encode(), "seterror disable");
}

#[test]
fn a_layout_is_the_next_the_previous_or_an_index() {
  let layouts = [
    (XkbLayout::Next, "next"),
    (XkbLayout::Previous, "prev"),
    (XkbLayout::Index(1), "1"),
  ];

  for (layout, text) in layouts {
    assert_eq!(
      command::SwitchXkbLayout::new("main", layout)
        .unwrap()
        .encode(),
      format!("switchxkblayout main {text}")
    );
  }
}

#[test]
fn a_cursor_theme_name_may_hold_spaces() {
  assert_eq!(
    command::SetCursor::new("Example Cursors", 24).encode(),
    "/setcursor Example Cursors 24"
  );
}

#[test]
fn outputs_are_created_on_a_backend_and_removed_by_name() {
  let create = command::CreateOutput::new(OutputBackend::Headless);

  assert_eq!(create.encode(), "output create headless");
  assert_eq!(
    create.name("virtual-1").unwrap().encode(),
    "output create headless virtual-1"
  );
  assert_eq!(
    command::CreateOutput::new(OutputBackend::Wayland).encode(),
    "output create wayland"
  );
  assert_eq!(
    command::CreateOutput::new(OutputBackend::Auto).encode(),
    "output create auto"
  );
  assert_eq!(
    command::RemoveOutput::new("virtual-1").unwrap().encode(),
    "output remove virtual-1"
  );
}

#[test]
fn plugins_are_loaded_and_unloaded_by_path() {
  assert_eq!(
    command::LoadPlugin::new("/opt/example.so")
      .unwrap()
      .encode(),
    "plugin load /opt/example.so"
  );
  assert_eq!(
    command::UnloadPlugin::new("/opt/example.so")
      .unwrap()
      .encode(),
    "plugin unload /opt/example.so"
  );
}

#[test]
fn kill_mode_and_lua_code() {
  assert_eq!(command::Kill.encode(), "kill");
  assert_eq!(
    command::Eval::new("local a = 1\nprint(a / 2)").encode(),
    "eval local a = 1\nprint(a / 2)"
  );
}

#[test]
fn arguments_hyprland_would_split_are_refused() {
  let refused = [
    (
      command::LoadPlugin::new("/opt/my plugin.so").map(drop),
      "plugin load /opt/my plugin.so",
    ),
    (command::UnloadPlugin::new("").map(drop), "plugin unload "),
    (
      command::RemoveOutput::new("virtual 1").map(drop),
      "output remove virtual 1",
    ),
    (
      command::CreateOutput::new(OutputBackend::Auto)
        .name("virtual 1")
        .map(drop),
      "output create auto virtual 1",
    ),
    (
      command::ReloadShaders::from_dir("/tmp/my shaders").map(drop),
      "/reloadshaders /tmp/my shaders",
    ),
    (
      command::SwitchXkbLayout::new("example keyboard", "next").map(drop),
      "switchxkblayout example keyboard next",
    ),
    (
      command::SwitchXkbLayout::new("", "next").map(drop),
      "switchxkblayout  next",
    ),
    (
      command::SwitchXkbLayout::new("main", "1 2").map(drop),
      "switchxkblayout main 1 2",
    ),
    (
      command::SwitchXkbLayout::new("main", "").map(drop),
      "switchxkblayout main ",
    ),
  ];

  for (result, text) in refused {
    match result {
      Err(Error::InvalidRequest { request, .. }) => assert_eq!(request, text),
      other => panic!("expected `{text}` to be refused, got {other:?}"),
    }
  }
}

/// Expects `command` to accept `ok`, and to report `refusal` as written.
fn assert_ok_or_refused(command: &dyn Request<Reply = ()>, refusal: &str) {
  command.decode("ok").unwrap();

  match command.decode(refusal) {
    Err(Error::Rejected {
      command: sent,
      reply,
    }) => {
      assert_eq!(sent, command.encode());
      assert_eq!(reply, refusal);
    }
    other => panic!("expected `{refusal}` to be a rejection, got {other:?}"),
  }
}

#[test]
fn every_command_succeeds_or_keeps_hyprlands_reason() {
  assert_ok_or_refused(&command::Reload::new(), "unknown request");
  assert_ok_or_refused(&command::ReloadShaders::new(), "error");
  assert_ok_or_refused(
    &command::Notify::new(NotifyIcon::Info, Duration::MAX, "hi"),
    "invalid arg 2",
  );
  assert_ok_or_refused(&command::DismissNotify::all(), "invalid arg 1");
  assert_ok_or_refused(&command::SetError::clear(), "var 1 not color or disable");
  assert_ok_or_refused(
    &command::SwitchXkbLayout::new("all", XkbLayout::Index(9)).unwrap(),
    "layout idx out of range of 1\nlayout idx out of range of 2\n",
  );
  assert_ok_or_refused(&command::SetCursor::new("", 0), "size not positive");
  assert_ok_or_refused(
    &command::CreateOutput::new(OutputBackend::Wayland),
    "no backend replied to the request",
  );
  assert_ok_or_refused(
    &command::RemoveOutput::new("DP-3").unwrap(),
    "cannot remove a real display. Use the monitor keyword.",
  );
  assert_ok_or_refused(
    &command::LoadPlugin::new("/opt/example.so").unwrap(),
    "Cannot load a plugin twice!",
  );
  assert_ok_or_refused(
    &command::UnloadPlugin::new("/opt/example.so").unwrap(),
    "plugin not loaded",
  );
  assert_ok_or_refused(&command::Kill, "unknown request");
  assert_ok_or_refused(
    &command::Eval::new("nope()"),
    "error: attempt to call a nil value (global 'nope')",
  );
}

#[test]
fn repl_returns_what_the_code_prints_and_returns() {
  let repl = command::Repl::new("print('gaps') return #'a/b', true");

  assert_eq!(repl.encode(), "/repl print('gaps') return #'a/b', true");
  assert_eq!(repl.decode("gaps\n3\ttrue").unwrap(), "gaps\n3\ttrue");
}

#[test]
fn repl_passes_on_a_lua_error_as_text() {
  let error = "error: attempt to call a nil value (global 'nope')";

  assert_eq!(command::Repl::new("nope()").decode(error).unwrap(), error);
}
