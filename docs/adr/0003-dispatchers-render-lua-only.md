# Dispatchers render Lua only

Typed dispatchers produce only Hyprland 0.57's Lua syntax (`hl.dsp.focus({ workspace = "2" })`). On 0.57 the dispatch command works only under a Lua config and answers "current config provider doesn't support dispatch" otherwise, so the older `name args` text syntax could never run on a supported version. Callers on older Hyprland can still send that syntax through the raw request escape hatch.
