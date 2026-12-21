# hyprland-socket

A Rust client for the IPC sockets of the
[Hyprland](https://hypr.land) Wayland compositor. It asks Hyprland questions,
sends it commands, and follows its events.

```rust
use hyprland_socket::Socket;

fn main() -> hyprland_socket::Result<()> {
  let socket = Socket::from_env()?;
  println!("on workspace {}", socket.active_workspace()?.address);

  for event in socket.events()? {
    println!("{:?}", event?);
  }

  Ok(())
}
```

`Socket::from_env` reaches the instance the program was started from. A
service or SSH session can use `Socket::from_signature`, or pick one from
`Instance::list`.

Workspaces are identified by their address, a string such as `2` or
`special:discord`. Hyprland before 0.57 sends only a number, which is read as
the address.

An event line the crate cannot read becomes `Event::Unknown` instead of an
error, so one unexpected event never ends a listener.

## Features

The blocking client is the `blocking` feature, on by default. Without it the
crate does no I/O and holds only the protocol: `Request` values that encode
themselves and decode their replies, `Event::parse`, and `LineSplitter`.

## Tests

`cargo test --all-features` needs no compositor. To also run the shared tests
against a running Hyprland, which only read from it:

```sh
HYPRLAND_SOCKET_LIVE=1 cargo test --all-features --test shell
```

[`tests/fixtures/README.md`](tests/fixtures/README.md) explains how to capture
fixtures.

## License

MIT
