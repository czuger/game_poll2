use crate::logging::log_target;

/// Records a command invocation in the commands log.
pub fn log_command_call(user_name: &str, user_id: u64, channel_id: u64, command: &str) {
    tracing::info!(
        target: log_target::COMMANDS,
        "User: {user_name} (ID: {user_id}) issued command: {command} in channel ID: {channel_id}"
    );
}
