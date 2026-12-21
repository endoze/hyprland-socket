//! The log through the pure core: the text each mode sends, and telling new
//! lines from the recent log that follow mode sends first.

use hyprland_socket::{LineSplitter, Request, log};

#[test]
fn the_recent_log_is_asked_for_and_kept_as_text() {
  let recent = "DEBUG ]: [example] one\nERR ]: [example] two\nand more";

  assert_eq!(log::RollingLog.encode(), "rollinglog");
  assert_eq!(log::RollingLog.decode(recent).unwrap(), recent);
  assert_eq!(log::RollingLog.decode("").unwrap(), "");
}

/// The lines that count as new when Hyprland sends `stream` and closes.
fn new_lines(stream: &[u8]) -> Vec<String> {
  let mut splitter = LineSplitter::new();
  let mut new_lines = log::NewLines::new();

  splitter.push(stream);

  std::iter::from_fn(|| splitter.next_line().or_else(|| splitter.finish()))
    .filter(|line| new_lines.is_new(line))
    .collect()
}

#[test]
fn following_skips_the_recent_log_and_the_line_that_ends_it() {
  assert_eq!(log::FOLLOW, "f/rollinglog");
  assert_eq!(
    new_lines(
      b"DEBUG ]: [example] old\nDEBUG ]: [example] last old\
        [LOG] Following log to socket: 57 started\n\
        [example] new\n[example] newer\n"
    ),
    ["[example] new", "[example] newer"]
  );
}

#[test]
fn following_an_empty_log_starts_with_the_first_new_line() {
  assert_eq!(
    new_lines(b"[LOG] Following log to socket: 57 started\n[example] new\n"),
    ["[example] new"]
  );
}

#[test]
fn old_lines_that_only_resemble_the_start_are_still_old() {
  assert_eq!(
    new_lines(
      b"[example] title: [LOG] Following log to socket: x started\n\
        [LOG] Following log to socket:  started\n\
        [LOG] Following log to socket: 5 started later\n\
        [LOG] Following log to socket: 57 started\n\
        [example] new\n"
    ),
    ["[example] new"]
  );
}

#[test]
fn a_new_line_that_looks_like_the_start_is_kept() {
  let start = "[LOG] Following log to socket: 57 started";

  assert_eq!(new_lines(format!("{start}\n{start}\n").as_bytes()), [start]);
}

#[test]
fn a_stream_that_ends_before_following_starts_has_no_new_lines() {
  assert_eq!(
    new_lines(b"DEBUG ]: [example] old\nDEBUG ]: [example] last old"),
    [""; 0]
  );
}
