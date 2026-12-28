// SPDX-License-Identifier: MIT
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

pub(super) const DOCUMENT_LIMIT: u64 = 1_048_576;

pub(super) fn read_bytes(reader: impl Read, limit: u64) -> io::Result<Vec<u8>> {
    // ADR 0013. Give the facade one extra byte so it can reject an oversized
    // document even when the prefix alone would have been valid JSON.
    let mut bytes = Vec::new();
    reader.take(limit + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

pub(super) fn read_file(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    // Check before opening a static FIFO, then check the actual handle too.
    // This does not prevent concurrent path replacement.
    let invalid_file = || io::Error::new(io::ErrorKind::InvalidInput, "expected a regular file");
    if !fs::metadata(path)?.is_file() {
        return Err(invalid_file());
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(invalid_file());
    }
    read_bytes(file, limit)
}
