<!-- SPDX-License-Identifier: MIT -->
# N10-06A · 精確影片區間輸入提案

[English](README.md) · 繁體中文 · [Issue #129](https://github.com/bynanci/storytelling/issues/129) · [ADR 0012 候選](../../adr/0012-draft-exact-video-range-input.md)

**狀態：draft-only G2 已接受；G3 實作與本機回歸完成，實作 head 59516f2 的自動化 G4 已通過；工程合併仍須目前 head 的審查與 CI。** 請求者於 2026-11-14 接受候選 `f148b6d1ad0883725c0dbe5fec601f6178f5dfdf`。[決定紀錄](../../validation/n10-06a-g2-decision.md)保留原回覆與範圍。本次 base main 為 `52dc6c315f7b3d20693f3c51e052509997ab791b`。命令／API 仍為選擇啟用的 draft 介面；穩定 SDK facade 由 #107 決定。[實際 RED／GREEN 與執行收據](../../validation/n10-06a-exact-input.md)已保留；實作 head 59516f2 的 [CI run #483](https://github.com/bynanci/storytelling/actions/runs/43538270184) 六項全過，後續 head 須重新檢查。[Gate 盤點](../../validation/n10-06a-gates.md)記錄既有能力與依賴。

## 作者任務與候選輸入

選取兩個目前版本的故事單元，用秒數或影格邊界將其中一個對應到宣告素材，另一個保留 unresolved。輔助層必須保留選取順序、精確的 `unit_id@revision`、缺素材原因及原始時間輸入。產生的宣告是否有效，由既有 V1 驗證器決定。

候選外層含 `draft_version: "n10-06a.1-draft"` 與保存既有 V1 欄位的 `coverage`。mapped 列的 `source_range` 使用以下其中一種封閉格式：

```json
{"unit":"seconds","start":"2.5","end":"4.5"}
```

```json
{"unit":"frames","start_frame":"75","end_frame":"135","fps":{"numerator":"30","denominator":"1"},"timing":"constant"}
```

兩個範例均須轉為秒數 `[5/2,9/2)`，以 canonical `numerator`／`denominator` 字串輸出。影格 IN 零起算，OUT 不包含。明確的固定影格 timing 是呼叫者宣告，沒有證明檔案時間戳；VFR、未知 timing 及 timecode／drop-frame 標籤必須拒絕影格模式。秒數採精確 ASCII 十進位字串，不使用浮點轉換。

預設回應提案會保留每個原始時間物件及輸入／輸出 JSONPath，並列出精確轉換、有效 V1 輸入與原 V1 結果。`--emit-v1` 預計只印出有效 V1 輸入；失敗不得輸出 coverage 文件。有效 unresolved 列仍可見，且 `ready_for_planning=false`。即使為 true，也只能標示 **「宣告可進入規劃」**，不能標示實體素材已驗證或可匯出。

## 目前可執行的 baseline

以下命令已存在，只讀明確指定的 JSON 輸入：

```sh
cargo run --quiet --locked -p storytelling-cli -- render-video-coverage \
  tests/fixtures/narrative-video-coverage-v1/valid-unresolved.json
cargo test --locked -p storytelling-cli --test video_coverage
```

既有預期行為見[已接受的 N-10 紀錄](../../validation/n10-video-coverage-cli.md)。本 PR 的實際結果須另留收據；範例命令不等於已執行證據。

## 實作命令與檢查計畫

G2 授權實作 `draft-video-coverage-input <FILE|-> [--emit-v1]`，由預設關閉的 `draft-video-input` feature 啟用。本分支已實作；以下命令可重播秒數範例與回歸，[實際 RED／GREEN 與本機驗證](../../validation/n10-06a-exact-input.md)另存。

```sh
cargo run --quiet --locked -p storytelling-cli --features draft-video-input -- \
  draft-video-coverage-input tests/fixtures/n10-06a-draft/seconds-unresolved.draft.json
cargo run --quiet --locked -p storytelling-cli --features draft-video-input -- \
  draft-video-coverage-input tests/fixtures/n10-06a-draft/frames-30-unresolved.draft.json
cargo run --quiet --locked -p storytelling-cli --features draft-video-input -- \
  draft-video-coverage-input tests/fixtures/n10-06a-draft/frames-ntsc-unresolved.draft.json --emit-v1
cargo test --locked -p storytelling-engine --features draft-video-input
cargo test --locked -p storytelling-cli --features draft-video-input
```

將 `--emit-v1` 成功輸出的位元組原樣交給 `render-video-coverage <FILE|->` 做最終驗證。V1 的 1,048,576 位元組上限包含空白與換行。若 JSON 恰好用完額度，工具會省略平常附加的行尾換行。讀取時請讀到檔案結尾（EOF），不要自行補換行。若 JSON 超過上限，工具只回傳 V1 錯誤 `input.too_large`。詳見 [CLI 邊界測試](../../../crates/storytelling-cli/tests/draft_video_input_limit.rs)。

| 計畫檢查 | 預先固定的驗收／失敗證據 |
| --- | --- |
| 精確秒數 | `2.5 → 5/2`、`0.1 → 1/10`、`0 → 0/1`；小數尾零可約分，不四捨五入。 |
| 精確影格 | `[75,135)` @ `30/1 → [5/2,9/2)`；邊界 `150` @ `30000/1001 → 1001/200`。 |
| 寬整數中間值 | 先約分再檢查最終 u64；涵蓋未約分分子／分母超過 u64 但結果可表達、`1/2^63` 的 63 位精確小數及真正溢位。 |
| 輔助層拒絕 | 負數、指數、NaN、地區格式、無效秒數／影格字串、無效／零 fps、VFR／未知／缺少 timing、重複鍵、未知 draft 欄位及 byte／depth 上限，回報候選 helper code 與安全路徑。 |
| V1 最終權威 | 空／反向／超出宣告片長的區間、過期引用、順序及缺 mapping，保留原 V1 錯誤與 first-error 順序；不夾限、不刪列。 |
| 唯讀重播 | 檔案與 stdin 重跑逐位元組一致；輸入及目錄 sentinel 不變；不讀媒體、不連網、不修改 Catalog 或專案。 |
| 相容性 | 既有七項 `video_coverage` CLI、Planner、Narrative、N-11、OTIO、M3/core 與 workspace 回歸維持通過。 |

[驗收向量](../../../tests/fixtures/n10-06a-draft/cases.json)是規格，不是觀察結果。實作者須先加入正常 CLI 入口測試，保存實際失敗輸出及 commit 作 RED，再實作並保存實際 GREEN。不得補造歷史失敗，也不能把計畫中的測試勾為通過。

行為實作後，執行 workspace debug／release tests、`cargo fmt --all -- --check`、Clippy `-D warnings`、rustdoc warnings denied 與 `python3 scripts/check_repo.py`。最終 PR head 的 Windows、Linux、macOS 與其餘必要 CI gate 都須通過；head 有變更就重取相關結果。

輸出有效 V1 並重播最終驗證器，不寫入檔案：

```sh
cargo run --quiet --locked -p storytelling-cli --features draft-video-input -- \
  draft-video-coverage-input tests/fixtures/n10-06a-draft/frames-30-unresolved.draft.json --emit-v1 | \
  cargo run --quiet --locked -p storytelling-cli -- render-video-coverage -
```

[秒數／30fps／NTSC 的實際 preview 收據](../../validation/n10-06a/fixture-replay.json)均符合預期 V1，並保留一個 unresolved 單元。請核對 `conversions[].original`、精確 `source_range`、輸入／輸出 JSONPath 與 `validation.diagnostics`。宣告就緒不提供實體檔案或宿主證據。

## 證據欄

| 證據 | 目前狀態 | 收據／決定 |
| --- | --- | --- |
| Draft-only G2 接受 | `accepted_for_A_G3` | [原回覆](../../validation/n10-06a-g2-decision.md)，候選 `f148b6d1ad0883725c0dbe5fec601f6178f5dfdf` |
| 新 helper CLI／engine RED | `observed` | [CLI RED commit 與原始輸出節錄](../../validation/n10-06a/red-green-receipts.json) |
| 新 helper CLI／engine GREEN | `passed` | CLI 12/12、math 8/8；[收據](../../validation/n10-06a-exact-input.md) |
| 實作回歸／最終 head CI | 本機檢查通過；hosted 另追蹤 | [Workspace 檢查](../../validation/n10-06a/workspace-checks.json)／[PR #130](https://github.com/bynanci/storytelling/pull/130) |
| 獨立作者輸入秒數／影格 | `not_observed` | null |
| 可信本機媒體綁定／probe | `not_verified` | null |
| Host readback／執行授權 | `blocked` | null |
| G5 發布決定 | `not_requested` | null |

機器檢查、媒體觀察、作者操作、Host readback、維護者接受與 Release 各須獨立日期及來源／收據。合成 fixture 不提供真人成果。私人路徑、媒體及敏感證據留在公開 repository 之外。

## 維護者決定與後續

請求者於本次對話接受精確候選 `f148b6d1ad0883725c0dbe5fec601f6178f5dfdf`：

> 接受此 G2 候選，授權 A 的 RED／GREEN 實作，保留 Draft（建議）

[決定紀錄](../../validation/n10-06a-g2-decision.md)授權依 ADR 0012 已審閱的文法、API、輸出及診斷進行聚焦 A 實作；紀錄未推定簽署身分或獨立審查。已接受候選若有實質變更，須修訂 G2 決定。[後續授權](../../validation/n10-06a-g2-decision.md#later-continuation-verified-engineering-merge-authorization)允許完成且驗證的工程 PR 於目前 head 通過審查與 CI 後合併；獨立作者、媒體、宿主及 G5 成果仍須各自證據。

B 的逐列預檢／advisory UX 接續已接受且驗證的 A；未來 SDK／UI 遵循 #107–#109。C 須獨立的本機檔案契約、威脅模型與隱私 G2。#103／PR #117 及 #104–#106 未完成前，D 維持 dry-run 清單。任何隱藏 V1 首個錯誤、靜默夾限、補造缺素材、把 metadata 當內容證明、允許自我核准或自動重試 unknown 的方案，都須縮小或停止。回退時移除 helper／feature；既有 V1 流程仍可使用。
