# Fixtures

- `queries/` holds replies captured from Hyprland 0.57, some cut down to a few
  entries. The file name is the request, and the fake Hyprland in
  `tests/support` answers it with the file: `j/<name>` for a `.json` file, and
  `<name>` for a `.txt` one, which Hyprland sends only as plain text. Requests
  with an argument use a form without a colon (`general.border_size`,
  `activewindow`), because cargo refuses to package a file name with one.
- `composed/` holds hand-written replies for what the captured session did not
  have, such as named workspaces, names with commas, tablets, plugins and
  disabled monitors. They follow the format strings in Hyprland's source at
  v0.57.0.
- `legacy/` holds hand-written replies in the format before 0.57, where
  workspaces have only a numeric ID.
- `log/` holds made-up log text, never a capture: `recent.txt` answers
  `rollinglog`, and `followed.txt` answers `f/rollinglog`. Both hold invalid
  UTF-8 on purpose, and `recent.txt` has no final line ending.
- `events/` holds event lines:
  - `captured.txt` was captured from Hyprland 0.57.
  - `hand-written.txt` follows the format in Hyprland 0.57's source, for events
    and fields that were not captured.
  - `session.txt` is what the fake Hyprland's event socket streams. One line
    holds invalid UTF-8 on purpose, so edit it with a tool that keeps the
    bytes.

Outside the folders, `batch.txt` is the reply to a batch of
`j/activeworkspace`, an unknown request, `j/submap` and `j/status`. The
newlines around each reply matter.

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

   Only capture queries and events. Many events need a change to the session,
   so ask its user first. Act only on windows, workspaces and headless outputs
   you created, then put everything back. Never send a command for a query
   fixture.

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
