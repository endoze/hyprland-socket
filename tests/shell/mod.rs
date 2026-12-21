//! Tests of a client, written once. The test target of each client includes
//! this module, names its client `Socket`, and says how to wait for its calls.

use crate::Socket;
use crate::support::{FakeHyprland, HeldConnection, SIGNATURE};
use hyprland_socket::command::{NotifyIcon, OutputBackend, XkbLayout};
use hyprland_socket::dispatch::Dispatch;
use hyprland_socket::{
  Color, Error, Event, EventWorkspace, Instance, InstanceRoots, PropertyValue, Raw, WindowSelector,
  command, dispatch, query,
};
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// Waits for the outcome of a client's call.
pub trait Wait {
  /// What the call returns once it has finished.
  type Output;

  /// Blocks the test until the call has finished.
  fn wait(self) -> Self::Output;
}

/// Takes items from what a client follows, such as events.
pub trait Follow {
  /// One event or log line, or an error.
  type Item;

  /// Blocks the test until the next item, or returns `None` at the end.
  fn wait_next(&mut self) -> Option<Self::Item>;

  /// Blocks the test until the end, and returns every item left.
  fn wait_all(mut self) -> Vec<Self::Item>
  where
    Self: Sized,
  {
    std::iter::from_fn(|| self.wait_next()).collect()
  }
}

/// Runs each named body against both the fake and the real Hyprland. Bodies
/// must only read, and only assert what holds on any instance.
macro_rules! on_fake_and_live {
    ($($body:ident),* $(,)?) => {
        /// The shared bodies against the fake Hyprland.
        mod fake {
            $(#[test]
            fn $body() {
                let hyprland = crate::support::FakeHyprland::start();

                super::$body(&crate::Socket::new(hyprland.dir()));
            })*
        }

        /// The shared bodies against a real Hyprland, if asked for.
        mod live {
            $(#[test]
            fn $body() {
                if let Some(dir) = crate::support::live_dir() {
                    super::$body(&crate::Socket::new(dir));
                }
            })*
        }
    };
}

on_fake_and_live!(
  the_active_workspace_is_listed,
  one_monitor_has_focus,
  windows_are_on_listed_workspaces,
  at_most_one_keyboard_is_the_main_one,
  status_names_a_config_provider,
  all_monitors_include_the_enabled_ones,
  the_active_window_is_listed,
  layers_are_on_enabled_monitors,
  every_other_query_is_answered,
  options_match_their_descriptions,
  the_active_window_can_be_inspected,
  send_takes_any_request,
  raw_requests_get_the_reply_text,
  a_batch_of_queries_is_answered_in_order,
  the_event_stream_opens,
  the_recent_log_is_readable,
  the_log_can_be_followed,
);

fn the_active_workspace_is_listed(socket: &Socket) {
  let active = socket.active_workspace().wait().unwrap();
  let workspaces = socket.workspaces().wait().unwrap();

  assert!(workspaces.iter().any(|w| w.address == active.address));
}

fn one_monitor_has_focus(socket: &Socket) {
  let monitors = socket.monitors().wait().unwrap();

  assert_eq!(monitors.iter().filter(|m| m.focused).count(), 1);
}

fn windows_are_on_listed_workspaces(socket: &Socket) {
  let workspaces = socket.workspaces().wait().unwrap();

  for client in socket.clients().wait().unwrap() {
    assert!(client.address.starts_with("0x"));
    assert!(
      workspaces
        .iter()
        .any(|w| w.address == client.workspace.address)
    );
  }
}

fn at_most_one_keyboard_is_the_main_one(socket: &Socket) {
  let devices = socket.devices().wait().unwrap();

  assert!(devices.keyboards.iter().filter(|k| k.main).count() <= 1);
}

fn status_names_a_config_provider(socket: &Socket) {
  assert!(
    !socket
      .status()
      .wait()
      .unwrap()
      .config_provider
      .as_str()
      .is_empty()
  );
}

fn all_monitors_include_the_enabled_ones(socket: &Socket) {
  let all = socket.all_monitors().wait().unwrap();

  for monitor in socket.monitors().wait().unwrap() {
    assert!(all.iter().any(|m| m.id == monitor.id));
  }
}

fn the_active_window_is_listed(socket: &Socket) {
  let clients = socket.clients().wait().unwrap();

  if let Some(active) = socket.active_window().wait().unwrap() {
    assert!(clients.iter().any(|c| c.address == active.address));
  }
}

fn layers_are_on_enabled_monitors(socket: &Socket) {
  let monitors = socket.monitors().wait().unwrap();

  for name in socket.layers().wait().unwrap().keys() {
    assert!(monitors.iter().any(|m| m.name == *name));
  }
}

fn every_other_query_is_answered(socket: &Socket) {
  assert!(!socket.version().wait().unwrap().commit.is_empty());
  assert!(!socket.animations().wait().unwrap().animations.is_empty());
  assert!(!socket.splash().wait().unwrap().is_empty());
  assert!(socket.system_info().wait().unwrap().contains("Hyprland"));
  socket.workspace_rules().wait().unwrap();
  socket.binds().wait().unwrap();
  socket.global_shortcuts().wait().unwrap();
  socket.cursor_position().wait().unwrap();
  socket.config_errors().wait().unwrap();
  socket.deprecated_config().wait().unwrap();
  socket.locked().wait().unwrap();
  socket.submap().wait().unwrap();
}

fn options_match_their_descriptions(socket: &Socket) {
  let options = socket.descriptions().wait().unwrap();
  let border = options
    .iter()
    .find(|option| option.name == "general:border_size")
    .unwrap();

  let option = socket.config_option("general.border_size").wait().unwrap();

  assert_eq!(option.value, border.current);
}

fn the_active_window_can_be_inspected(socket: &Socket) {
  if socket.active_window().wait().unwrap().is_none() {
    return;
  }

  assert!(
    socket
      .decorations(WindowSelector::Active)
      .wait()
      .unwrap()
      .is_some()
  );
  assert!(matches!(
    socket
      .window_property(WindowSelector::Active, "max_size")
      .wait()
      .unwrap(),
    PropertyValue::Size(_)
  ));
}

fn send_takes_any_request(socket: &Socket) {
  assert_eq!(
    socket.send(&query::Status).wait().unwrap(),
    socket.status().wait().unwrap()
  );
  assert!(
    socket
      .send(&Raw::new("j/status"))
      .wait()
      .unwrap()
      .contains("configProvider")
  );
}

fn raw_requests_get_the_reply_text(socket: &Socket) {
  assert_eq!(
    socket.request("no-such-request").wait().unwrap(),
    "unknown request"
  );
}

fn a_batch_of_queries_is_answered_in_order(socket: &Socket) {
  let (status, unknown, devices, active) = socket
    .batch((
      query::Status,
      Raw::new("no-such-request"),
      query::Devices,
      query::ActiveWorkspace,
    ))
    .wait()
    .unwrap();

  assert_eq!(status.unwrap(), socket.status().wait().unwrap());

  assert_eq!(unknown.unwrap(), "unknown request");
  assert!(!devices.unwrap().keyboards.is_empty());
  assert!(!active.unwrap().address.is_empty());
}

fn the_event_stream_opens(socket: &Socket) {
  drop(socket.events().wait().unwrap());
}

fn the_recent_log_is_readable(socket: &Socket) {
  assert!(socket.recent_log().wait().unwrap() != "unknown request");
}

fn the_log_can_be_followed(socket: &Socket) {
  drop(socket.follow_log().wait().unwrap());
}

#[test]
fn the_recent_log_is_returned_as_text() {
  let hyprland = FakeHyprland::start();

  assert_eq!(
    Socket::new(hyprland.dir()).recent_log().wait().unwrap(),
    "DEBUG ]: [example] Example Corp display connected\n\
     WARN ]: [example] a message\n\
     over two lines\n\
     DEBUG ]: [example] title \u{fffd}\u{fffd} changed"
  );
}

#[test]
fn following_the_log_yields_new_lines_until_hyprland_closes_the_socket() {
  let hyprland = FakeHyprland::start();
  let lines: Vec<_> = Socket::new(hyprland.dir())
    .follow_log()
    .wait()
    .unwrap()
    .wait_all()
    .into_iter()
    .map(Result::unwrap)
    .collect();

  assert_eq!(
    lines,
    [
      "[example] workspace 2 focused",
      "[example] title \u{fffd}\u{fffd} changed",
      "[example] Example Corp display removed",
    ]
  );
}

#[test]
fn new_log_lines_arrive_while_the_connection_is_open_and_dropping_closes_it() {
  let hyprland = HeldConnection::listen();
  let mut lines = Socket::new(hyprland.dir()).follow_log().wait().unwrap();
  let (request, mut connection) = hyprland.accept();

  assert_eq!(request, "f/rollinglog");

  connection
    .write_all(b"old[LOG] Following log to socket: 57 started\n[example] one\n")
    .unwrap();
  assert_eq!(lines.wait_next().unwrap().unwrap(), "[example] one");

  connection.write_all(b"[example] two\n").unwrap();
  assert_eq!(lines.wait_next().unwrap().unwrap(), "[example] two");

  drop(lines);
  assert_eq!(connection.read(&mut [0; 1]).unwrap(), 0);
}

#[test]
fn replies_that_are_not_utf8_are_still_read() {
  let hyprland = FakeHyprland::with_replies([("title", b"bad \xff title\n")]);
  let socket = Socket::new(hyprland.dir());

  assert_eq!(
    socket.request("title").wait().unwrap(),
    "bad \u{fffd} title\n"
  );
}

#[test]
fn commands_succeed_or_return_hyprlands_refusal() {
  let hyprland = FakeHyprland::with_replies([
    ("switchxkblayout example-keyboard next", b"ok"),
    ("dispatch workspace 2", b"no such dispatcher"),
    (r#"dispatch hl.dsp.focus({ workspace = "2" })"#, b"ok"),
  ]);
  let socket = Socket::new(hyprland.dir());

  socket
    .switch_xkb_layout("example-keyboard", "next")
    .wait()
    .unwrap();
  socket
    .send(&command::SwitchXkbLayout::new("example-keyboard", "next").unwrap())
    .wait()
    .unwrap();
  socket
    .dispatch(r#"hl.dsp.focus({ workspace = "2" })"#)
    .wait()
    .unwrap();

  match socket.dispatch("workspace 2").wait() {
    Err(Error::Rejected { command, reply }) => {
      assert_eq!(command, "dispatch workspace 2");
      assert_eq!(reply, "no such dispatcher");
    }
    other => panic!("expected a rejection, got {other:?}"),
  }
}

#[test]
fn events_arrive_in_order_until_hyprland_closes_the_socket() {
  let hyprland = FakeHyprland::start();
  let events: Vec<_> = Socket::new(hyprland.dir())
    .events()
    .wait()
    .unwrap()
    .wait_all()
    .into_iter()
    .map(Result::unwrap)
    .collect();

  let chat = EventWorkspace::new("special:chat", "special:chat");
  let unknown = |name: &str, data: &str| Event::Unknown {
    name: name.to_owned(),
    data: data.to_owned(),
  };

  assert_eq!(events.len(), 11);
  assert_eq!(events[0], Event::Workspace(EventWorkspace::new("2", "2")));
  assert_eq!(events[4], Event::CreateWorkspace(chat.clone()));
  assert_eq!(events[6], unknown("addedlater", "some,data"));
  assert_eq!(
    events[8],
    Event::Urgent {
      window: "0x5581c0a10040".to_owned()
    }
  );
  assert_eq!(events[10], Event::DestroyWorkspace(chat));
}

#[test]
fn events_arrive_while_the_connection_is_open_and_dropping_closes_it() {
  let hyprland = HeldConnection::listen();
  let mut events = Socket::new(hyprland.dir()).events().wait().unwrap();
  let mut connection = hyprland.accept_subscriber();

  connection.write_all(b"submap>>resize\n").unwrap();
  assert_eq!(
    events.wait_next().unwrap().unwrap(),
    Event::Submap("resize".to_owned())
  );

  drop(events);
  assert_eq!(connection.read(&mut [0; 1]).unwrap(), 0);
}

#[test]
fn a_missing_socket_is_an_io_error() {
  let empty = tempfile::tempdir().unwrap();
  let socket = Socket::new(empty.path());

  assert!(matches!(socket.workspaces().wait(), Err(Error::Io(_))));
  assert!(matches!(socket.events().wait(), Err(Error::Io(_))));
}

/// Leaves a socket at `path` that nothing listens on.
fn leave_socket(path: &Path) {
  drop(UnixListener::bind(path).unwrap());

  // A child process that another test is starting holds a copy of the listener
  // until it runs its program.
  while UnixStream::connect(path).is_ok() {
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn sockets_left_by_a_crash_are_no_instance() {
  let root = tempfile::tempdir().unwrap();
  let dir = root.path().join(SIGNATURE);

  std::fs::create_dir(&dir).unwrap();
  leave_socket(&dir.join(".socket.sock"));
  leave_socket(&dir.join(".socket2.sock"));

  let socket = Socket::new(&dir);

  for err in [
    socket.workspaces().wait().unwrap_err(),
    socket.events().wait().unwrap_err(),
    socket.follow_log().wait().unwrap_err(),
  ] {
    match err {
      Error::NoInstance { signature } => assert_eq!(signature.as_deref(), Some(SIGNATURE)),
      other => panic!("expected no instance, got {other:?}"),
    }
  }
}

#[test]
fn running_instances_are_listed_with_their_details() {
  let hyprland = FakeHyprland::start();
  let instances = InstanceRoots::new([hyprland.root()]).instances().unwrap();

  assert_eq!(instances.len(), 1);
  assert_eq!(instances[0].signature, SIGNATURE);
  assert_eq!(instances[0].pid, std::process::id());
  assert_eq!(instances[0].wayland_socket, "wayland-9");

  let socket = Socket::from_instance(&instances[0]);

  assert_eq!(socket.active_workspace().wait().unwrap().address, "1");
}

/// Writes what an instance leaves in `root`, without listening on its sockets.
fn leave_instance(root: &Path, signature: &str, lock: &str) {
  let dir = root.join(signature);

  std::fs::create_dir_all(&dir).unwrap();
  std::fs::write(dir.join(".socket.sock"), "").unwrap();
  std::fs::write(dir.join("hyprland.lock"), lock).unwrap();
}

#[test]
fn listing_is_oldest_first_and_skips_dead_and_unreadable_instances() {
  let root = tempfile::tempdir().unwrap();
  let running = format!("{}\nwayland-1\n", std::process::id());

  leave_instance(root.path(), "aaaa_1700000200_1", &running);
  leave_instance(root.path(), "bbbb_1700000100_1", &running);
  leave_instance(root.path(), "dead_1700000300_1", "4194305\nwayland-1\n");
  leave_instance(root.path(), "torn_1700000400_1", "");

  let signatures: Vec<_> = InstanceRoots::new([root.path()])
    .instances()
    .unwrap()
    .into_iter()
    .map(|i| i.signature)
    .collect();

  assert_eq!(signatures, ["bbbb_1700000100_1", "aaaa_1700000200_1"]);
}

#[test]
fn listing_reads_lock_files_kept_beside_the_instance_directory() {
  let root = tempfile::tempdir().unwrap();

  std::fs::create_dir(root.path().join(SIGNATURE)).unwrap();
  std::fs::write(
    root.path().join(format!("{SIGNATURE}.lock")),
    format!("{}\nwayland-1\n", std::process::id()),
  )
  .unwrap();

  let instances = InstanceRoots::new([root.path()]).instances().unwrap();

  assert_eq!(instances.len(), 1);
  assert_eq!(instances[0].signature, SIGNATURE);
}

#[test]
fn nothing_running_is_an_empty_list() {
  let root = tempfile::tempdir().unwrap();
  let missing = root.path().join("hypr");

  assert_eq!(InstanceRoots::new([missing]).instances().unwrap(), []);
}

#[test]
fn a_root_that_is_not_a_directory_is_an_empty_list() {
  let file = tempfile::NamedTempFile::new().unwrap();
  let hyprland = FakeHyprland::start();
  let roots = InstanceRoots::new([file.path(), hyprland.root()]);

  assert_eq!(roots.instances().unwrap().len(), 1);
}

/// `/` stands in for a directory another user planted, because only root can
/// give a directory away.
#[test]
fn listing_skips_an_instance_directory_owned_by_another_user() {
  let root = tempfile::tempdir().unwrap();
  let owner = |path: &Path| std::fs::metadata(path).unwrap().uid();

  if owner(Path::new("/")) == owner(root.path()) {
    eprintln!("skipped: `/` belongs to the user running the tests");
    return;
  }

  std::os::unix::fs::symlink("/", root.path().join(SIGNATURE)).unwrap();
  std::fs::write(
    root.path().join(format!("{SIGNATURE}.lock")),
    format!("{}\nwayland-1\n", std::process::id()),
  )
  .unwrap();

  assert_eq!(InstanceRoots::new([root.path()]).instances().unwrap(), []);
}

#[test]
fn an_instance_is_found_in_the_first_root_that_has_it() {
  let preferred = tempfile::tempdir().unwrap();
  let hyprland = FakeHyprland::start();
  let roots = InstanceRoots::new([preferred.path(), hyprland.root()]);

  assert_eq!(roots.find(SIGNATURE).unwrap(), hyprland.dir());

  leave_instance(preferred.path(), SIGNATURE, "1\nwayland-1\n");
  assert_eq!(
    roots.find(SIGNATURE).unwrap(),
    preferred.path().join(SIGNATURE)
  );
}

#[test]
fn a_signature_without_an_instance_is_its_own_error() {
  let root = tempfile::tempdir().unwrap();
  let roots = InstanceRoots::new([root.path()]);

  for missing in ["gone_1700000000_1", ""] {
    match roots.find(missing) {
      Err(Error::NoInstance { signature }) => {
        assert_eq!(signature.as_deref(), Some(missing));
      }
      other => panic!("expected no instance, got {other:?}"),
    }
  }
}

/// Runs this module's test `name` alone in a child process, with the
/// given environment added. `CHILD` tells the test which side it is on.
fn run_in_child(name: &str, env: &[(&str, &Path)]) {
  let output = Command::new(std::env::current_exe().unwrap())
    .args(["--exact", &format!("shell::{name}")])
    .env_remove("HYPRLAND_INSTANCE_SIGNATURE")
    .env(CHILD, "1")
    .envs(env.iter().copied())
    .output()
    .unwrap();

  let stdout = String::from_utf8_lossy(&output.stdout);

  assert!(output.status.success(), "{stdout}");
  assert!(stdout.contains("1 passed"), "{stdout}");
}

/// Marks the child process started by [`run_in_child`].
const CHILD: &str = "HYPRLAND_SOCKET_TEST_CHILD";

#[test]
fn the_environment_names_the_instance_and_the_runtime_directory() {
  if std::env::var_os(CHILD).is_some() {
    assert_eq!(
      Socket::from_env()
        .unwrap()
        .active_workspace()
        .wait()
        .unwrap()
        .address,
      "1"
    );
    assert_eq!(
      Socket::from_signature(SIGNATURE).unwrap(),
      Socket::from_env().unwrap()
    );
    assert_eq!(Instance::list().unwrap()[0].signature, SIGNATURE);

    return;
  }

  let hyprland = FakeHyprland::start();
  let runtime_dir = tempfile::tempdir().unwrap();

  std::os::unix::fs::symlink(hyprland.root(), runtime_dir.path().join("hypr")).unwrap();

  run_in_child(
    "the_environment_names_the_instance_and_the_runtime_directory",
    &[
      ("HYPRLAND_INSTANCE_SIGNATURE", Path::new(SIGNATURE)),
      ("XDG_RUNTIME_DIR", runtime_dir.path()),
    ],
  );
}

#[test]
fn an_unset_signature_is_no_instance_and_tmp_is_the_last_resort() {
  if std::env::var_os(CHILD).is_some() {
    assert!(matches!(
      Socket::from_env(),
      Err(Error::NoInstance { signature: None })
    ));
    assert_eq!(
      InstanceRoots::from_env().paths(),
      [Path::new("/run/user/9/hypr"), Path::new("/tmp/hypr")]
    );

    return;
  }

  run_in_child(
    "an_unset_signature_is_no_instance_and_tmp_is_the_last_resort",
    &[("XDG_RUNTIME_DIR", Path::new("/run/user/9"))],
  );
}

#[test]
fn dispatching_takes_a_typed_dispatcher_or_text_as_written() {
  let hyprland = FakeHyprland::with_replies([
    (
      r#"dispatch hl.dsp.window.close({ window = "address:0x5581c0a10040" })"#,
      b"ok",
    ),
    (r#"dispatch hl.dsp.submap("say \"hi\"")"#, b"ok"),
    (r#"dispatch say "hi""#, b"ok"),
  ]);
  let socket = Socket::new(hyprland.dir());

  let close = dispatch::window::Close::new().window(WindowSelector::address("0x5581c0a10040"));

  socket.dispatch(close.clone()).wait().unwrap();
  socket
    .send(&dispatch::Dispatch::from(close))
    .wait()
    .unwrap();
  socket
    .dispatch(dispatch::Submap::new(r#"say "hi""#))
    .wait()
    .unwrap();

  let text = r#"say "hi""#.to_owned();

  socket.dispatch(&text).wait().unwrap();
  socket.dispatch(text.as_str()).wait().unwrap();
  socket.dispatch(text).wait().unwrap();
}

#[test]
fn dispatching_without_a_lua_config_returns_hyprlands_refusal() {
  let message = "current config provider doesn't support dispatch";
  let hyprland = FakeHyprland::with_replies([("dispatch hl.dsp.no_op()", message.as_bytes())]);

  match Socket::new(hyprland.dir())
    .dispatch(dispatch::NoOp::new())
    .wait()
  {
    Err(Error::Rejected { command, reply }) => {
      assert_eq!(command, "dispatch hl.dsp.no_op()");
      assert_eq!(reply, message);
    }
    other => panic!("expected a rejection, got {other:?}"),
  }
}

#[test]
fn a_batch_returns_each_reply_in_order() {
  let hyprland = FakeHyprland::with_replies([
    ("switchxkblayout missing next", b"device not found"),
    ("dispatch workspace 2", b"ok"),
  ]);

  let (switched, workspaces, dispatched) = Socket::new(hyprland.dir())
    .batch((
      command::SwitchXkbLayout::new("missing", XkbLayout::Next).unwrap(),
      query::Workspaces,
      Dispatch::raw("workspace 2"),
    ))
    .wait()
    .unwrap();

  assert!(matches!(switched, Err(Error::Rejected { .. })));

  assert_eq!(workspaces.unwrap().len(), 3);
  dispatched.unwrap();
}

#[test]
fn a_batch_that_cannot_be_split_is_not_sent() {
  let empty = tempfile::tempdir().unwrap();

  assert!(matches!(
    Socket::new(empty.path())
      .batch((query::Status, Raw::new("f/rollinglog")))
      .wait(),
    Err(Error::InvalidRequest { .. })
  ));
}

#[test]
fn a_layout_switch_hyprland_would_misread_is_not_sent() {
  let empty = tempfile::tempdir().unwrap();
  let socket = Socket::new(empty.path());

  for (device, layout) in [("example keyboard", "next"), ("main", "")] {
    assert!(matches!(
      socket.switch_xkb_layout(device, layout).wait(),
      Err(Error::InvalidRequest { .. })
    ));
  }
}

#[test]
fn every_command_method_sends_its_command() {
  let hyprland = FakeHyprland::with_replies([
    ("reload", b"ok"),
    ("reload full-reset", b"ok"),
    ("reloadshaders", b"ok"),
    ("/reloadshaders /tmp/shaders", b"ok"),
    ("notify 1 1000 0 fontsize:13 hi", b"ok"),
    ("dismissnotify", b"ok"),
    ("dismissnotify 1", b"ok"),
    ("/seterror rgba(ff0000ff) broken", b"ok"),
    ("seterror disable", b"ok"),
    ("switchxkblayout main 1", b"ok"),
    ("/setcursor Example 24", b"ok"),
    ("output create headless", b"ok"),
    ("output create headless virtual-1", b"ok"),
    ("output remove virtual-1", b"output not found"),
    ("plugin load /opt/example.so", b"ok"),
    ("plugin unload /opt/example.so", b"plugin not loaded"),
    (
      "j/plugin list",
      include_bytes!("../fixtures/composed/plugin list.json"),
    ),
    ("kill", b"ok"),
    ("eval local a = 1", b"ok"),
    ("/repl 1 + 1", b"2"),
  ]);
  let socket = Socket::new(hyprland.dir());

  socket.reload().wait().unwrap();
  socket.reload_full_reset().wait().unwrap();
  socket.reload_shaders().wait().unwrap();
  socket.reload_shaders_from("/tmp/shaders").wait().unwrap();
  socket
    .notify(NotifyIcon::Info, Duration::from_secs(1), "hi")
    .wait()
    .unwrap();
  socket.dismiss_notifications().wait().unwrap();
  socket.dismiss_oldest_notifications(1).wait().unwrap();
  socket
    .set_error(Color::rgb(255, 0, 0), "broken")
    .wait()
    .unwrap();
  socket.clear_error().wait().unwrap();
  socket
    .switch_xkb_layout("main", XkbLayout::Index(1))
    .wait()
    .unwrap();
  socket.set_cursor("Example", 24).wait().unwrap();
  socket
    .create_output(OutputBackend::Headless, None)
    .wait()
    .unwrap();
  socket
    .create_output(OutputBackend::Headless, Some("virtual-1"))
    .wait()
    .unwrap();
  socket.load_plugin("/opt/example.so").wait().unwrap();
  socket.start_kill_mode().wait().unwrap();
  socket.eval("local a = 1").wait().unwrap();
  assert_eq!(socket.repl("1 + 1").wait().unwrap(), "2");
  assert_eq!(socket.plugins().wait().unwrap().len(), 2);

  assert!(matches!(
    socket.remove_output("virtual-1").wait(),
    Err(Error::Rejected { reply, .. }) if reply == "output not found"
  ));
  assert!(matches!(
    socket.unload_plugin("/opt/example.so").wait(),
    Err(Error::Rejected { reply, .. }) if reply == "plugin not loaded"
  ));
}
