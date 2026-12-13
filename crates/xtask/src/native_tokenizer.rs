//! Native raw-token inspection for development; PHPCS adaptation remains separate.
use crate::{Error, Result};
use serde_json::json;
use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

/// Dump raw native tokens without invoking PHP, reading INI or modifying the file.
///
/// Relative names use the workspace root. This development dump caps input at
/// 8 MiB and exposes original token bytes as hex, so callers should choose files
/// appropriate to display. It does not provide PHPCS token/diagnostic parity.
///
/// # Errors
/// Returns source read/size, raw lexing, JSON serialization or output errors. No partial
/// dump is printed when reading or lexing fails.
pub fn dump(root: &Path, name: &str) -> Result<()> {
    let file = root.join(name);
    let mut source = Vec::new();
    File::open(&file)
        .and_then(|file| file.take(8 * 1024 * 1024 + 1).read_to_end(&mut source))
        .map_err(|error| Error::Invalid(format!("cannot read {}: {error}", file.display())))?;
    if source.len() > 8 * 1024 * 1024 {
        return Err(Error::Invalid(
            "raw development dump exceeds the 8 MiB input limit".into(),
        ));
    }
    let stream = comb_tokenizer::lex(&source)
        .map_err(|error| Error::Invalid(format!("{}: {error}", file.display())))?;
    let tokens = stream.tokens().iter().enumerate().map(|(index, token)| {
        json!({
            "index": index,
            "raw_kind": format!("{:?}", token.kind),
            "start": token.span.start,
            "end": token.span.end,
            "content_hex": source[token.span.clone()].iter().map(|b| format!("{b:02x}")).collect::<String>()
        })
    }).collect::<Vec<_>>();
    let dump = json!({
        "phase": "native-raw-lexer",
        "kind_namespace": "mago-syntax-1.40.0",
        "phpcs_metadata_complete": false,
        "source_bytes": source.len(),
        "tokens": tokens
    });
    let mut output = io::stdout().lock();
    serde_json::to_writer_pretty(&mut output, &dump)?;
    output.write_all(b"\n")?;
    Ok(())
}
