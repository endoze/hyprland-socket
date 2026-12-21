//! Dispatchers through the pure core: the Lua each one renders. Expected
//! calls follow the argument tables Hyprland 0.57 registers under `hl.dsp`.

use hyprland_socket::dispatch::cursor::{self, Corner};
use hyprland_socket::dispatch::window::{
  self, CycleFilter, FlagChange, FloatChange, FullscreenAction, FullscreenKind, FullscreenLevel,
  IdleInhibit, IntChange, Prop, PropFlag, TagChange, ZOrder,
};
use hyprland_socket::dispatch::{
  self, Direction, Dispatch, Gradient, Key, KeyState, Modifier, Modifiers, MonitorSelector,
  RuleValue, Step, ToggleAction, WorkspaceSelector, group, workspace,
};
use hyprland_socket::{Color, EventWorkspace, Request, WindowSelector, query};
use std::time::Duration;

/// Checks that `dispatcher` is sent as the call `lua`.
#[track_caller]
fn renders(dispatcher: impl Into<Dispatch>, lua: &str) {
  assert_eq!(dispatcher.into().encode(), format!("dispatch {lua}"));
}

#[test]
fn a_string_argument_cannot_end_its_literal() {
  renders(
    dispatch::Submap::new("resize"),
    r#"hl.dsp.submap("resize")"#,
  );
  renders(
    dispatch::Submap::new(r#"say "hi""#),
    r#"hl.dsp.submap("say \"hi\"")"#,
  );
  renders(dispatch::Submap::new(r"C:\"), r#"hl.dsp.submap("C:\\")"#);
  renders(dispatch::Submap::new(r#"\""#), r#"hl.dsp.submap("\\\"")"#);
  renders(
    dispatch::Submap::new("one\ntwo\r\n"),
    r#"hl.dsp.submap("one\ntwo\r\n")"#,
  );
  renders(
    dispatch::Submap::new("\0\u{1b}1\t\u{7f}"),
    r#"hl.dsp.submap("\000\0271\009\127")"#,
  );
  renders(
    dispatch::Submap::new("größe 日本"),
    r#"hl.dsp.submap("größe 日本")"#,
  );
}

#[test]
fn closing_the_call_to_inject_another_stays_inside_the_string() {
  renders(
    dispatch::Submap::new(r#"x"), hl.dsp.exit() --"#),
    r#"hl.dsp.submap("x\"), hl.dsp.exit() --")"#,
  );
  renders(
    dispatch::Submap::new(r#"x\"), hl.dsp.exit() --"#),
    r#"hl.dsp.submap("x\\\"), hl.dsp.exit() --")"#,
  );
  renders(
    dispatch::FocusWindow::new(WindowSelector::Title("x\" })\nhl.dsp.exit()".to_owned())),
    r#"hl.dsp.focus({ window = "title:x\" })\nhl.dsp.exit()" })"#,
  );
}

/// The window most tests act on.
fn chat() -> WindowSelector {
  WindowSelector::address("0x5581c0a10040")
}

#[test]
fn dispatchers_without_arguments() {
  renders(dispatch::Exit::new(), "hl.dsp.exit()");
  renders(dispatch::ReloadConfig::new(), "hl.dsp.reload_config()");
  renders(
    dispatch::ForceRendererReload::new(),
    "hl.dsp.force_renderer_reload()",
  );
  renders(
    dispatch::ReleaseInputCapture::new(),
    "hl.dsp.release_input_capture()",
  );
  renders(dispatch::NoOp::new(), "hl.dsp.no_op()");
}

#[test]
fn dispatchers_taking_plain_text() {
  renders(
    dispatch::ExecRaw::new("notify-send 'hi there'"),
    r#"hl.dsp.exec_raw("notify-send 'hi there'")"#,
  );
  renders(
    dispatch::Layout::new("splitratio 0.1"),
    r#"hl.dsp.layout("splitratio 0.1")"#,
  );
  renders(
    dispatch::Event::new("my,data"),
    r#"hl.dsp.event("my,data")"#,
  );
  renders(
    dispatch::Global::new("org.example.chat:mute"),
    r#"hl.dsp.global("org.example.chat:mute")"#,
  );
}

#[test]
fn forcing_idle_takes_seconds() {
  renders(
    dispatch::ForceIdle::new(Duration::from_secs(5)),
    "hl.dsp.force_idle(5.0)",
  );
  renders(
    dispatch::ForceIdle::new(Duration::from_millis(1500)),
    "hl.dsp.force_idle(1.5)",
  );
}

#[test]
fn running_a_command() {
  renders(
    dispatch::ExecCmd::new("example-terminal --title \"a b\""),
    r#"hl.dsp.exec_cmd("example-terminal --title \"a b\"")"#,
  );
}

#[test]
fn running_a_command_with_window_rules() {
  let gradient = Gradient::new(Color::rgb(0x33, 0xcc, 0xff))
    .color(Color::rgba(0, 0xff, 0x99, 0x0e))
    .angle(45);

  renders(
    dispatch::ExecCmd::new("example-terminal")
      .rule("float", true)
      .rule("workspace", "special:chat silent")
      .rule("rounding", 12)
      .rule("rounding_power", 2.5)
      .rule("size", (800, 600))
      .rule("move", ("monitor_w-100", "20"))
      .rule("border_color", gradient),
    concat!(
      r#"hl.dsp.exec_cmd("example-terminal", { ["float"] = true, "#,
      r#"["workspace"] = "special:chat silent", ["rounding"] = 12, "#,
      r#"["rounding_power"] = 2.5, ["size"] = { "800", "600" }, "#,
      r#"["move"] = { "monitor_w-100", "20" }, ["border_color"] = "#,
      r#"{ colors = { "rgba(33ccffff)", "rgba(00ff990e)" }, angle = 45 } })"#
    ),
  );

  renders(
    dispatch::ExecCmd::new("x").rule(r#"a"] = 1 }) --"#, r#"" }) --"#),
    r#"hl.dsp.exec_cmd("x", { ["a\"] = 1 }) --"] = "\" }) --" })"#,
  );
}

#[test]
fn a_number_without_a_lua_literal_still_renders_as_a_number() {
  let ratio = |value: f64| dispatch::ExecCmd::new("x").rule("a", RuleValue::Float(value));

  renders(ratio(f64::NAN), r#"hl.dsp.exec_cmd("x", { ["a"] = 0/0 })"#);
  renders(
    ratio(f64::INFINITY),
    r#"hl.dsp.exec_cmd("x", { ["a"] = 1/0 })"#,
  );
  renders(
    ratio(f64::NEG_INFINITY),
    r#"hl.dsp.exec_cmd("x", { ["a"] = -1/0 })"#,
  );
  renders(ratio(1e300), r#"hl.dsp.exec_cmd("x", { ["a"] = 1e300 })"#);
}

#[test]
fn passing_and_sending_keys() {
  renders(
    dispatch::Pass::new(chat()),
    r#"hl.dsp.pass({ window = "address:0x5581c0a10040" })"#,
  );
  renders(
    dispatch::SendShortcut::new([Modifier::Super, Modifier::Shift], "f"),
    r#"hl.dsp.send_shortcut({ mods = "SUPER SHIFT", key = "f" })"#,
  );
  renders(
    dispatch::SendShortcut::new(Modifiers::default(), Key::Code(36)).window(chat()),
    r#"hl.dsp.send_shortcut({ mods = "", key = "code:36", window = "address:0x5581c0a10040" })"#,
  );
  renders(
    dispatch::SendKeyState::new(Modifier::Ctrl, Key::Mouse(272), KeyState::Down),
    r#"hl.dsp.send_key_state({ mods = "CTRL", key = "mouse:272", state = "down" })"#,
  );
  renders(
    dispatch::SendKeyState::new([], "Return", KeyState::Up).window(chat()),
    r#"hl.dsp.send_key_state({ mods = "", key = "Return", state = "up", window = "address:0x5581c0a10040" })"#,
  );
  renders(
    dispatch::SendKeyState::new([], "Return", KeyState::Repeat),
    r#"hl.dsp.send_key_state({ mods = "", key = "Return", state = "repeat" })"#,
  );
}

#[test]
fn every_modifier_has_a_name() {
  use Modifier::{Alt, Caps, Ctrl, Mod2, Mod3, Mod5, Shift, Super};

  renders(
    dispatch::SendShortcut::new([Shift, Caps, Ctrl, Alt, Mod2, Mod3, Super, Mod5], "f"),
    r#"hl.dsp.send_shortcut({ mods = "SHIFT CAPS CTRL ALT MOD2 MOD3 SUPER MOD5", key = "f" })"#,
  );
}

#[test]
fn switching_monitors_on_and_off() {
  renders(dispatch::Dpms::new(), "hl.dsp.dpms()");
  renders(
    dispatch::Dpms::new().action(ToggleAction::Disable),
    r#"hl.dsp.dpms({ action = "disable" })"#,
  );
  renders(
    dispatch::Dpms::new()
      .monitor(MonitorSelector::name("DP-1"))
      .action(ToggleAction::Enable),
    r#"hl.dsp.dpms({ action = "enable", monitor = "DP-1" })"#,
  );
}

#[test]
fn focusing() {
  renders(
    dispatch::FocusDirection::new(Direction::Left),
    r#"hl.dsp.focus({ direction = "left" })"#,
  );
  renders(
    dispatch::FocusMonitor::new(MonitorSelector::Relative(1)),
    r#"hl.dsp.focus({ monitor = "+1" })"#,
  );
  renders(
    dispatch::FocusWorkspace::new(WorkspaceSelector::address("2")),
    r#"hl.dsp.focus({ workspace = "2" })"#,
  );
  renders(
    dispatch::FocusWorkspace::new(WorkspaceSelector::Open(Step::By(-1))).on_current_monitor(true),
    r#"hl.dsp.focus({ workspace = "e-1", on_current_monitor = true })"#,
  );
  renders(
    dispatch::FocusWindow::new(chat()),
    r#"hl.dsp.focus({ window = "address:0x5581c0a10040" })"#,
  );
  renders(
    dispatch::FocusUrgentOrLast::new(),
    "hl.dsp.focus({ urgent_or_last = true })",
  );
  renders(dispatch::FocusLast::new(), "hl.dsp.focus({ last = true })");
}

#[test]
fn window_dispatchers_taking_only_a_window() {
  renders(window::Close::new(), "hl.dsp.window.close()");
  renders(
    window::Close::new().window(chat()),
    r#"hl.dsp.window.close({ window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::Kill::new().window(WindowSelector::Pid(4242)),
    r#"hl.dsp.window.kill({ window = "pid:4242" })"#,
  );
  renders(window::Center::new(), "hl.dsp.window.center()");
  renders(
    window::Center::new().window(chat()),
    r#"hl.dsp.window.center({ window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::ClearTags::new().window(chat()),
    r#"hl.dsp.window.clear_tags({ window = "address:0x5581c0a10040" })"#,
  );
}

#[test]
fn window_dispatchers_for_the_focused_window_only() {
  renders(
    window::ToggleSwallow::new(),
    "hl.dsp.window.toggle_swallow()",
  );
  renders(window::BringToTop::new(), "hl.dsp.window.bring_to_top()");
  renders(
    window::DenyFromGroup::new(),
    "hl.dsp.window.deny_from_group()",
  );
  renders(
    window::DenyFromGroup::new().action(ToggleAction::Enable),
    r#"hl.dsp.window.deny_from_group({ action = "enable" })"#,
  );
}

#[test]
fn signalling_a_window() {
  renders(
    window::Signal::new(15),
    "hl.dsp.window.signal({ signal = 15 })",
  );
  renders(
    window::Signal::new(9).window(chat()),
    r#"hl.dsp.window.signal({ signal = 9, window = "address:0x5581c0a10040" })"#,
  );
}

#[test]
fn window_states_that_are_on_or_off() {
  renders(window::Float::new(), "hl.dsp.window.float()");
  renders(
    window::Float::new()
      .action(ToggleAction::Toggle)
      .window(chat()),
    r#"hl.dsp.window.float({ action = "toggle", window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::Pseudo::new().action(ToggleAction::Enable),
    r#"hl.dsp.window.pseudo({ action = "enable" })"#,
  );
  renders(
    window::Pin::new()
      .action(ToggleAction::Disable)
      .window(chat()),
    r#"hl.dsp.window.pin({ action = "disable", window = "address:0x5581c0a10040" })"#,
  );
}

#[test]
fn fullscreen() {
  renders(window::Fullscreen::new(), "hl.dsp.window.fullscreen()");
  renders(
    window::Fullscreen::new()
      .mode(FullscreenKind::Maximized)
      .action(FullscreenAction::Set)
      .layout_aware(false)
      .window(chat()),
    r#"hl.dsp.window.fullscreen({ mode = "maximized", action = "set", layout_aware = false, window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::Fullscreen::new().mode(FullscreenKind::Fullscreen),
    r#"hl.dsp.window.fullscreen({ mode = "fullscreen" })"#,
  );
  renders(
    window::FullscreenState::new(FullscreenLevel::Fullscreen, FullscreenLevel::None),
    "hl.dsp.window.fullscreen_state({ internal = 2, client = 0 })",
  );
  renders(
    window::FullscreenState::new(FullscreenLevel::Keep, FullscreenLevel::Maximized)
      .action(FullscreenAction::Toggle)
      .layout_aware(true)
      .window(chat()),
    r#"hl.dsp.window.fullscreen_state({ internal = -1, client = 1, action = "toggle", layout_aware = true, window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::Fullscreen::new().action(FullscreenAction::Unset),
    r#"hl.dsp.window.fullscreen({ action = "unset" })"#,
  );
}

#[test]
fn moving_a_window() {
  renders(
    window::MoveDirection::new(Direction::Right),
    r#"hl.dsp.window.move({ direction = "right" })"#,
  );
  renders(
    window::MoveDirection::new(Direction::Up)
      .group_aware(true)
      .window(chat()),
    r#"hl.dsp.window.move({ direction = "up", group_aware = true, window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::MoveTo::new(100, -200),
    "hl.dsp.window.move({ x = 100, y = -200 })",
  );
  renders(
    window::MoveBy::new(-10, 0).window(chat()),
    r#"hl.dsp.window.move({ x = -10, y = 0, relative = true, window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::MoveToWorkspace::new(WorkspaceSelector::address("special:chat")),
    r#"hl.dsp.window.move({ workspace = "special:chat" })"#,
  );
  renders(
    window::MoveToWorkspace::new(WorkspaceSelector::address("3"))
      .follow(false)
      .window(chat()),
    r#"hl.dsp.window.move({ workspace = "3", follow = false, window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::MoveToMonitor::new(Direction::Left)
      .follow(true)
      .window(chat()),
    r#"hl.dsp.window.move({ monitor = "left", follow = true, window = "address:0x5581c0a10040" })"#,
  );
}

#[test]
fn moving_a_window_in_and_out_of_groups() {
  renders(
    window::MoveIntoGroup::new(Direction::Left).window(chat()),
    r#"hl.dsp.window.move({ into_group = "left", window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::MoveIntoOrCreateGroup::new(Direction::Down).window(chat()),
    r#"hl.dsp.window.move({ into_or_create_group = "down", window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::MoveOutOfGroup::new(),
    "hl.dsp.window.move({ out_of_group = true })",
  );
  renders(
    window::MoveOutOfGroup::new()
      .direction(Direction::Right)
      .window(chat()),
    r#"hl.dsp.window.move({ out_of_group = "right", window = "address:0x5581c0a10040" })"#,
  );
}

#[test]
fn swapping_windows() {
  renders(
    window::SwapDirection::new(Direction::Down).window(chat()),
    r#"hl.dsp.window.swap({ direction = "down", window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::SwapWith::new(WindowSelector::Class("org\\.example".to_owned())).window(chat()),
    r#"hl.dsp.window.swap({ target = "class:org\\.example", window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::SwapNext::new(),
    "hl.dsp.window.swap({ next = true })",
  );
  renders(
    window::SwapPrev::new().window(chat()),
    r#"hl.dsp.window.swap({ prev = true, window = "address:0x5581c0a10040" })"#,
  );
}

#[test]
fn resizing_a_window() {
  renders(
    window::ResizeTo::new(800, 600),
    "hl.dsp.window.resize({ x = 800, y = 600 })",
  );
  renders(
    window::ResizeBy::new(-20, 0).window(chat()),
    r#"hl.dsp.window.resize({ x = -20, y = 0, relative = true, window = "address:0x5581c0a10040" })"#,
  );
}

#[test]
fn dragging_with_the_mouse() {
  renders(window::Drag::new(), "hl.dsp.window.drag()");
  renders(window::DragResize::new(), "hl.dsp.window.resize()");
  renders(
    window::DragResize::new().keep_aspect_ratio(false),
    "hl.dsp.window.resize({ keep_aspect_ratio = false })",
  );
}

#[test]
fn cycling_through_windows() {
  renders(window::CycleNext::new(), "hl.dsp.window.cycle_next()");
  renders(
    window::CycleNext::new()
      .next(false)
      .only(CycleFilter::Tiled)
      .window(chat()),
    r#"hl.dsp.window.cycle_next({ next = false, tiled = true, window = "address:0x5581c0a10040" })"#,
  );
  renders(
    window::CycleNext::new().only(CycleFilter::Floating),
    "hl.dsp.window.cycle_next({ floating = true })",
  );
}

#[test]
fn tagging_a_window() {
  renders(
    window::Tag::new(TagChange::Add("music".to_owned())),
    r#"hl.dsp.window.tag({ tag = "+music" })"#,
  );
  renders(
    window::Tag::new(TagChange::Remove("music".to_owned())),
    r#"hl.dsp.window.tag({ tag = "-music" })"#,
  );
  renders(
    window::Tag::new(TagChange::Toggle("music".to_owned())).window(chat()),
    r#"hl.dsp.window.tag({ tag = "music", window = "address:0x5581c0a10040" })"#,
  );
}

#[test]
fn stacking_a_window() {
  renders(
    window::AlterZorder::new(ZOrder::Top),
    r#"hl.dsp.window.alter_zorder({ mode = "top" })"#,
  );
  renders(
    window::AlterZorder::new(ZOrder::Bottom).window(chat()),
    r#"hl.dsp.window.alter_zorder({ mode = "bottom", window = "address:0x5581c0a10040" })"#,
  );
}

/// Checks the property name and value text that `prop` is sent as.
#[track_caller]
fn sets(prop: Prop, name: &str, value: &str) {
  renders(
    window::SetProp::new(prop),
    &format!(r#"hl.dsp.window.set_prop({{ prop = "{name}", value = "{value}" }})"#),
  );
}

#[test]
fn a_size_limit_is_always_two_whole_numbers() {
  sets(
    Prop::MaxSize {
      width: 800,
      height: 600,
    },
    "max_size",
    "800 600",
  );
  sets(
    Prop::MinSize {
      width: 0,
      height: u32::MAX,
    },
    "min_size",
    "0 4294967295",
  );
}

#[test]
fn window_properties() {
  renders(
    window::SetProp::new(Prop::Flag(PropFlag::NoBlur, FlagChange::Set(true))).window(chat()),
    r#"hl.dsp.window.set_prop({ prop = "no_blur", value = "true", window = "address:0x5581c0a10040" })"#,
  );

  sets(
    Prop::Flag(PropFlag::Opaque, FlagChange::Set(false)),
    "opaque",
    "false",
  );
  sets(
    Prop::Flag(PropFlag::Xray, FlagChange::Toggle),
    "xray",
    "toggle",
  );
  sets(
    Prop::Flag(PropFlag::StayFocused, FlagChange::Unset),
    "stay_focused",
    "unset",
  );
  sets(Prop::Opacity(0.85), "opacity", "0.85");
  sets(Prop::OpacityInactive(1.0), "opacity_inactive", "1");
  sets(Prop::OpacityFullscreen(0.5), "opacity_fullscreen", "0.5");
  sets(Prop::OpacityOverride(true), "opacity_override", "true");
  sets(
    Prop::OpacityInactiveOverride(false),
    "opacity_inactive_override",
    "false",
  );
  sets(
    Prop::OpacityFullscreenOverride(true),
    "opacity_fullscreen_override",
    "true",
  );
  sets(Prop::BorderSize(IntChange::Set(3)), "border_size", "3");
  sets(Prop::Rounding(IntChange::By(-2)), "rounding", "relative -2");
  sets(Prop::Rounding(IntChange::Unset), "rounding", "unset");
  sets(
    Prop::RoundingPower(FloatChange::Set(2.5)),
    "rounding_power",
    "2.5",
  );
  sets(
    Prop::ScrollMouse(FloatChange::By(0.25)),
    "scroll_mouse",
    "relative 0.25",
  );
  sets(
    Prop::ScrollTouchpad(FloatChange::Unset),
    "scroll_touchpad",
    "unset",
  );
  sets(
    Prop::IdleInhibit(Some(IdleInhibit::Fullscreen)),
    "idle_inhibit",
    "2",
  );
  sets(Prop::IdleInhibit(None), "idle_inhibit", "unset");
  sets(
    Prop::Animation(Some("slide left".to_owned())),
    "animation",
    "slide left",
  );
  sets(Prop::Animation(None), "animation", "unset");
}

#[test]
fn window_border_colours() {
  let blue = Color::rgb(0x33, 0xcc, 0xff);

  sets(
    Prop::ActiveBorderColor(Some(blue.into())),
    "active_border_color",
    "rgba(33ccffff)",
  );
  sets(
    Prop::InactiveBorderColor(None),
    "inactive_border_color",
    "-1",
  );
  sets(
    Prop::ActiveBorderColor(Some(
      Gradient::new(blue).color(Color::rgba(0, 0, 0, 0)).angle(45),
    )),
    "active_border_color",
    "gradient rgba(33ccffff) rgba(00000000) 45deg",
  );
}

#[test]
fn every_on_or_off_property_has_a_name() {
  let flags = [
    (PropFlag::AllowsInput, "allows_input"),
    (PropFlag::Decorate, "decorate"),
    (PropFlag::FocusOnActivate, "focus_on_activate"),
    (PropFlag::KeepAspectRatio, "keep_aspect_ratio"),
    (PropFlag::NearestNeighbor, "nearest_neighbor"),
    (PropFlag::NoAnim, "no_anim"),
    (PropFlag::NoBlur, "no_blur"),
    (PropFlag::NoDim, "no_dim"),
    (PropFlag::NoFocus, "no_focus"),
    (PropFlag::NoMaxSize, "no_max_size"),
    (PropFlag::NoShadow, "no_shadow"),
    (PropFlag::NoGlow, "no_glow"),
    (PropFlag::NoWobble, "no_wobble"),
    (PropFlag::NoShortcutsInhibit, "no_shortcuts_inhibit"),
    (PropFlag::Opaque, "opaque"),
    (PropFlag::DimAround, "dim_around"),
    (PropFlag::ForceRgbx, "force_rgbx"),
    (PropFlag::SyncFullscreen, "sync_fullscreen"),
    (PropFlag::Immediate, "immediate"),
    (PropFlag::Xray, "xray"),
    (PropFlag::RenderUnfocused, "render_unfocused"),
    (PropFlag::NoFollowMouse, "no_follow_mouse"),
    (PropFlag::NoScreenShare, "no_screen_share"),
    (PropFlag::NoVrr, "no_vrr"),
    (PropFlag::NoAutoHdr, "no_auto_hdr"),
    (PropFlag::PersistentSize, "persistent_size"),
    (PropFlag::StayFocused, "stay_focused"),
  ];

  for (flag, name) in flags {
    sets(Prop::Flag(flag, FlagChange::Set(true)), name, "true");
  }
}

#[test]
fn workspace_dispatchers() {
  renders(
    workspace::Rename::new("2").name("code, \"misc\""),
    r#"hl.dsp.workspace.rename({ workspace = "2", name = "code, \"misc\"" })"#,
  );
  renders(
    workspace::Rename::new("mail"),
    r#"hl.dsp.workspace.rename({ workspace = "name:mail" })"#,
  );
  renders(
    workspace::ChangeId::new(2, 5),
    r#"hl.dsp.workspace.change_id({ workspace = "2", id = 5 })"#,
  );
  renders(
    workspace::Move::new(MonitorSelector::name("DP-1")),
    r#"hl.dsp.workspace.move({ monitor = "DP-1" })"#,
  );
  renders(
    workspace::Move::new(Direction::Right).workspace(WorkspaceSelector::address("3")),
    r#"hl.dsp.workspace.move({ monitor = "right", workspace = "3" })"#,
  );
  renders(
    workspace::SwapMonitors::new(MonitorSelector::Current, MonitorSelector::Id(1)),
    r#"hl.dsp.workspace.swap_monitors({ monitor1 = "current", monitor2 = "1" })"#,
  );
}

#[test]
fn a_special_workspace_is_toggled_by_name_or_address() {
  renders(
    workspace::ToggleSpecial::new(),
    "hl.dsp.workspace.toggle_special()",
  );
  renders(
    workspace::ToggleSpecial::new().name("chat"),
    r#"hl.dsp.workspace.toggle_special("chat")"#,
  );
  renders(
    workspace::ToggleSpecial::new().name("special:chat"),
    r#"hl.dsp.workspace.toggle_special("chat")"#,
  );
}

#[test]
fn group_dispatchers() {
  renders(group::Toggle::new(), "hl.dsp.group.toggle()");
  renders(
    group::Toggle::new().window(chat()),
    r#"hl.dsp.group.toggle({ window = "address:0x5581c0a10040" })"#,
  );
  renders(group::Next::new(), "hl.dsp.group.next()");
  renders(
    group::Next::new().window(chat()),
    r#"hl.dsp.group.next({ window = "address:0x5581c0a10040" })"#,
  );
  renders(
    group::Prev::new().window(chat()),
    r#"hl.dsp.group.prev({ window = "address:0x5581c0a10040" })"#,
  );
  renders(group::Active::new(1), "hl.dsp.group.active({ index = 1 })");
  renders(
    group::Active::new(0).window(chat()),
    r#"hl.dsp.group.active({ index = 0, window = "address:0x5581c0a10040" })"#,
  );
  renders(group::MoveWindow::new(), "hl.dsp.group.move_window()");
  renders(
    group::MoveWindow::new().forward(false),
    "hl.dsp.group.move_window({ forward = false })",
  );
}

#[test]
fn locking_groups() {
  renders(group::Lock::new(), "hl.dsp.group.lock()");
  renders(
    group::Lock::new()
      .action(ToggleAction::Enable)
      .window(chat()),
    r#"hl.dsp.group.lock({ action = "enable", window = "address:0x5581c0a10040" })"#,
  );
  renders(
    group::LockAll::new().action(ToggleAction::Disable),
    r#"hl.dsp.group.lock({ all = true, action = "disable" })"#,
  );
  renders(group::LockActive::new(), "hl.dsp.group.lock_active()");
  renders(
    group::LockActive::new().action(ToggleAction::Toggle),
    r#"hl.dsp.group.lock_active({ action = "toggle" })"#,
  );
}

#[test]
fn cursor_dispatchers() {
  renders(
    cursor::Move::new(100, -200),
    "hl.dsp.cursor.move({ x = 100, y = -200 })",
  );

  for (corner, number) in [
    (Corner::BottomLeft, 0),
    (Corner::BottomRight, 1),
    (Corner::TopRight, 2),
    (Corner::TopLeft, 3),
  ] {
    renders(
      cursor::MoveToCorner::new(corner),
      &format!("hl.dsp.cursor.move_to_corner({{ corner = {number} }})"),
    );
  }

  renders(
    cursor::MoveToCorner::new(Corner::TopLeft).window(chat()),
    r#"hl.dsp.cursor.move_to_corner({ corner = 3, window = "address:0x5581c0a10040" })"#,
  );
}

#[test]
fn window_selectors() {
  let text = |text: &str| text.to_owned();

  for (selector, rendered) in [
    (WindowSelector::Active, "activewindow"),
    (WindowSelector::Floating, "floating"),
    (WindowSelector::Tiled, "tiled"),
    (WindowSelector::Address(text("0x1f")), "address:0x1f"),
    (WindowSelector::Class(text("a.*")), "class:a.*"),
    (WindowSelector::InitialClass(text("a")), "initialclass:a"),
    (WindowSelector::Title(text("a b")), "title:a b"),
    (WindowSelector::InitialTitle(text("a")), "initialtitle:a"),
    (WindowSelector::Tag(text("music")), "tag:music"),
    (WindowSelector::Pid(4242), "pid:4242"),
    (WindowSelector::StableId(text("18000a")), "stableid:18000a"),
  ] {
    renders(
      dispatch::FocusWindow::new(selector),
      &format!(r#"hl.dsp.focus({{ window = "{rendered}" }})"#),
    );
  }
}

#[test]
fn a_workspace_address_is_never_read_as_another_kind_of_selector() {
  for (address, rendered) in [
    ("2", "2"),
    ("special:chat", "special:chat"),
    ("special:special", "special:special"),
    ("mail", "name:mail"),
    ("code, misc", "name:code, misc"),
    ("next", "name:next"),
    ("+1", "name:+1"),
    ("special", "name:special"),
    ("name:odd", "name:name:odd"),
  ] {
    renders(
      dispatch::FocusWorkspace::new(WorkspaceSelector::address(address)),
      &format!(r#"hl.dsp.focus({{ workspace = "{rendered}" }})"#),
    );
  }
}

#[test]
fn workspace_selectors() {
  let empty = |on_monitor, after_current| WorkspaceSelector::Empty {
    on_monitor,
    after_current,
  };

  for (selector, rendered) in [
    (WorkspaceSelector::Relative(1), "+1"),
    (WorkspaceSelector::Relative(-2), "-2"),
    (WorkspaceSelector::Open(Step::By(1)), "e+1"),
    (WorkspaceSelector::Open(Step::Nth(2)), "e~2"),
    (WorkspaceSelector::OpenOnMonitor(Step::By(-1)), "m-1"),
    (WorkspaceSelector::OpenOnMonitor(Step::Nth(2)), "m~2"),
    (WorkspaceSelector::OnMonitor(Step::By(1)), "r+1"),
    (WorkspaceSelector::OnMonitor(Step::Nth(3)), "r~3"),
    (WorkspaceSelector::Previous, "previous"),
    (
      WorkspaceSelector::PreviousPerMonitor,
      "previous_per_monitor",
    ),
    (WorkspaceSelector::Next, "next"),
    (empty(false, false), "empty"),
    (empty(true, false), "emptym"),
    (empty(false, true), "emptyn"),
    (empty(true, true), "emptymn"),
  ] {
    renders(
      dispatch::FocusWorkspace::new(selector),
      &format!(r#"hl.dsp.focus({{ workspace = "{rendered}" }})"#),
    );
  }
}

#[test]
fn monitor_selectors() {
  for (selector, rendered) in [
    (MonitorSelector::Current, "current"),
    (MonitorSelector::Direction(Direction::Up), "up"),
    (MonitorSelector::Relative(1), "+1"),
    (MonitorSelector::Relative(-1), "-1"),
    (MonitorSelector::Id(0), "0"),
    (MonitorSelector::name("DP-1"), "DP-1"),
    (
      MonitorSelector::Description("Example Corp".to_owned()),
      "desc:Example Corp",
    ),
  ] {
    renders(
      dispatch::FocusMonitor::new(selector),
      &format!(r#"hl.dsp.focus({{ monitor = "{rendered}" }})"#),
    );
  }
}

#[test]
fn replies_and_events_select_what_they_describe() {
  let clients = query::Clients
    .decode(include_str!("fixtures/queries/clients.json"))
    .unwrap();
  let client = &clients[0];

  renders(
    window::Close::new().window(client),
    &format!(
      r#"hl.dsp.window.close({{ window = "address:{}" }})"#,
      client.address
    ),
  );

  let active = query::ActiveWorkspace
    .decode(include_str!("fixtures/queries/activeworkspace.json"))
    .unwrap();

  renders(
    dispatch::FocusWorkspace::new(&active),
    r#"hl.dsp.focus({ workspace = "1" })"#,
  );

  renders(
    workspace::Rename::new(&active).name("home"),
    r#"hl.dsp.workspace.rename({ workspace = "1", name = "home" })"#,
  );

  renders(
    window::MoveToWorkspace::new(&EventWorkspace::new("mail", "Mail")),
    r#"hl.dsp.window.move({ workspace = "name:mail" })"#,
  );

  let monitors = query::Monitors
    .decode(include_str!("fixtures/queries/monitors.json"))
    .unwrap();

  renders(
    dispatch::FocusMonitor::new(&monitors[0]),
    &format!(r#"hl.dsp.focus({{ monitor = "{}" }})"#, monitors[0].name),
  );
}
