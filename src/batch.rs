//! Batches: several requests sent as one, whose replies come back together.

use crate::{Error, Request, Result};

/// Marks a request as a batch.
const TOKEN: &str = "[[BATCH]]";

/// What Hyprland puts between two replies.
const DELIMITER: &str = "\n\n\n";

/// Several requests sent as one, so that nothing else changes the instance
/// between them. Hyprland handles them in order.
///
/// The requests are a [`RequestList`]: a tuple when they differ in type, an
/// array or `Vec` when they don't. Each gets its own [`Result`], so one that
/// fails does not hide the others.
///
/// ```
/// use hyprland_socket::{Batch, Error, Request, command, query};
///
/// let batch = Batch::new((
///   query::Status,
///   command::SwitchXkbLayout::new("example-keyboard", "next")?,
/// ))?;
/// assert_eq!(
///   batch.encode(),
///   "[[BATCH]]j/status;switchxkblayout example-keyboard next"
/// );
///
/// let reply = "{\"configProvider\": \"lua\"}\n\n\ndevice not found";
/// let (status, switched) = batch.decode(reply)?;
/// assert_eq!(status?.config_provider, "lua");
/// assert!(matches!(switched, Err(Error::Rejected { .. })));
/// # Ok::<(), Error>(())
/// ```
///
/// # Limits
///
/// Hyprland separates replies with two blank lines and does not escape them
/// inside a reply. A reply that holds two blank lines itself, which only plain
/// text such as [`Repl`](crate::command::Repl) output can, leaves no
/// safe way to split the text. Decoding then fails with [`Error::Decode`],
/// which keeps the whole reply. By that time Hyprland has run every request.
///
/// Newlines around each reply and whitespace around each request are dropped.
/// Hyprland closes the connection on a request over 1 MiB, and may cut short
/// one that does not fit the socket's buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch<L> {
  requests: L,
}

impl<L: RequestList> Batch<L> {
  /// Batches `requests`. Fails with [`Error::InvalidRequest`] if one of them
  /// would spoil the replies to the others: another batch, a log that is
  /// followed, or `systeminfo` next to anything else.
  pub fn new(requests: L) -> Result<Self> {
    let texts = requests.encode_each();

    for text in &texts {
      if let Some(reason) = refusal(text, texts.len()) {
        return Err(Error::InvalidRequest {
          request: text.clone(),
          reason,
        });
      }
    }

    Ok(Self { requests })
  }
}

impl<L: RequestList> Request for Batch<L> {
  type Reply = L::Replies;

  fn encode(&self) -> String {
    let items: Vec<_> = self
      .requests
      .encode_each()
      .iter()
      .map(|text| escape(text))
      .collect();

    format!("{TOKEN}{}", items.join(";"))
  }

  /// Splits `reply` and decodes each part with its own request. Fails only
  /// when the parts cannot be matched to the requests.
  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    let expected = self.requests.encode_each().len();
    let parts: Vec<_> = match expected {
      0 => Vec::new(),
      1 => vec![reply],
      _ => reply.split(DELIMITER).collect(),
    };

    (parts.len() == expected)
      .then(|| parts.iter().map(|part| part.trim_matches('\n')))
      .and_then(|mut parts| self.requests.decode_each(&mut parts))
      .ok_or_else(|| Error::Decode {
        request: self.encode(),
        reply: reply.to_owned(),
        source: format!(
          "expected {expected} replies separated by two blank lines, found {}",
          parts.len()
        )
        .into(),
      })
  }
}

/// Requests that can be sent as one [`Batch`]. Implemented for tuples of up
/// to 12 requests of any types, and for arrays and `Vec`s of one type.
///
/// A list whose types are only known at run time can hold boxed requests that
/// share a reply type, or [`Raw`](crate::Raw) requests.
pub trait RequestList {
  /// Each request's result, in the same order and shape as the requests.
  type Replies;

  /// The text of each request, in order.
  fn encode_each(&self) -> Vec<String>;

  /// Decodes one reply per request, taken from `replies` in order. Returns
  /// `None` if there are too few.
  fn decode_each(&self, replies: &mut dyn Iterator<Item = &str>) -> Option<Self::Replies>;
}

impl<R: Request> RequestList for Vec<R> {
  type Replies = Vec<Result<R::Reply>>;

  fn encode_each(&self) -> Vec<String> {
    self.iter().map(Request::encode).collect()
  }

  fn decode_each(&self, replies: &mut dyn Iterator<Item = &str>) -> Option<Self::Replies> {
    self
      .iter()
      .map(|request| replies.next().map(|reply| request.decode(reply)))
      .collect()
  }
}

impl<R: Request, const N: usize> RequestList for [R; N] {
  type Replies = [Result<R::Reply>; N];

  fn encode_each(&self) -> Vec<String> {
    self.iter().map(Request::encode).collect()
  }

  fn decode_each(&self, replies: &mut dyn Iterator<Item = &str>) -> Option<Self::Replies> {
    self
      .iter()
      .map(|request| replies.next().map(|reply| request.decode(reply)))
      .collect::<Option<Vec<_>>>()?
      .try_into()
      .ok()
  }
}

/// Implements [`RequestList`] for one tuple size.
macro_rules! tuple_request_list {
  ($($request:ident $index:tt),+) => {
    impl<$($request: Request),+> RequestList for ($($request,)+) {
      type Replies = ($(Result<$request::Reply>,)+);

      fn encode_each(&self) -> Vec<String> {
        vec![$(self.$index.encode()),+]
      }

      fn decode_each(
        &self,
        replies: &mut dyn Iterator<Item = &str>,
      ) -> Option<Self::Replies> {
        Some(($(self.$index.decode(replies.next()?),)+))
      }
    }
  };
}

tuple_request_list!(A 0);
tuple_request_list!(A 0, B 1);
tuple_request_list!(A 0, B 1, C 2);
tuple_request_list!(A 0, B 1, C 2, D 3);
tuple_request_list!(A 0, B 1, C 2, D 3, E 4);
tuple_request_list!(A 0, B 1, C 2, D 3, E 4, F 5);
tuple_request_list!(A 0, B 1, C 2, D 3, E 4, F 5, G 6);
tuple_request_list!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);
tuple_request_list!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8);
tuple_request_list!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9);
tuple_request_list!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10);
tuple_request_list!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11);

/// Escapes what would end or alter an item of a batch.
fn escape(text: &str) -> String {
  text.replace('\\', r"\\").replace(';', r"\;")
}

/// Why the request `text` cannot be in a batch of `size` requests, or `None`
/// if it can.
fn refusal(text: &str, size: usize) -> Option<&'static str> {
  let text = text.trim();
  let (flags, name) = text
    .split_once('/')
    .filter(|(flags, _)| !flags.contains(' '))
    .unwrap_or(("", text));

  if text.starts_with(TOKEN) {
    Some("a batch cannot hold another batch")
  } else if name == "rollinglog" && flags.contains('f') {
    Some("following the log would replace every reply in the batch")
  } else if name == "systeminfo" && size > 1 {
    Some("its reply contains the text that separates replies in a batch")
  } else {
    None
  }
}
