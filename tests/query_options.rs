//! Queries about config options and window properties.

use hyprland_socket::{Edges, Error, OptionValue, PropertyValue, Request, WindowSelector, query};

/// Decodes `reply` as the value of a config option.
fn option_value(reply: &str) -> OptionValue {
  query::ConfigOption::new("example")
    .unwrap()
    .decode(reply)
    .unwrap()
    .value
}

/// Decodes `reply` as the value of a window property.
fn property(reply: &str) -> PropertyValue {
  query::WindowProperty::new(WindowSelector::Active, "example")
    .unwrap()
    .decode(reply)
    .unwrap()
}

#[test]
fn queries_with_arguments_ask_for_json() {
  assert_eq!(query::Descriptions.encode(), "j/descriptions");
  assert_eq!(
    query::ConfigOption::new("general:gaps_in")
      .unwrap()
      .encode(),
    "j/getoption general:gaps_in"
  );
  assert_eq!(
    query::WindowProperty::new(WindowSelector::Title("a/b".to_owned()), "opacity")
      .unwrap()
      .encode(),
    "j/getprop title:a/b opacity"
  );
}

#[test]
fn an_option_says_whether_the_config_sets_it() {
  let option = query::ConfigOption::new("general.border_size")
    .unwrap()
    .decode(include_str!(
      "fixtures/queries/getoption general.border_size.json"
    ))
    .unwrap();

  assert_eq!(option.option, "general.border_size");

  assert_eq!(option.value, OptionValue::Int(0));
  assert!(option.set);
}

#[test]
fn option_values_keep_their_type() {
  assert_eq!(
    option_value(r#"{"option": "animations:enabled", "bool": true, "set": true }"#),
    OptionValue::Bool(true)
  );
  assert_eq!(
    option_value(r#"{"option": "decoration:active_opacity", "float": 1.000000, "set": true }"#),
    OptionValue::Float(1.0)
  );
  assert_eq!(
    option_value(r#"{"option": "decoration:shadow:offset", "vec2": [0,8], "set": true }"#),
    OptionValue::Vec2([0.0, 8.0])
  );
  assert_eq!(
    option_value(r#"{"option": "input:kb_layout", "str": "us", "set": true }"#),
    OptionValue::Str("us".to_owned())
  );
  assert_eq!(
    option_value(r#"{"option": "general:gaps_in", "css": "1 2 3 4", "set": true }"#),
    OptionValue::Css(Edges::new(1, 2, 3, 4))
  );
  assert_eq!(
    option_value(
      r#"{"option": "general:col.active_border", "gradient": "ffffffff 0deg", "set": false }"#
    ),
    OptionValue::Gradient("ffffffff 0deg".to_owned())
  );
  assert_eq!(
    option_value(r#"{"option": "plugin:example", "custom": "5 5 5 5", "set": true }"#),
    OptionValue::Custom("5 5 5 5".to_owned())
  );
  assert_eq!(
    option_value(r#"{"option": "example", "font_weight": "400", "set": false }"#),
    OptionValue::FontWeight("400".to_owned())
  );
}

#[test]
fn an_unset_string_option_is_empty() {
  assert_eq!(
    option_value(r#"{"option": "input:kb_file", "str": "[[EMPTY]]", "set": false }"#),
    OptionValue::Str(String::new())
  );
}

#[test]
fn a_string_option_is_read_as_hyprland_wrote_it() {
  let values = [
    r"C:\new\d+",
    r#"a "quoted" word"#,
    r#""#,
    r#"""#,
    r#"a", "set": false }, "str": "b"#,
    "two\nlines",
    "ends in a backslash\\",
  ];

  for value in values {
    let option = query::ConfigOption::new("misc:swallow_regex")
      .unwrap()
      .decode(&format!(
        r#"{{"option": "misc:swallow_regex", "str": "{value}", "set": true }}"#
      ))
      .unwrap();

    assert_eq!(option.option, "misc:swallow_regex");

    assert_eq!(option.value, OptionValue::Str(value.to_owned()));
    assert!(option.set);
  }
}

#[test]
fn unreadable_option_replies_are_decode_errors() {
  for refusal in [
    "no such option",
    "invalid type (internal error)",
    r#"{"option": "input:kb_file", "str": "a"b", "set": maybe }"#,
    r#"{"option": "input:kb_file", "str": "a"b"#,
    r#"{"option": "general:gaps_in", "css": "1 2 3", "set": true }"#,
    r#"{"option": "general:gaps_in", "css": "1 2 3 4 5", "set": true }"#,
    r#"{"option": "example", "set": true }"#,
  ] {
    let error = query::ConfigOption::new("example")
      .unwrap()
      .decode(refusal)
      .unwrap_err();

    assert!(matches!(
      error,
      Error::Decode { request, reply, .. } if request == "j/getoption example" && reply == refusal
    ));
  }
}

#[test]
fn descriptions_tell_the_types_apart() {
  let options = query::Descriptions
    .decode(include_str!("fixtures/queries/descriptions.json"))
    .unwrap();
  let default = |name: &str| {
    &options
      .iter()
      .find(|option| option.name == name)
      .unwrap()
      .default
  };

  assert_eq!(options.len(), 15);
  assert_eq!(*default("general:border_size"), OptionValue::Int(1));
  assert_eq!(*default("animations:enabled"), OptionValue::Bool(true));
  assert_eq!(
    *default("decoration:rounding_power"),
    OptionValue::Float(2.0)
  );
  assert_eq!(
    *default("general:gaps_in"),
    OptionValue::Css(Edges::new(5, 5, 5, 5))
  );
  assert_eq!(
    *default("decoration:shadow:offset"),
    OptionValue::Vec2([0.0, 0.0])
  );
  assert_eq!(
    *default("general:col.active_border"),
    OptionValue::Str("ffffffff 0deg".to_owned())
  );
  assert_eq!(*default("input:kb_file"), OptionValue::Str(String::new()));
}

#[test]
fn descriptions_hold_the_limits_and_named_values() {
  let options = query::Descriptions
    .decode(include_str!("fixtures/queries/descriptions.json"))
    .unwrap();

  let border = &options[0];

  assert_eq!(border.name, "general:border_size");
  assert_eq!(border.description, "size of the border around windows");
  assert_eq!(border.current, OptionValue::Int(0));
  assert_eq!((border.min, border.max), (Some(0.0), Some(20.0)));
  assert!(border.choices.is_empty());

  let corner = options
    .iter()
    .find(|option| option.name == "general:resize_corner")
    .unwrap();
  let choices: Vec<_> = corner
    .choices
    .iter()
    .map(|choice| (choice.name.as_str(), choice.value))
    .collect();

  assert_eq!(
    choices,
    [
      ("bottom_left", 4),
      ("bottom_right", 3),
      ("top_right", 2),
      ("top_left", 1),
      ("disable", 0),
    ]
  );
}

#[test]
fn an_option_hyprland_cannot_describe_is_left_out() {
  let options = query::Descriptions
    .decode(r#"[{},{"name":"a","description":"b","default":true,"current":false}]"#)
    .unwrap();

  assert_eq!(options.len(), 1);

  assert_eq!(options[0].current, OptionValue::Bool(false));
}

#[test]
fn unreadable_descriptions_are_a_decode_error() {
  for reply in [
    r#"[{"name":"a","description":"a "quoted" word","default":"","current":""}]"#,
    r#"[{"value":"general:border_size","description":"the format before 0.57"}]"#,
  ] {
    let error = query::Descriptions.decode(reply).unwrap_err();

    assert!(matches!(error, Error::Decode { reply: kept, .. } if kept == reply));
  }
}

#[test]
fn window_properties_keep_their_type() {
  assert_eq!(
    property(include_str!(
      "fixtures/queries/getprop activewindow max_size.json"
    )),
    PropertyValue::Size([None, None])
  );
  assert_eq!(
    property(r#"{"min_size": [20,20.5]}"#),
    PropertyValue::Size([Some(20.0), Some(20.5)])
  );
  assert_eq!(
    property(r#"{"allows_input": false}"#),
    PropertyValue::Bool(false)
  );
  assert_eq!(property(r#"{"opacity": 1}"#), PropertyValue::Number(1.0));
  assert_eq!(
    property(r#"{"active_border_color": "ffffffff 0deg"}"#),
    PropertyValue::Text("ffffffff 0deg".to_owned())
  );
}

#[test]
fn unreadable_property_replies_are_decode_errors() {
  let query = query::WindowProperty::new(WindowSelector::Active, "example").unwrap();

  for refusal in [
    "window not found",
    "prop not found",
    "not enough args",
    "{}",
  ] {
    let error = query.decode(refusal).unwrap_err();

    assert!(matches!(error, Error::Decode { reply, .. } if reply == refusal));
  }
}

#[test]
fn arguments_hyprland_would_split_are_refused() {
  let titled = WindowSelector::Title("a b".to_owned());
  let refused = [
    (
      query::ConfigOption::new("general:border size").map(drop),
      "j/getoption general:border size",
    ),
    (query::ConfigOption::new("").map(drop), "j/getoption "),
    (
      query::Decorations::new(titled.clone()).map(drop),
      "j/decorations title:a b",
    ),
    (
      query::WindowProperty::new(titled, "opacity").map(drop),
      "j/getprop title:a b opacity",
    ),
    (
      query::WindowProperty::new(WindowSelector::Active, "").map(drop),
      "j/getprop activewindow ",
    ),
  ];

  for (result, text) in refused {
    match result {
      Err(Error::InvalidRequest { request, .. }) => assert_eq!(request, text),
      other => panic!("expected `{text}` to be refused, got {other:?}"),
    }
  }
}
