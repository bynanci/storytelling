// SPDX-License-Identifier: MIT
//! Independent example: caller-owned I/O, facade-only domain imports.
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use storytelling_engine::consumer_v1::{self, NarrativeVideoCoverageResultV1};

fn read_coverage_bytes(reader: impl Read) -> io::Result<Vec<u8>> {
    // ADR 0013. Give the facade one extra byte so it can reject an oversized
    // document even when the prefix alone would have been valid JSON.
    const MAX_COVERAGE_BYTES: u64 = 1_048_576;
    let mut bytes = Vec::new();
    reader
        .take(MAX_COVERAGE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn read_coverage_file(path: &Path) -> io::Result<Vec<u8>> {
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
    read_coverage_bytes(file)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: storytelling-consumer-v1-example COVERAGE.json")?;
    let bytes = read_coverage_file(Path::new(&path))?;
    let result: NarrativeVideoCoverageResultV1 = consumer_v1::video_coverage(&bytes)?;
    let mut stdout = std::io::stdout().lock();
    serde_json::to_writer(&mut stdout, &result)?;
    writeln!(stdout)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const V1_LIMIT: usize = 1_048_576;

    #[test]
    fn oversize_read_stops_after_one_extra_byte_and_preserves_error_order() {
        let input = vec![0xff; V1_LIMIT + 64];
        let mut reader = Cursor::new(&input);
        let bytes = read_coverage_bytes(&mut reader).unwrap();
        assert_eq!(reader.position(), (V1_LIMIT + 1) as u64);
        assert_eq!(bytes, input[..=V1_LIMIT]);
        let error = consumer_v1::video_coverage(&bytes).unwrap_err();
        assert_eq!(error.code(), "input.too_large");
        assert_eq!(error.path(), None);
    }

    #[test]
    fn exact_limit_preserves_unresolved_coverage_and_whitespace() {
        let mut input = include_bytes!(
            "../../../tests/fixtures/narrative-video-coverage-v1/valid-unresolved.json"
        )
        .to_vec();
        input.resize(V1_LIMIT, b' ');
        let bytes = read_coverage_bytes(input.as_slice()).unwrap();
        assert_eq!(bytes, input);
        let result = consumer_v1::video_coverage(&bytes).unwrap();
        assert!(!result.ready_for_planning);
        assert_eq!(
            result.diagnostics[0].code,
            "video_coverage.unresolved_required"
        );
        input.push(b' ');
        let bytes = read_coverage_bytes(input.as_slice()).unwrap();
        let error = consumer_v1::video_coverage(&bytes).unwrap_err();
        assert_eq!(error.code(), "input.too_large");
    }

    #[test]
    fn rejects_directory_as_nonregular_input() {
        let error = read_coverage_file(std::path::Path::new(".")).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    }
}
