//! Splitting a byte stream into lines, independent of how the bytes arrive.

use hyprland_socket::LineSplitter;

#[test]
fn a_line_split_across_reads_comes_through_whole() {
  let mut lines = LineSplitter::new();

  lines.push(b"works");
  assert_eq!(lines.next_line(), None);
  lines.push(b"pacev2>>2,2\nsub");
  assert_eq!(lines.next_line().as_deref(), Some("workspacev2>>2,2"));
  assert_eq!(lines.next_line(), None);
  lines.push(b"map>>\n");
  assert_eq!(lines.next_line().as_deref(), Some("submap>>"));
  assert_eq!(lines.next_line(), None);
}

#[test]
fn one_read_can_hold_several_lines() {
  let mut lines = LineSplitter::new();

  lines.push(b"a\n\nb\n");

  assert_eq!(lines.next_line().as_deref(), Some("a"));
  assert_eq!(lines.next_line().as_deref(), Some(""));
  assert_eq!(lines.next_line().as_deref(), Some("b"));
  assert_eq!(lines.next_line(), None);
}

#[test]
fn invalid_utf8_is_replaced_and_a_character_split_across_reads_is_not() {
  let mut lines = LineSplitter::new();

  lines.push(b"bad \xff\xfe\ngood \xc3");
  assert_eq!(lines.next_line().as_deref(), Some("bad \u{fffd}\u{fffd}"));
  assert_eq!(lines.next_line(), None);
  lines.push(b"\xa9\n");
  assert_eq!(lines.next_line().as_deref(), Some("good é"));
}

#[test]
fn the_unterminated_end_of_a_stream_is_a_line() {
  let mut lines = LineSplitter::new();

  lines.push(b"one\ntwo");

  assert_eq!(lines.next_line().as_deref(), Some("one"));
  assert_eq!(lines.finish().as_deref(), Some("two"));
  assert_eq!(lines.finish(), None);
}
