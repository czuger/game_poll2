//! Per-area rotating log files.

mod command_logger;
mod init_logging;
pub mod log_target;

pub use command_logger::log_command_call;
pub use init_logging::init_logging;
