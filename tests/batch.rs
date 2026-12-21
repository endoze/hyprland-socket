//! Batches through the pure core: joining several requests into one text, and
//! telling their replies apart.

use hyprland_socket::{Batch, Error, Raw, Request, WindowSelector, command, dispatch, query};
use std::time::Duration;

#[test]
fn a_batch_joins_its_requests_in_order() {
  let batch = Batch::new((
    query::Status,
    command::SwitchXkbLayout::new("example-keyboard", "next").unwrap(),
    dispatch::Dispatch::raw("hl.dsp.submap('resize')"),
  ))
  .unwrap();

  assert_eq!(
    batch.encode(),
    "[[BATCH]]j/status;switchxkblayout example-keyboard next;dispatch hl.dsp.submap('resize')"
  );
}

#[test]
fn each_reply_is_decoded_by_its_own_request() {
  // As Hyprland 0.57 answered, down to the newlines around each reply.
  let reply = include_str!("fixtures/batch.txt");
  let batch = Batch::new((
    query::ActiveWorkspace,
    Raw::new("no-such-request"),
    query::Submap,
    query::Status,
  ))
  .unwrap();

  let (workspace, unknown, submap, status) = batch.decode(reply).unwrap();

  assert_eq!(workspace.unwrap().address, "1");
  assert_eq!(unknown.unwrap(), "unknown request");
  assert_eq!(submap.unwrap(), None);
  assert_eq!(status.unwrap().config_provider, "lua");
}

#[test]
fn a_query_a_command_and_a_typed_dispatcher_share_a_batch() {
  let batch = Batch::new((
    query::Decorations::new(WindowSelector::Active).unwrap(),
    command::Notify::new(
      command::NotifyIcon::Info,
      Duration::from_secs(1),
      "one; two",
    ),
    dispatch::Dispatch::from(dispatch::FocusWindow::new(WindowSelector::Title(
      r#"say "hi"; \d+"#.to_owned(),
    ))),
  ))
  .unwrap();

  assert_eq!(
    batch.encode(),
    concat!(
      r"[[BATCH]]j/decorations activewindow;",
      r"notify 1 1000 0 fontsize:13 one\; two;",
      r#"dispatch hl.dsp.focus({ window = "title:say \\"hi\\"\; \\\\d+" })"#,
    )
  );

  let (decorations, notified, focused) = batch
    .decode("[{\"decorationName\": \"Border\",\"priority\": 10000}]\n\n\nok\n\n\nwindow not found")
    .unwrap();

  assert_eq!(decorations.unwrap().unwrap()[0].name, "Border");

  notified.unwrap();

  assert!(matches!(
    focused,
    Err(Error::Rejected { reply, .. }) if reply == "window not found"
  ));
}

#[test]
fn a_failed_request_does_not_hide_the_others() {
  let batch = Batch::new((
    query::Workspaces,
    command::SwitchXkbLayout::new("missing", "next").unwrap(),
    dispatch::Dispatch::raw("hl.dsp.submap('resize')"),
  ))
  .unwrap();

  let (workspaces, switched, dispatched) = batch
    .decode("unknown request\n\n\ndevice not found\n\n\nok")
    .unwrap();

  match workspaces {
    Err(Error::Decode { request, reply, .. }) => {
      assert_eq!(request, "j/workspaces");
      assert_eq!(reply, "unknown request");
    }
    other => panic!("expected a decode error, got {other:?}"),
  }

  match switched {
    Err(Error::Rejected { command, reply }) => {
      assert_eq!(command, "switchxkblayout missing next");
      assert_eq!(reply, "device not found");
    }
    other => panic!("expected a rejection, got {other:?}"),
  }

  dispatched.unwrap();
}

#[test]
fn separators_and_backslashes_inside_a_request_are_escaped() {
  let batch = Batch::new([
    dispatch::Dispatch::raw(r#"hl.dsp.exec_cmd("a; b\\c")"#),
    dispatch::Dispatch::raw("workspace 2"),
  ])
  .unwrap();

  assert_eq!(
    batch.encode(),
    r#"[[BATCH]]dispatch hl.dsp.exec_cmd("a\; b\\\\c");dispatch workspace 2"#
  );
}

#[test]
fn lists_of_one_type_keep_their_shape() {
  let [first, second] = Batch::new([Raw::new("splash"), Raw::new("submap")])
    .unwrap()
    .decode("Hello\n\n\ndefault\n")
    .unwrap();

  assert_eq!(first.unwrap(), "Hello");

  assert_eq!(second.unwrap(), "default");

  let layout = command::SwitchXkbLayout::new("example-keyboard", "next").unwrap();
  let commands: Vec<Box<dyn Request<Reply = ()>>> = vec![
    Box::new(&layout),
    Box::new(dispatch::Dispatch::raw("workspace 2")),
  ];
  let batch = Batch::new(commands).unwrap();

  assert_eq!(
    batch.encode(),
    "[[BATCH]]switchxkblayout example-keyboard next;dispatch workspace 2"
  );

  let replies = batch.decode("ok\n\n\nno such dispatcher").unwrap();

  assert_eq!(replies.len(), 2);
  assert!(replies[0].is_ok());
  assert!(replies[1].is_err());
}

#[test]
fn an_empty_reply_keeps_its_place() {
  let replies = Batch::new(["splash", "submap", "splash"].map(Raw::new))
    .unwrap()
    .decode("\n\n\ndefault\n\n\n\n")
    .unwrap()
    .map(Result::unwrap);

  assert_eq!(replies, ["", "default", ""]);
}

#[test]
fn no_requests_get_no_replies() {
  let batch = Batch::new(Vec::<Raw>::new()).unwrap();

  assert!(batch.decode("unknown request").unwrap().is_empty());
}

/// Decodes `reply` to a batch of `N` requests and expects it to be refused
/// whole, with the reply kept.
fn assert_ambiguous<const N: usize>(requests: [&str; N], reply: &str) {
  match Batch::new(requests.map(Raw::new)).unwrap().decode(reply) {
    Err(Error::Decode {
      request,
      reply: kept,
      ..
    }) => {
      assert_eq!(request, format!("[[BATCH]]{}", requests.join(";")));
      assert_eq!(kept, reply);
    }
    other => panic!("expected a decode error, got {other:?}"),
  }
}

#[test]
fn replies_that_cannot_be_told_apart_are_an_error() {
  assert_ambiguous(
    ["devices", "submap"],
    "mice:\n\n\nKeyboards:\n\n\ndefault\n",
  );
}

#[test]
fn a_failure_in_place_of_every_reply_is_an_error() {
  assert_ambiguous(["reload", "submap"], "Err: something threw");
}

#[test]
fn a_single_request_gets_the_whole_reply() {
  let [log] = Batch::new([Raw::new("rollinglog")])
    .unwrap()
    .decode("one\n\n\ntwo\n")
    .unwrap();

  assert_eq!(log.unwrap(), "one\n\n\ntwo");
}

#[test]
fn requests_that_would_spoil_the_other_replies_are_refused() {
  let nested = Batch::new([Raw::new("splash")]).unwrap().encode();

  for refused in [
    "f/rollinglog",
    "jf/rollinglog",
    "systeminfo",
    "c/systeminfo",
    &nested,
  ] {
    match Batch::new((query::Status, Raw::new(refused))) {
      Err(Error::InvalidRequest { request, .. }) => assert_eq!(request, refused),
      other => panic!("expected {refused} to be refused, got {other:?}"),
    }
  }

  for accepted in ["rollinglog", "j/rollinglog", "dispatch f/rollinglog"] {
    Batch::new((query::Status, Raw::new(accepted))).unwrap();
  }

  Batch::new([Raw::new("systeminfo")]).unwrap();
}
