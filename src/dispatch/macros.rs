//! Macros that define dispatchers and the fixed words they take.

/// The type a constructor or setter accepts for an argument of type `$type`.
/// Numbers and booleans are taken as they are, so that literals infer.
macro_rules! accepts {
  (bool) => { bool };
  (u8) => { u8 };
  (u32) => { u32 };
  (i32) => { i32 };
  (Duration) => { Duration };
  ($type:ident) => { impl Into<$type> };
}

/// Defines dispatchers, each written as the call it renders:
///
/// ```text
/// Name[positional: Type](required: Type) = "hl.dsp.function", fixed = value {
///   optional: Type,
/// }
/// ```
///
/// Each becomes a struct with a `new` taking the positional and required
/// arguments and a setter per optional one. Required, fixed and optional
/// arguments are fields of the call's table, under their own names.
macro_rules! dispatchers {
  ($(
    $(#[$meta:meta])*
    $name:ident
      $([$($positional:ident: $positional_type:ident),+])?
      $(($($required:ident: $required_type:ident),+))?
      = $function:literal $(, $fixed:ident = $value:literal)*
    {
      $($(#[$optional_meta:meta])* $optional:ident: $optional_type:ident,)*
    }
  )*) => {
    $(
      $(#[$meta])*
      #[doc = ""]
      #[doc = concat!("Renders `", $function, "`.")]
      #[derive(Debug, Clone, PartialEq, Eq)]
      pub struct $name {
        $($($positional: $positional_type,)+)?
        $($($required: $required_type,)+)?
        $($optional: Option<$optional_type>,)*
      }

      #[allow(clippy::new_without_default)]
      impl $name {
        /// Takes the arguments the dispatcher cannot do without. Any others
        /// are left to Hyprland's defaults until set.
        pub fn new(
          $($($positional: $crate::dispatch::macros::accepts!($positional_type),)+)?
          $($($required: $crate::dispatch::macros::accepts!($required_type),)+)?
        ) -> Self {
          Self {
            $($($positional: $positional.into(),)+)?
            $($($required: $required.into(),)+)?
            $($optional: None,)*
          }
        }

        $(
          $(#[$optional_meta])*
          #[must_use]
          pub fn $optional(
            mut self,
            $optional: $crate::dispatch::macros::accepts!($optional_type),
          ) -> Self {
            self.$optional = Some($optional.into());

            self
          }
        )*
      }

      impl From<$name> for $crate::dispatch::Dispatch {
        #[allow(unused_variables)]
        fn from(dispatcher: $name) -> Self {
          Self::call(
            $crate::dispatch::lua::Call::new($function)
              $($(.arg(&dispatcher.$positional))+)?
              $($(.field(stringify!($required), &dispatcher.$required))+)?
              $(.field(stringify!($fixed), &$value))*
              $(.optional(stringify!($optional), dispatcher.$optional.as_ref()))*
          )
        }
      }
    )*
  };
}

/// Defines an enum whose variants are each sent as a fixed Lua value.
macro_rules! words {
  (
    $(#[$meta:meta])*
    $name:ident { $($(#[$variant_meta:meta])* $variant:ident = $value:literal,)+ }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub enum $name {
      $($(#[$variant_meta])* $variant,)+
    }

    impl $crate::dispatch::lua::ToLua for $name {
      fn to_lua(&self) -> String {
        match self {
          $(Self::$variant => $crate::dispatch::lua::ToLua::to_lua(&$value),)+
        }
      }
    }
  };
}

pub(super) use {accepts, dispatchers, words};
