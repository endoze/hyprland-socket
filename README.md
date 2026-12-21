# hyprland-socket

![Build Status](https://github.com/endoze/hyprland-socket/actions/workflows/ci.yml/badge.svg?branch=master)
[![Coverage Status](https://coveralls.io/repos/github/endoze/hyprland-socket/badge.svg?branch=master)](https://coveralls.io/github/endoze/hyprland-socket?branch=master)
[![Crate](https://img.shields.io/crates/v/hyprland-socket.svg)](https://crates.io/crates/hyprland-socket)
[![Docs](https://docs.rs/hyprland-socket/badge.svg)](https://docs.rs/hyprland-socket)

A Rust client for the IPC sockets of the [Hyprland](https://hypr.land) Wayland
compositor. It asks Hyprland questions, runs commands and dispatchers, and
follows events and the log. Everything in Hyprland 0.57's IPC has a type.

There are two clients with the same methods: a blocking one, and an async one
for [tokio](https://tokio.rs).

## Installation

```sh
cargo add hyprland-socket
```

The blocking client is on by default. The tokio client is the `tokio` feature,
and can replace the blocking one or sit beside it. `StreamExt`, used below to
read events, comes from `futures-util`:

```toml
[dependencies]
futures-util = "0.3"
hyprland-socket = { version = "0.1", default-features = false, features = ["tokio"] }
tokio = { version = "1", features = ["macros", "rt", "time"] }
```

With neither feature the crate does no I/O and holds only the protocol, for use
with I/O of your own.

## Blocking client

```rust,no_run
use hyprland_socket::dispatch::{FocusWorkspace, WorkspaceSelector};
use hyprland_socket::{Event, Socket};

fn main() -> hyprland_socket::Result<()> {
  let socket = Socket::from_env()?;

  for client in socket.clients()? {
    println!("{} on workspace {}", client.title, client.workspace.address);
  }

  socket.dispatch(FocusWorkspace::new(WorkspaceSelector::address("2")))?;

  for event in socket.events()? {
    if let Event::Workspace(workspace) = event? {
      println!("now on {}", workspace.address);
    }
  }

  Ok(())
}
```

## Tokio client

```rust,no_run
use futures_util::StreamExt;
use hyprland_socket::dispatch::{FocusWorkspace, WorkspaceSelector};
use hyprland_socket::{AsyncSocket, Event};

#[tokio::main(flavor = "current_thread")]
async fn main() -> hyprland_socket::Result<()> {
  let socket = AsyncSocket::from_env()?;

  for client in socket.clients().await? {
    println!("{} on workspace {}", client.title, client.workspace.address);
  }

  socket
    .dispatch(FocusWorkspace::new(WorkspaceSelector::address("2")))
    .await?;

  let mut events = socket.events().await?;

  while let Some(event) = events.next().await {
    if let Event::Workspace(workspace) = event? {
      println!("now on {}", workspace.address);
    }
  }

  Ok(())
}
```

[`examples/`](examples) has programs to run for each client, such as
`cargo run --example watch` and
`cargo run --features tokio --example watch_tokio`.

## Time limits

Hyprland answers at once unless it is frozen, or is asking the user to allow a
plugin. A request waits for as long as that takes unless you set a limit. Past
the limit Hyprland may still carry out a request it received.

`Socket::timeout` limits every request of the blocking client. A request that
takes too long fails with an `Error::Io` of kind `TimedOut`. Following events or
the log is not limited.

```rust,no_run
use hyprland_socket::Socket;
use std::time::Duration;

fn main() -> hyprland_socket::Result<()> {
  let socket = Socket::from_env()?.timeout(Duration::from_secs(5));

  println!("{} windows", socket.clients()?.len());

  Ok(())
}
```

With the tokio client, wrap a call in `tokio::time::timeout`:

```rust,no_run
use hyprland_socket::AsyncSocket;
use std::time::Duration;
use tokio::time::timeout;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
  let socket = AsyncSocket::from_env()?;
  let clients = timeout(Duration::from_secs(5), socket.clients()).await??;

  println!("{} windows", clients.len());

  Ok(())
}
```

## Connecting to another instance

`from_env` reaches the instance the program was started from. A service or SSH
session, which has no such instance, can name one with `from_signature` or pick
one from the list of those running:

```rust,no_run
use hyprland_socket::{Instance, Socket};

fn main() -> hyprland_socket::Result<()> {
  for instance in Instance::list()? {
    let socket = Socket::from_instance(&instance);
    println!("{}: {} windows", instance.signature, socket.clients()?.len());
  }

  Ok(())
}
```

All of these skip an instance that belongs to another user. `Socket::new` takes
the directory of any instance's sockets.

## Older Hyprland

The crate is written for Hyprland 0.57 and reads older versions as well as it
can. It does not check the version.

- Workspaces are identified by their address, a string such as `2` or
  `special:discord`. Hyprland before 0.57 sends only a number, which is read as
  the address.
- Typed dispatchers are sent as Lua, which needs Hyprland 0.57 with a Lua
  config. On older versions pass the old syntax as text, such as
  `socket.dispatch("workspace 2")`.
- A query that an older version does not know returns an error, unless its reply
  is plain text. Then the reply is Hyprland's `unknown request`.
- An event the crate cannot read becomes `Event::Unknown` and does not end the
  stream.

## What it can't do

- Run dispatchers on Hyprland 0.57 without a Lua config. Hyprland refuses them.
- Reconnect. Events end when Hyprland exits, and a restarted Hyprland is a new
  instance.
- Keep track of state. It reports events but does not combine them into a
  current list of windows or workspaces.
- Run on async runtimes other than tokio.

## Tests

`cargo test --all-features` needs no compositor. To also run the shared tests
against a running Hyprland, which only read from it:

```sh
HYPRLAND_SOCKET_LIVE=1 cargo test --all-features --test shell_blocking --test shell_tokio
```

[`tests/fixtures/README.md`](tests/fixtures/README.md) explains how to capture
fixtures.

## License

MIT
