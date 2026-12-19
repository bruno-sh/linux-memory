#![cfg(target_os = "linux")]
#![doc = include_str!("../README.md")]

mod errors;
mod process;

pub use errors::LibraryError;
pub use process::Process;
