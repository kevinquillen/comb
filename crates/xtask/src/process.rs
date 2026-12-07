use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// Process provenance stored beside separate raw stdout and stderr captures.
///
/// `wall_ns` measures monotonic time from spawn through observed termination,
/// including polling delay. Argument and working-directory strings use lossy
/// display conversion; stdout and stderr files retain their original bytes.
#[derive(Debug, Serialize, Deserialize)]
pub struct Capture {
    pub argv: Vec<String>,
    pub cwd: Option<String>,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub wall_ns: u128,
}

/// Run a child with closed stdin and persist its output, status, and duration.
///
/// Output goes directly to files so full pipes cannot block the child. Existing
/// capture files are never overwritten. Nonzero exit codes are recorded as data;
/// interpreting them belongs to the caller. A timeout kills and reaps the direct
/// child; callers remain responsible for descendants or external containers.
///
/// # Errors
///
/// Returns an error if creating artifacts, spawning or supervising the child, or
/// writing metadata fails. Failed attempts may leave a partial capture directory.
pub fn capture(command: &mut Command, directory: &Path, timeout: Duration) -> io::Result<Capture> {
    fs::create_dir_all(directory)?;
    let stdout = File::options()
        .write(true)
        .create_new(true)
        .open(directory.join("stdout.bin"))?;
    let stderr = File::options()
        .write(true)
        .create_new(true)
        .open(directory.join("stderr.bin"))?;
    let argv = std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|value| value.to_string_lossy().into_owned())
        .collect();
    let cwd = command
        .get_current_dir()
        .map(|path| path.display().to_string());
    let started = Instant::now();
    let mut child = command
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .spawn()?;
    let mut timed_out = false;
    let status = loop {
        if started.elapsed() >= timeout {
            timed_out = true;
            match child.kill() {
                Ok(()) => (),
                Err(error) if error.kind() == io::ErrorKind::InvalidInput => (),
                Err(error) => return Err(error),
            }
            break child.wait()?;
        }
        if let Some(status) = child.try_wait()? {
            break status;
        }
        thread::sleep(Duration::from_millis(5).min(timeout.saturating_sub(started.elapsed())));
    };
    let result = Capture {
        argv,
        cwd,
        exit_code: status.code(),
        timed_out,
        wall_ns: started.elapsed().as_nanos(),
    };
    let mut metadata = File::options()
        .write(true)
        .create_new(true)
        .open(directory.join("process.json"))?;
    serde_json::to_writer_pretty(&mut metadata, &result)?;
    Ok(result)
}
