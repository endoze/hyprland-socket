//! The blocking client against a fake Hyprland, and against a real one when
//! `HYPRLAND_SOCKET_LIVE` is set.

mod support;

use hyprland_socket::{
  Error, Event, EventWorkspace, Instance, InstanceRoots, Raw, Socket, command, query,
};
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use support::{FakeHyprland, SIGNATURE};

/// Runs each named body against both the fake and the real Hyprland. Bodies
/// must only read, and only assert what holds on any instance.
macro_rules! on_fake_and_live {
    ($($body:ident),* $(,)?) => {
        /// The shared bodies against the fake Hyprland.
        mod fake {
            $(#[test]
            fn $body() {
                let hyprland = crate::support::FakeHyprland::start();
                super::$body(&hyprland_socket::Socket::new(hyprland.dir()));
            })*
        }

        /// The shared bodies against a real Hyprland, if asked for.
        mod live {
            $(#[test]
            fn $body() {
                if let Some(dir) = crate::support::live_dir() {
                    super::$body(&hyprland_socket::Socket::new(dir));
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
  send_takes_any_request,
  raw_requests_get_the_reply_text,
  the_event_stream_opens,
);

fn the_active_workspace_is_listed(socket: &Socket) {
  let active = socket.active_workspace().unwrap();
  let workspaces = socket.workspaces().unwrap();

  assert!(workspaces.iter().any(|w| w.address == active.address));
}

fn one_monitor_has_focus(socket: &Socket) {
  let monitors = socket.monitors().unwrap();

  assert_eq!(monitors.iter().filter(|m| m.focused).count(), 1);
}

fn windows_are_on_listed_workspaces(socket: &Socket) {
  let workspaces = socket.workspaces().unwrap();

  for client in socket.clients().unwrap() {
    assert!(client.address.starts_with("0x"));
    assert!(
      workspaces
        .iter()
        .any(|w| w.address == client.workspace.address)
    );
  }
}

fn at_most_one_keyboard_is_the_main_one(socket: &Socket) {
  let devices = socket.devices().unwrap();

  assert!(devices.keyboards.iter().filter(|k| k.main).count() <= 1);
}

fn status_names_a_config_provider(socket: &Socket) {
  assert!(!socket.status().unwrap().config_provider.is_empty());
}

fn send_takes_any_request(socket: &Socket) {
  assert_eq!(
    socket.send(&query::Status).unwrap(),
    socket.status().unwrap()
  );
  assert!(
    socket
      .send(&Raw::new("j/status"))
      .unwrap()
      .contains("configProvider")
  );
}

fn raw_requests_get_the_reply_text(socket: &Socket) {
  assert_eq!(
    socket.request("no-such-request").unwrap(),
    "unknown request"
  );
}

fn the_event_stream_opens(socket: &Socket) {
  socket.events().unwrap();
}

#[test]
fn replies_that_are_not_utf8_are_still_read() {
  let hyprland = FakeHyprland::with_replies([("title", b"bad \xff title\n")]);
  let socket = Socket::new(hyprland.dir());

  assert_eq!(socket.request("title").unwrap(), "bad \u{fffd} title\n");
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
    .unwrap();
  socket
    .send(&command::SwitchXkbLayout::new("example-keyboard", "next"))
    .unwrap();
  socket
    .dispatch(r#"hl.dsp.focus({ workspace = "2" })"#)
    .unwrap();

  match socket.dispatch("workspace 2") {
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
    .unwrap()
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
fn a_missing_socket_is_an_io_error() {
  let empty = tempfile::tempdir().unwrap();
  let socket = Socket::new(empty.path());

  assert!(matches!(socket.workspaces(), Err(Error::Io(_))));
  assert!(matches!(socket.events(), Err(Error::Io(_))));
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
    socket.workspaces().unwrap_err(),
    socket.events().unwrap_err(),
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
  assert_eq!(socket.active_workspace().unwrap().address, "1");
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

/// Runs this test binary's test `name` alone in a child process, with the
/// given environment added. `CHILD` tells the test which side it is on.
fn run_in_child(name: &str, env: &[(&str, &Path)]) {
  let output = Command::new(std::env::current_exe().unwrap())
    .args(["--exact", name])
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
