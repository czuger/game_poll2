//! Gamebot: a Discord bot polling association members about the games they will play.
#![warn(missing_docs)]

pub mod batch;
pub mod db;
pub mod discord;
pub mod error;
pub mod logging;
pub mod models;
pub mod repositories;
pub mod services;
pub mod settings;

pub use error::Error;
