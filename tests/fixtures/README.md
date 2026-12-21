# Fixtures

- `queries/` holds replies captured from Hyprland 0.57. The file name is the
  request, and the fake Hyprland in `tests/support` answers `j/<name>` with it.
- `legacy/` holds hand-written replies in the format before 0.57, where
  workspaces have only a numeric ID.
- `events/session.txt` is what the fake Hyprland's event socket streams, one
  event per line. One line holds invalid UTF-8 on purpose, so edit it with a
  tool that keeps the bytes.

## Capturing one

1. Save the raw output outside the repo. `jj` snapshots the working copy, so a
   raw capture saved here ends up in its history.

   ```sh
   mkdir -p /tmp/capture
   hyprctl --instance 0 -j workspaces > /tmp/capture/workspaces.json
   ```

   For events, stop this with Ctrl-C when you have what you need:

   ```sh
   socat -u "UNIX-CONNECT:$(ls -d "$XDG_RUNTIME_DIR"/hypr/*/ | head -1).socket2.sock" - \
     > /tmp/capture/events.txt
   ```

   Only capture queries and events. Never send a command to get a fixture.

2. Replace all personal data with made-up values. This is required for:

   - window titles, classes and tags
   - named and special workspace names
   - device names
   - monitor descriptions, makes, models and serial numbers
   - host details: host name, user name, paths, hardware, process IDs
   - log lines, bindings and commands that show what you run

   Use the values other fixtures use (`org.example.chat`, `example-keyboard`,
   `Example Corp`), and give a window the same made-up address everywhere. Keep
   everything else as Hyprland sent it, including the whitespace.

3. Read the result once more for anything personal, then copy it here.
