use std::fs::OpenOptions;
use std::path::Path;
use std::sync::Mutex;

use file_rotate::compression::Compression;
use file_rotate::suffix::AppendCount;
use file_rotate::{ContentLimit, FileRotate};
use tracing::level_filters::LevelFilter;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt::time::ChronoLocal;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Layer, Registry};

use crate::error::Error;
use crate::logging::log_target;
use crate::settings::Config;

const MAX_LOG_FILE_SIZE: usize = 10 * 1024 * 1024;
const BACKUP_COUNT: usize = 5;
const TIME_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

// The number of files is only known at runtime, hence boxed layers.
type BoxedLayer = Box<dyn Layer<Registry> + Send + Sync>;

struct LogFile {
    file_name: String,
    targets: Targets,
}

/// Installs the global subscriber writing one rotating file per log area.
///
/// Files live in [`Config::log_directory`]; nothing is written to stderr.
///
/// # Errors
///
/// Fails when the directory or a file cannot be created, or when a subscriber is already set.
pub fn init_logging(config: &Config) -> Result<(), Error> {
    let directory = config.log_directory();
    std::fs::create_dir_all(&directory).map_err(|source| Error::Io {
        path: directory.clone(),
        source,
    })?;

    let layers = log_files(config.level_filter())
        .into_iter()
        .map(|file| file_layer(&directory, file))
        .collect::<Result<Vec<_>, _>>()?;

    tracing_subscriber::registry().with(layers).try_init()?;
    Ok(())
}

fn log_files(general_level: LevelFilter) -> Vec<LogFile> {
    let mut files = vec![
        LogFile {
            file_name: "gamebot.log".to_owned(),
            targets: Targets::new().with_target("gamebot", general_level),
        },
        LogFile {
            file_name: "discord.log".to_owned(),
            targets: Targets::new()
                .with_target("serenity", LevelFilter::INFO)
                .with_target("serenity::http", LevelFilter::OFF)
                .with_target("poise", LevelFilter::INFO),
        },
        LogFile {
            file_name: "discord.http.log".to_owned(),
            targets: Targets::new().with_target("serenity::http", LevelFilter::INFO),
        },
    ];
    files.extend(
        [
            (log_target::COMMANDS, LevelFilter::INFO),
            (log_target::ADMINS, LevelFilter::INFO),
            (log_target::POLLS, LevelFilter::DEBUG),
            (log_target::ADD_GAMES, LevelFilter::DEBUG),
            (log_target::AUTO_REFRESH, LevelFilter::DEBUG),
            (log_target::SCHEDULE_POLL, LevelFilter::DEBUG),
            (log_target::VOTERS_ENGINE, LevelFilter::DEBUG),
            (log_target::COMPUTE_VOTES, LevelFilter::INFO),
            (log_target::CLEAN_POLLS, LevelFilter::INFO),
        ]
        .into_iter()
        .map(|(target, level)| LogFile {
            file_name: format!("{target}.log"),
            targets: Targets::new().with_target(target, level),
        }),
    );
    files
}

fn file_layer(directory: &Path, file: LogFile) -> Result<BoxedLayer, Error> {
    let path = directory.join(&file.file_name);
    // FileRotate panics when it cannot open its file, so check access beforehand.
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|source| Error::Io {
            path: path.clone(),
            source,
        })?;
    let writer = FileRotate::new(
        &path,
        AppendCount::new(BACKUP_COUNT),
        ContentLimit::Bytes(MAX_LOG_FILE_SIZE),
        Compression::None,
        #[cfg(unix)]
        None,
    );
    Ok(tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_target(false)
        .with_timer(ChronoLocal::new(TIME_FORMAT.to_owned()))
        .with_writer(Mutex::new(writer))
        .with_filter(file.targets)
        .boxed())
}
