# Workspaces are identified by address

Every query reply and event identifies a workspace by its address string (`2`, `special:discord`), and the numeric ID is an optional extra. Hyprland 0.57 gives special and named workspaces no numeric ID, and its events carry only the address, so a crate keyed on numbers cannot follow those workspaces. Older Hyprland versions send only the number, which this crate reads as the address, so one identity works on both.

## Considered Options

- Numeric IDs with synthetic numbers for workspaces that lack one: the approach Ironbar's upstream fix for Hyprland 0.57 took. The synthetic numbers mean nothing to Hyprland and cannot be sent back to it, so every caller needs a mapping back to the address anyway.
