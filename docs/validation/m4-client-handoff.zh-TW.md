<!-- SPDX-License-Identifier: MIT -->
# 重開審查包時保留原始提案

[English](m4-client-handoff.md) · [重跑方式](../../examples/typescript-consumer-v1/README.zh-TW.md#用-rust-工具重開審查包) · [測試](../../examples/typescript-consumer-v1/handoff.test.mjs) · [Rust 交接工具](../../examples/consumer-sdk-v1/HANDOFF.zh-TW.md)

M4-R02.2、M4-R02.6、M4-R03.2–4 · [#108](https://github.com/bynanci/storytelling/issues/108) · [#109](https://github.com/bynanci/storytelling/issues/109)

製作人把粗剪交給剪輯師時，雙方都需要知道舊審查是否適用。請把原提案回應、快照、情境和審查包保存在一起。先檢查舊包，再決定是否重做。

| 改了什麼 | 兩個工具要顯示的結果 | 建議處理 |
| --- | --- | --- |
| 無變更 | 審查仍適用，Rust 畫面和 Node 記錄的綁定、計畫與交付內容識別碼一致 | 檢視提案。結果相符不會授予操作權。 |
| 目標版本 | 審查已過期，只有 `context.target_revision` 改變 | 確定剪輯師選取的專案版本，對新目標重新審查。 |
| 軟體版本號相同，建置摘要不同 | 審查已過期，只有 `context.host.binary_sha256` 改變 | 私下比對兩台電腦的建置識別碼。 |
| 提案末尾增加一個 LF | 審查已過期，只有 `artifact` 改變 | 先取回保存的完整原提案，再決定是否重審。 |
| 審查包內 OTIO 的一個字母改變 | 在 `$.otio` 回報 `story_review.artifact_digest_mismatch`，不能判為仍適用或過期 | 拒絕這份副本，重新取得原包。 |

[交接測試](../../examples/typescript-consumer-v1/handoff.test.mjs)會分別用有尾端 LF 的 1,573 位元組 CLI 提案，以及結尾為 `}` 的新 Node 提案檢查上表。測試原樣保存每組提案和審查包，使用 `storytelling-handoff --share --check` 開啟，並和 SDK 結果比對。只有介面測試檢查顯示文字，應用程式仍使用有型別的結果。暫存檔名包括中文和空格。結束時會比對目錄清單及檔案位元組，再清除本次測試的臨時目錄。

另一項測試同時檢視兩個不同專案。烘焙課仍缺 `oven` 和 `serve`，繁中分享畫面隱藏作者填寫的原因。市集短片在 15 秒內放入 `hands` 和 `bowl`，合計 13 秒，訪談因片長限制而未選用。這份提案不能解決烘焙課的補拍需求。

## 換機檢查

另一台電腦的剪輯軟體名稱、版本和設定檔都可能相同，實際建置卻不同。[合成範例](../../examples/consumer-sdk-v1/scenarios/other-build.json)只更改聲明的程式摘要。Node 會用這份設定分別重查兩種提案。[Rust 測試](../../examples/consumer-sdk-v1/tests/handoff.rs)涵蓋建立審查、開啟既有審查包、兩種語言、主機識別碼、版本、設定檔和功能清單變更。目標版本也有變更時，請先核對目標。缺少必要功能時，保留 `review.context_missing_capability` 及欄位位置，不顯示審查狀態或綁定值。

基準為 [`2d7a925`](https://github.com/bynanci/storytelling/commit/2d7a925b19f7ad09f73d360b746db3e5d6d64d31)。執行 `cargo test --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --test handoff` 和頁首的 Node 測試。在 [`dc2638a`](https://github.com/bynanci/storytelling/actions/runs/52218061316/job/161477234970)，Linux 有 34 項通過，新增兩項都只得到籠統提示而失敗。保留原測試，在 `9e89a14` 上 [Linux 36 項](https://github.com/bynanci/storytelling/actions/runs/52218291251/job/161478111222)和 [Windows 35 項](https://github.com/bynanci/storytelling/actions/runs/52218291251/job/161478110818)都通過。後續兩個工具的比對結果記在 PR。

提示只採用 SDK 的變更欄位和錯誤碼。工具不顯示使用者提供的程式摘要，不檢查已安裝的程式，也不能執行剪輯。[實機驗收](m3-07-filmcraft/README.zh-TW.md)仍須另做。如需還原，一併撤回提示、範例、測試和指南的變更。

## 收到不同版本的檔案時

製作人送來有效的 V1 審查包和較新的快照。請保留兩份原檔，向對方索取相容的匯出檔。自行修改版本號無法轉換文件。若提案或規劃要求稽核的聲明有誤，重新建立審查前先核對原始匯出檔與版本。無效的輸入無法判斷審查是否仍適用。若輸入版本受支援，但目標已改變，仍會正常顯示審查過期。

[跨工具測試](../../examples/typescript-consumer-v1/handoff.test.mjs)在十二份合成副本中各改一個位元組。Node 必須回傳領域錯誤且不附成功值。Rust 分享報告必須停用執行、回傳結束碼 1、提供一項處理建議，並顯示相同的錯誤代碼與欄位位置，不顯示本機檔名。下表沿用 SDK 的欄位起點。

| 修改版本的欄位 | 錯誤代碼 | 欄位位置 |
| --- | --- | --- |
| 故事文件、修訂紀錄 | `narrative.unsupported_version` | `$.schema_version` |
| 素材對應 | `video_coverage.unsupported_version` | `$.schema_version` |
| 素材對應中的故事文件 | `narrative.unsupported_version` | `$.narrative_document.schema_version` |
| 規劃請求 | `planner.unsupported_version` | `$.schema_version` |
| 請求中的規劃要求 | `brief.unsupported_version` | `$.brief.schema_version` |
| 既有審查記錄、審查情境 | `review.unsupported_version` | `$.schema_version` |
| 提案的規劃結果、規劃要求稽核 | `story_review.invalid_proposal_claims` | `$.planning` |
| 提案內的計畫 | `plan.unsupported_version` | `$.schema_version` |
| OpenFilm 快照 | `import.unsupported_version` | `$.schemaVersion` |

五種有變動的審查輸入都測試建立和重開兩條路徑。只有重開時要提供既有審查記錄。測試會確認回到原始輸入後，原審查仍然適用，並比對每份檔案的位元組。另一個 Rust 測試修改 V1 提案的執行聲明。由於同一個聲明錯誤有多種可能成因，工具提示同時核對版本與聲明。Schema 和 SDK 的錯誤代碼均未變更。

### 測試證據與 Windows 結束碼

[先加入測試的版本](https://github.com/bynanci/storytelling/commit/7f7f5f40edb456cd63f6e9b019c653ba432efd65)只提示檢查輸入。[Linux](https://github.com/bynanci/storytelling/actions/runs/52089706466/job/161065497023) 有 27 項通過、1 項失敗。[Windows](https://github.com/bynanci/storytelling/actions/runs/52089706466/job/161065496726) 有 26 項通過，同一項失敗，但同一個 PowerShell 步驟接著執行的示範成功，整個工作顯示通過。將原本兩個命令分成[兩個步驟](../../.github/workflows/ci.yml)後，[測試失敗會在示範前中止工作](https://github.com/bynanci/storytelling/actions/runs/52090175560/job/161066926944)。修正後的執行結果另記於 PR。

本次驗證 [#109](https://github.com/bynanci/storytelling/issues/109) 的開發版本。[#113](https://github.com/bynanci/storytelling/issues/113) 仍需在 beta 後用候選版本重跑，補齊安裝、移轉與回復證據，並另做發布決議。

## 驗證範圍

程式基準為 [PR #173](https://github.com/bynanci/storytelling/pull/173) · [`12cf37f`](https://github.com/bynanci/storytelling/commit/12cf37fe9dd12e9d78499f9555b8e6821212273e)。[T01–T05 驗證](m4-02-transport.zh-TW.md)涵蓋已合併的套件與橋接程式。原提交通過 27 項檢查，合併後的 15 項（[CI 12/12](https://github.com/bynanci/storytelling/actions/runs/51977305632) · [SK-E06 3/3](https://github.com/bynanci/storytelling/actions/runs/51977305739)）也已通過。這些檢查早於本次新增的交接測試。[Rust 工具紀錄](m4-03-handoff.md)涵蓋獨立的交接工具。[既有六項 SDK 工作](../../.github/workflows/ci.yml)會在原有 TypeScript 測試後建置交接工具，並執行這份比對。本機對工作流程的初次檢查因缺少交接工具建置步驟而失敗。更新後確認新增兩步，若移除這兩步則工作流程和原本一致。程式行為與公開介面沒有改變。

最初將 SDK 回傳的審查包與[舊 CLI 輸出](m4-01-readonly-sdk/baseline-bundle.stdout)逐位元組比對時，最後一個位元組造成差異。舊輸出含有完整的 6,838 個審查包位元組，尾端另有一個 LF。測試會確認此差異，並直接將 SDK 原始輸出交給 Rust。選取的提案不會刪除換行。新增的兩項回歸測試首次執行均通過，沒有觀察到產品程式失敗。

在 Linux 和 Rust 1.89.0 上，Node 22.20.0 和 24.22.1 各通過兩項測試。這項檢查使用前述兩個 debug 執行檔。未使用真實媒體、真人試用、主機操作或授權。#109 的正式執行流程仍需另外驗收。移除兩個新增的 CI 步驟、測試及相關連結即可還原，沒有儲存格式變動。
