//! Queries about the instance itself: version, status, lock state, config
//! errors, animations and diagnostics text.

use hyprland_socket::{ConfigProvider, Request, query};

#[test]
fn queries_ask_for_json_where_hyprland_has_it() {
  assert_eq!(query::Version.encode(), "j/version");
  assert_eq!(query::Locked.encode(), "j/locked");
  assert_eq!(query::ConfigErrors.encode(), "j/configerrors");
  assert_eq!(query::DeprecatedConfig.encode(), "j/deprecated-config");
  assert_eq!(query::Animations.encode(), "j/animations");
  assert_eq!(query::Splash.encode(), "splash");
  assert_eq!(query::SystemInfo.encode(), "systeminfo");
}

#[test]
fn the_version_includes_build_details() {
  let version = query::Version
    .decode(include_str!("fixtures/queries/version.json"))
    .unwrap();

  assert_eq!(version.version, "0.57.0");

  assert_eq!(version.branch, "unknown");
  assert_eq!(version.commit, "0123456789abcdef0123456789abcdef01234567");
  assert!(!version.dirty);
  assert_eq!(version.commit_message, "unknown");
  assert_eq!(version.commit_date, "2026-10-31");
  assert_eq!(version.tag, "v0.57.0");
  assert_eq!(version.commits, "0");
  assert_eq!(version.build_aquamarine, "0.15.1");
  assert_eq!(version.build_hyprlang, "0.6.8");
  assert_eq!(version.build_hyprutils, "0.14.3");
  assert_eq!(version.build_hyprcursor, "0.1.13");
  assert_eq!(version.build_hyprgraphics, "0.5.1");
  assert_eq!(version.system_aquamarine, "unknown");
  assert_eq!(version.system_hyprlang, "unknown");
  assert_eq!(version.system_hyprutils, "unknown");
  assert_eq!(version.system_hyprcursor, "unknown");
  assert_eq!(version.system_hyprgraphics, "unknown");
  assert_eq!(
    version.abi_hash,
    "0123456789abcdef0123456789abcdef01234567_aq_0.15_hu_0.14_hg_0.5_hc_0.1_hlg_0.6"
  );
  assert_eq!(version.flags, ["debug"]);
}

#[test]
fn the_version_of_an_older_hyprland_lacks_some_details() {
  let version = query::Version
    .decode(r#"{"branch":"main","commit":"0123","tag":"v0.40.0","flags":[]}"#)
    .unwrap();

  assert_eq!(version.tag, "v0.40.0");

  assert_eq!(version.version, "");
}

#[test]
fn status_names_the_provider_and_backend() {
  let status = query::Status
    .decode(include_str!("fixtures/queries/status.json"))
    .unwrap();

  assert_eq!(status.config_provider, ConfigProvider::Lua);

  assert!(status.config_provider == "lua");
  assert_eq!(status.backend, "drm");
}

#[test]
fn other_config_providers_keep_their_name() {
  let provider = |name: &str| {
    query::Status
      .decode(&format!(r#"{{"configProvider":"{name}"}}"#))
      .unwrap()
      .config_provider
  };

  assert_eq!(provider("hyprlang"), ConfigProvider::Hyprlang);
  assert!(provider("hyprlang") != "lua");
  assert_eq!(provider("error"), ConfigProvider::Other("error".to_owned()));
  assert_eq!(provider("error").to_string(), "error");
}

#[test]
fn the_session_is_locked_or_not() {
  let reply = include_str!("fixtures/queries/locked.json");

  assert!(!query::Locked.decode(reply).unwrap());
  assert!(
    query::Locked
      .decode(&reply.replace("false", "true"))
      .unwrap()
  );
}

#[test]
fn no_config_errors_is_an_empty_list() {
  let errors = query::ConfigErrors
    .decode(include_str!("fixtures/queries/configerrors.json"))
    .unwrap();

  assert!(errors.is_empty());

  let errors = query::ConfigErrors
    .decode("[\n\t\"line 3: unknown \\\"gap\\\"\",\n\t\"\",\n\t\"  in general\"\n]\n")
    .unwrap();

  assert_eq!(errors, [r#"line 3: unknown "gap""#, "  in general"]);
}

#[test]
fn deprecated_options_come_with_a_reason() {
  let none = query::DeprecatedConfig
    .decode(include_str!("fixtures/queries/deprecated-config.json"))
    .unwrap();

  assert!(none.is_empty());

  let notices = query::DeprecatedConfig
    .decode(r#"["example:option: use example:other", "example: going away"]"#)
    .unwrap();

  assert_eq!(notices.len(), 2);

  assert_eq!(notices[0], "example:option: use example:other");
}

#[test]
fn animations_come_with_their_curves() {
  let config = query::Animations
    .decode(include_str!("fixtures/queries/animations.json"))
    .unwrap();

  let animation = &config.animations[0];

  assert_eq!(animation.name, "workspacesIn");
  assert!(animation.overridden);
  assert_eq!(animation.bezier, "easeOutQuint");
  assert!(animation.enabled);
  assert_eq!(animation.speed, 2.5);
  assert_eq!(animation.style, "slidefade 20%");
  assert!(!config.animations[1].overridden);

  let curve = &config.beziers[0];

  assert_eq!(curve.name, "easeOutQuint");
  assert_eq!((curve.x0, curve.y0), (0.23, 1.0));
  assert_eq!((curve.x1, curve.y1), (0.32, 1.0));
}

#[test]
fn splash_and_system_info_are_plain_text() {
  assert_eq!(
    query::Splash.decode("Hello, there!\n").unwrap(),
    "Hello, there!"
  );
  assert!(
    query::Splash
      .decode(include_str!("fixtures/queries/splash.txt"))
      .unwrap()
      .starts_with("He was an X11 boy")
  );

  let info = include_str!("fixtures/queries/systeminfo.txt");

  assert_eq!(query::SystemInfo.decode(info).unwrap(), info);
}
