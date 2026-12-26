// SPDX-License-Identifier: MIT
//! Independent example: caller-owned I/O, facade-only domain imports.
mod input;
use input::{DOCUMENT_LIMIT, read_file};
use std::io::Write;
use std::path::Path;
use storytelling_engine::consumer_v1::{self, NarrativeVideoCoverageResultV1};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: storytelling-consumer-v1-example COVERAGE.json")?;
    let bytes = read_file(Path::new(&path), DOCUMENT_LIMIT)?;
    let result: NarrativeVideoCoverageResultV1 = consumer_v1::video_coverage(&bytes)?;
    let mut stdout = std::io::stdout().lock();
    serde_json::to_writer(&mut stdout, &result)?;
    writeln!(stdout)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use input::read_bytes;
    use std::io::Cursor;

    const V1_LIMIT: usize = 1_048_576;

    #[test]
    fn oversize_read_stops_after_one_extra_byte_and_preserves_error_order() {
        let input = vec![0xff; V1_LIMIT + 64];
        let mut reader = Cursor::new(&input);
        let bytes = read_bytes(&mut reader, DOCUMENT_LIMIT).unwrap();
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
        let bytes = read_bytes(input.as_slice(), DOCUMENT_LIMIT).unwrap();
        assert_eq!(bytes, input);
        let result = consumer_v1::video_coverage(&bytes).unwrap();
        assert!(!result.ready_for_planning);
        assert_eq!(
            result.diagnostics[0].code,
            "video_coverage.unresolved_required"
        );
        input.push(b' ');
        let bytes = read_bytes(input.as_slice(), DOCUMENT_LIMIT).unwrap();
        let error = consumer_v1::video_coverage(&bytes).unwrap_err();
        assert_eq!(error.code(), "input.too_large");
    }

    #[test]
    fn rejects_directory_as_nonregular_input() {
        let error = read_file(Path::new("."), DOCUMENT_LIMIT).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    }
}
