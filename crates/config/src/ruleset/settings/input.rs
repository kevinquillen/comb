use super::Settings;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use std::io::{self, BufRead, BufReader, Read};
use std::os::fd::AsFd;

/// Failed stdin capture, preserving the original settings on error.
#[derive(Debug)]
pub enum StdinError {
    /// A readiness or read operation failed.
    Io(io::Error),
    /// Captured bytes exceed the explicit 8 MiB input bound.
    Limit,
}
impl std::fmt::Display for StdinError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "cannot capture stdin: {error}"),
            Self::Limit => f.write_str("stdin content exceeds the 8 MiB input limit"),
        }
    }
}
impl std::error::Error for StdinError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Limit => None,
        }
    }
}
impl Settings {
    /// Capture a caller-selected nonterminal Unix stream before XML batches.
    ///
    /// Read line-oriented bytes after waits of at most 200 ms for readiness.
    /// Buffered lines do not require another descriptor wait. EOF or a readiness
    /// timeout ends capture. This mirrors the constructor's timeout between reads,
    /// not a deadline for a line: a writer that starts a line can block until its
    /// newline or EOF. The reader is owned and closed on return.
    ///
    /// If PHP trim's byte set leaves meaningful data, set stdin and preserve all
    /// captured bytes, including surrounding whitespace, NUL and invalid UTF-8.
    /// Otherwise retain the existing request/content state, including an explicit
    /// dash request with no content. Earlier files remain; later paths are skipped.
    ///
    /// The caller selects this path only when nonterminal stdin is available and
    /// Config construction reaches its input phase. Terminal detection, explicit
    /// terminal reads, unavailable stdin, Windows constructor bypass and Runner's
    /// later blocking read are outside this Unix nonterminal boundary. No process
    /// global stdin or terminal state is touched, and no source is analyzed.
    ///
    /// # Errors
    ///
    /// Returns I/O or resource-limit errors without modifying the receiver.
    pub fn read_nonterminal_stdin<R: Read + AsFd>(&self, input: R) -> Result<Self, StdinError> {
        const LIMIT: usize = 8 * 1024 * 1024;
        let mut input = BufReader::new(input);
        let mut bytes = Vec::new();
        loop {
            if input.buffer().is_empty() {
                let mut fds = [PollFd::new(input.get_ref(), PollFlags::IN)];
                let ready = poll(
                    &mut fds,
                    Some(&Timespec {
                        tv_sec: 0,
                        tv_nsec: 200_000_000,
                    }),
                )
                .map_err(|error| StdinError::Io(error.into()))?;
                if ready == 0 {
                    break;
                }
                if fds[0].revents().contains(PollFlags::NVAL) {
                    return Err(StdinError::Io(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "invalid stdin descriptor",
                    )));
                }
            }
            let remaining = LIMIT - bytes.len();
            let count = input
                .by_ref()
                .take((remaining + 1) as u64)
                .read_until(b'\n', &mut bytes)
                .map_err(StdinError::Io)?;
            if bytes.len() > LIMIT {
                return Err(StdinError::Limit);
            }
            if count == 0 {
                break;
            }
        }
        if super::super::values::trimmed(&bytes).is_empty() {
            return Ok(self.clone());
        }
        let mut next = self.clone();
        next.stdin = true;
        next.stdin_content = Some(bytes);
        next.protected.insert("stdin");
        next.protected.insert("stdinContent");
        Ok(next)
    }
}
