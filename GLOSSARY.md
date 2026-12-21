# hyprland-socket

A Rust client for the IPC sockets of the Hyprland Wayland compositor: asking it questions, telling it to act, and following what it does.

## Language

### Connection

**Instance**:
One running Hyprland compositor, found by its instance signature, which owns one **Command socket** and one **Event socket**.
_Avoid_: session, server

**Command socket**:
The **Instance**'s socket that answers one **Request** per connection.
_Avoid_: socket1, hyprctl socket

**Event socket**:
The **Instance**'s socket that streams **Events** for as long as the connection stays open.
_Avoid_: socket2, listener socket

### Talking to Hyprland

**Request**:
A single message sent over the **Command socket**, which is either a **Query** or a **Command**.

**Query**:
A **Request** whose reply is data about the **Instance**, such as its workspaces or windows.
_Avoid_: getter, data request

**Command**:
A **Request** that changes the **Instance** and replies only with success or a reason for failure.
_Avoid_: action, keyword

**Dispatcher**:
A named compositor action, such as focusing a workspace, run through the dispatch **Command**.
_Avoid_: dispatch (as a noun), action

**Config provider**:
The language the **Instance**'s configuration is written in: Lua, or the legacy hyprlang format. On Hyprland 0.57 and later only a Lua provider accepts **Dispatchers**.

**Event**:
One notification on the **Event socket** that something changed, such as a workspace being created.
_Avoid_: message, signal

**Unknown event**:
An **Event** this crate does not recognise or cannot read, passed on with its raw name and data instead of being dropped.

### Workspaces

**Workspace address**:
The string that identifies a workspace in both **Queries** and **Events**, such as `2` or `special:discord`. It is the workspace's identity.
_Avoid_: workspace id, workspace name

**Workspace ID**:
A workspace's number, which only numbered workspaces have on Hyprland 0.57 and later.
_Avoid_: id (as identity)

**Special workspace**:
A workspace shown over a monitor's current workspace and toggled on and off, named with a `special:` prefix.
_Avoid_: scratchpad
