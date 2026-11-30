use crate::InitError;
use conctr_config::LoggingConfig;
use std::{
    fs::{DirBuilder, File, OpenOptions},
    io,
};
use tracing_appender::non_blocking::{NonBlocking, NonBlockingBuilder, WorkerGuard};
use tracing_rolling_file::{RollingConditionBase, RollingFileAppenderBase};

pub(super) struct RollingGuard {
    // Flush and stop the worker before releasing the directory lock.
    _worker: WorkerGuard,
    _lock: File,
}

pub(super) fn open(settings: &LoggingConfig) -> Result<(NonBlocking, RollingGuard), InitError> {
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
    let (writer, worker) = NonBlockingBuilder::default().lossy(false).finish(appender);
    Ok((
        writer,
        RollingGuard {
            _worker: worker,
            _lock: lock,
        },
    ))
}
