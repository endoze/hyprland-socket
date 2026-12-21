//! The tokio client against a fake Hyprland, and against a real one when
//! `HYPRLAND_SOCKET_LIVE` is set.

mod shell;
mod support;

use futures_util::future::join_all;
use futures_util::{Stream, StreamExt};
use hyprland_socket::{Error, Event, EventStream, LogStream, WindowSelector, query};
use shell::{Follow, Wait};
use std::cell::LazyCell;
use std::io::Write;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};
use tokio::net::{UnixSocket, UnixStream};
use tokio::runtime::{Builder, Runtime};
use tokio::time::timeout;

/// The client that the shared tests in [`shell`] run against.
type Socket = hyprland_socket::AsyncSocket;

thread_local! {
  /// Runs the async calls of the test on this thread.
  static RUNTIME: LazyCell<Runtime> =
    LazyCell::new(|| Builder::new_current_thread().enable_all().build().unwrap());
}

impl<F: Future> Wait for F {
  type Output = F::Output;

  fn wait(self) -> F::Output {
    RUNTIME.with(|runtime| runtime.block_on(self))
  }
}

impl<S: Stream + Unpin> Follow for S {
  type Item = S::Item;

  fn wait_next(&mut self) -> Option<S::Item> {
    self.next().wait()
  }
}

#[tokio::test]
async fn calls_and_streams_can_move_to_a_spawned_task() {
  let hyprland = support::FakeHyprland::with_replies([("dispatch workspace 2", b"ok")]);
  let socket = Socket::new(hyprland.dir());

  let task = tokio::spawn(async move {
    socket.workspaces().await?;
    socket.config_option("general.border_size").await?;
    socket.decorations(WindowSelector::Active).await?;
    socket.send(&query::Status).await?;
    socket.batch((query::Status, query::Workspaces)).await?.1?;
    socket.dispatch("workspace 2").await?;

    let events = socket.events().await?.count().await;
    let lines = socket.follow_log().await?.count().await;

    Ok::<_, Error>((events, lines))
  });

  assert_eq!(task.await.unwrap().unwrap(), (11, 3));
}

/// Polls `$stream` for an item that is not there yet and drops the wait, as a
/// `select!` whose other branch wins does.
macro_rules! lose_a_race {
  ($stream:expr) => {
    tokio::select! {
      biased;
      item = $stream.next() => panic!("unexpected {item:?}"),
      () = std::future::ready(()) => {}
    }
  };
}

#[tokio::test]
async fn half_an_event_survives_a_dropped_wait() {
  let (mut hyprland, client) = duplex(64);
  let mut events = EventStream::new(client);

  hyprland.write_all(b"submap>>res").await.unwrap();
  lose_a_race!(events);
  hyprland.write_all(b"ize\n").await.unwrap();

  assert_eq!(
    events.next().await.unwrap().unwrap(),
    Event::Submap("resize".to_owned())
  );
}

#[tokio::test]
async fn half_a_log_line_survives_a_dropped_wait() {
  let (mut hyprland, client) = duplex(64);
  let mut lines = LogStream::new(client);

  hyprland
    .write_all(b"old[LOG] Following log to socket: 57 started\n[example] o")
    .await
    .unwrap();
  lose_a_race!(lines);
  hyprland.write_all(b"ne\n").await.unwrap();

  assert_eq!(lines.next().await.unwrap().unwrap(), "[example] one");
}

#[tokio::test]
async fn a_wait_that_times_out_on_a_socket_loses_nothing() {
  let hyprland = support::HeldConnection::listen();
  let mut events = Socket::new(hyprland.dir()).events().await.unwrap();
  let mut connection = hyprland.accept_subscriber();

  connection.write_all(b"submap>>res").unwrap();
  assert!(
    timeout(Duration::from_millis(50), events.next())
      .await
      .is_err()
  );

  connection.write_all(b"ize\n").unwrap();
  assert_eq!(
    events.next().await.unwrap().unwrap(),
    Event::Submap("resize".to_owned())
  );
}

/// Hyprland's queue of connections it has yet to accept is short. A blocking
/// connect waits for room in it, but a non-blocking one fails.
#[tokio::test]
async fn more_calls_than_hyprland_has_room_for_wait_their_turn() {
  let dir = tempfile::tempdir().unwrap();
  let listener = UnixSocket::new_stream().unwrap();

  listener.bind(dir.path().join(".socket.sock")).unwrap();

  let listener = listener.listen(1).unwrap();
  let socket = Socket::new(dir.path());

  tokio::spawn(async move {
    loop {
      let (mut connection, _) = listener.accept().await.unwrap();

      connection.read_exact(&mut [0; 6]).await.unwrap();
      connection.write_all(b"hello").await.unwrap();
    }
  });

  for reply in join_all((0..10).map(|_| socket.splash())).await {
    assert_eq!(reply.unwrap(), "hello");
  }
}

/// Hyprland can crash while a call waits for room in its queue.
#[tokio::test]
async fn waiting_for_room_ends_when_nothing_listens_any_more() {
  let dir = tempfile::tempdir().unwrap();
  let path = dir.path().join(".socket.sock");
  let listener = UnixSocket::new_stream().unwrap();

  listener.bind(&path).unwrap();

  let listener = listener.listen(1).unwrap();
  let mut queued = Vec::new();

  while let Ok(connection) = UnixStream::connect(&path).await {
    queued.push(connection);
  }

  let socket = Socket::new(dir.path());
  let mut call = std::pin::pin!(socket.splash());

  assert!(timeout(Duration::from_millis(50), &mut call).await.is_err());

  drop(listener);

  let outcome = timeout(Duration::from_secs(5), call).await.unwrap();

  assert!(matches!(outcome, Err(Error::NoInstance { .. })));
}
