//! Queries: requests whose reply is data about the instance.
//!
//! Some share a name with the reply they decode to: [`query::Devices`](Devices)
//! is the question and [`crate::Devices`] the answer.

use crate::request::{Request, decode_json};
use crate::{Result, reply};

/// Every workspace (`j/workspaces`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Workspaces;

impl Request for Workspaces {
  type Reply = Vec<reply::Workspace>;

  fn encode(&self) -> String {
    "j/workspaces".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    decode_json(self, reply)
  }
}

/// The focused workspace (`j/activeworkspace`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveWorkspace;

impl Request for ActiveWorkspace {
  type Reply = reply::Workspace;

  fn encode(&self) -> String {
    "j/activeworkspace".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    decode_json(self, reply)
  }
}

/// The enabled monitors (`j/monitors`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Monitors;

impl Request for Monitors {
  type Reply = Vec<reply::Monitor>;

  fn encode(&self) -> String {
    "j/monitors".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    decode_json(self, reply)
  }
}

/// Every mapped window (`j/clients`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clients;

impl Request for Clients {
  type Reply = Vec<reply::Client>;

  fn encode(&self) -> String {
    "j/clients".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    decode_json(self, reply)
  }
}

/// The input devices (`j/devices`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Devices;

impl Request for Devices {
  type Reply = reply::Devices;

  fn encode(&self) -> String {
    "j/devices".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    decode_json(self, reply)
  }
}

/// The compositor's status (`j/status`). Hyprland before 0.57 does not know
/// this request, so its reply fails to decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status;

impl Request for Status {
  type Reply = reply::Status;

  fn encode(&self) -> String {
    "j/status".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    decode_json(self, reply)
  }
}
