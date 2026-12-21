# Functional core, imperative shell

All protocol logic (turning a request into the text Hyprland expects, reading its replies, parsing event lines, rendering dispatchers, framing batches) is pure functions over strings, with no sockets, environment lookups, or runtime. Finding the instance and moving bytes over the sockets is a thin shell around that core. Every behaviour can then be tested from fixtures without a running Hyprland, and the blocking and async APIs share one core instead of duplicating the protocol.
