<!-- SPDX-License-Identifier: MIT -->
# Read-only coverage example · M4-R01

For the read-only rough cut report, see [Handoff scenarios](HANDOFF.md) · [繁體中文交接指南](HANDOFF.zh-TW.md).
The coverage example below remains the default binary.

From the repository root, run the standalone [Rust SDK](../../docs/SDK_CONSUMER_V1.md)
consumer against a synthetic regular file.

```sh
cargo run --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked -- tests/fixtures/narrative-video-coverage-v1/valid-unresolved.json
cargo test --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked
```

The second row stays unresolved. Expect exit 0, `video_coverage.unresolved_required`
and `ready_for_planning: false`. The example reads the declaration only.

The caller preserves the original bytes through the [V1 input limit](../../docs/adr/0013-read-only-consumer-facade-v1.md)
of 1,048,576 bytes. It reads at most one additional byte so that
`consumer_v1::video_coverage` can report `input.too_large` before JSON parsing,
even when the prefix is a valid document. The example checks the file type
before opening the path and again on the handle. These checks reject directories
and static FIFOs. They follow symlinks and cannot prevent concurrent path
replacement or guarantee a read deadline.

## Local regression evidence · 2026-12-12

On Linux with Rust 1.89.0, the original example at `e23b1c5` waited over one
second on an idle pipe supplied as `/dev/stdin`. After extracting the unbounded
reader for tests, it consumed 1,048,640 bytes where 1,048,577 were expected.
The directory test also failed with `IsADirectory` instead of `InvalidInput`.

The bounded reader passed all three tests in debug and release. The idle pipe
was rejected before EOF. Six synthetic regular-file comparisons preserved exit
status, stdout and stderr for the fixture, its exact-limit and one-byte-over
forms, oversized invalid bytes, malformed JSON and invalid UTF-8. No SDK
interface, transport, media or Host operation changed.

## 繁體中文

從儲存庫根目錄執行上方命令。第二個單元缺素材，程式會正常結束並保留
`ready_for_planning: false`。範例只讀取一般檔案中的宣告，最多讀取
1,048,577 位元組，讓 SDK 能辨識超過 1,048,576 位元組上限的輸入。
開檔前後都會檢查檔案類型，仍會跟隨符號連結，無法防止同時替換路徑。
本機測試使用合成資料，未檢查實體影片或剪輯器。
