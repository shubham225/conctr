use crate::InitError;
use conctr_config::LoggingConfig;
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    io,
    path::Path,
};
use tracing_appender::non_blocking::{NonBlocking, NonBlockingBuilder, WorkerGuard};
use tracing_rolling_file::{RollingConditionBase, RollingFileAppenderBase};

struct LockedWriter {
    appender: RollingFileAppenderBase,
    // Keep the lock through the worker's final flush, even if shutdown times out.
    _lock: File,
}

impl io::Write for LockedWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.appender.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.appender.flush()
    }
}

pub(super) fn open(settings: &LoggingConfig) -> Result<(NonBlocking, WorkerGuard), InitError> {
    let directory = &settings.directory;
    let path = directory.join("conctr.log");
    let filename = path
        .to_str()
        .ok_or(InitError::FileOutput(io::ErrorKind::InvalidInput))?;
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    let file_error = |error: io::Error| InitError::FileOutput(error.kind());
    builder.create(directory).map_err(file_error)?;

    // Rotation renames several files. Keep one writer per directory across
    // launcher processes, including when DX launches a server and a client.
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.join(".conctr.log.lock"))
        .map_err(file_error)?;
    lock.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => InitError::FileInUse,
        std::fs::TryLockError::Error(error) => file_error(error),
    })?;

    let appender = RollingFileAppenderBase::new(
        filename,
        RollingConditionBase::new().max_size(settings.max_file_size_bytes),
        settings.max_archives,
    )
    .map_err(file_error)?;
    prune_archives(directory, settings.max_archives).map_err(file_error)?;
    Ok(NonBlockingBuilder::default()
        .lossy(false)
        .finish(LockedWriter {
            appender,
            _lock: lock,
        }))
}

// The rolling appender only visits archive numbers within its current limit.
fn prune_archives(directory: &Path, max_archives: usize) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let filename = entry.file_name();
        let Some(suffix) = filename
            .to_str()
            .and_then(|name| name.strip_prefix("conctr.log."))
        else {
            continue;
        };
        if suffix.starts_with('0') || !suffix.bytes().all(|byte| byte.is_ascii_digit()) {
            continue;
        }
        if suffix
            .parse::<usize>()
            .is_ok_and(|index| index > max_archives)
            && entry.file_type()?.is_file()
        {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
