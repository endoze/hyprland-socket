//! The convenience methods every client has, one per query and command.
//!
//! Each is written once, with its documentation, and [`client_methods`] gives
//! it to every client. The few methods that are written out per client are
//! those with a generic argument, an example or a stream.

/// Defines methods on every client that is built. A body is the request to
/// send, and may use `?`. The return type is what the reply decodes to, which
/// the method wraps in a [`Result`](crate::Result).
macro_rules! client_methods {
  ($(
    $(#[$attribute:meta])*
    fn $name:ident($($argument:ident: $type:ty),* $(,)?) -> $reply:ty $request:block
  )+) => {
    #[cfg(feature = "blocking")]
    impl crate::Socket {
      $(
        $(#[$attribute])*
        pub fn $name(&self, $($argument: $type),*) -> crate::Result<$reply> {
          self.send(&$request)
        }
      )+
    }

    #[cfg(feature = "tokio")]
    impl crate::AsyncSocket {
      $(
        $(#[$attribute])*
        pub async fn $name(&self, $($argument: $type),*) -> crate::Result<$reply> {
          self.send(&$request).await
        }
      )+
    }
  };
}

mod commands;
mod queries;
