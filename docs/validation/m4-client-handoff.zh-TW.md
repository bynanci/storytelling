<!-- SPDX-License-Identifier: MIT -->
# 重開審查包時保留原始提案

[English](m4-client-handoff.md) · [重跑方式](../../examples/typescript-consumer-v1/README.zh-TW.md#用-rust-工具重開審查包) · [測試](../../examples/typescript-consumer-v1/handoff.test.mjs) · [Rust 交接工具](../../examples/consumer-sdk-v1/HANDOFF.zh-TW.md)

M4-R02.2、M4-R02.6、M4-R03.2–4 · [#108](https://github.com/bynanci/storytelling/issues/108) · [#109](https://github.com/bynanci/storytelling/issues/109)

製作人把粗剪交給剪輯師時，雙方都需要知道舊審查是否適用。請把原提案回應、快照、情境和審查包保存在一起。先檢查舊包，再決定是否重做。

| 改了什麼 | 兩個工具要顯示的結果 | 建議處理 |
| --- | --- | --- |
| 無變更 | 審查仍適用，Rust 畫面和 Node 記錄的綁定、計畫與交付內容識別碼一致 | 檢視提案。結果相符不會授予操作權。 |
| 目標版本 | 審查已過期，只有 `context.target_revision` 改變 | 確定剪輯師選取的專案版本，對新目標重新審查。 |
| 提案末尾增加一個 LF | 審查已過期，只有 `artifact` 改變 | 先取回保存的完整原提案，再決定是否重審。 |
| 審查包內 OTIO 的一個字母改變 | 在 `$.otio` 回報 `story_review.artifact_digest_mismatch`，不能判為仍適用或過期 | 拒絕這份副本，重新取得原包。 |

[交接測試](../../examples/typescript-consumer-v1/handoff.test.mjs)會分別用有尾端 LF 的 1,573 位元組 CLI 提案，以及結尾為 `}` 的新 Node 提案檢查上表。測試原樣保存每組提案和審查包，使用 `storytelling-handoff --share --check` 開啟，並和 SDK 結果比對。只有介面測試檢查顯示文字，應用程式仍使用有型別的結果。暫存檔名包括中文和空格。結束時會比對目錄清單及檔案位元組，再清除本次測試的臨時目錄。

另一項測試同時檢視兩個不同專案。烘焙課仍缺 `oven` 和 `serve`，繁中分享畫面隱藏作者填寫的原因。市集短片在 15 秒內放入 `hands` 和 `bowl`，合計 13 秒，訪談因片長限制而未選用。這份提案不能解決烘焙課的補拍需求。

## 驗證範圍

程式基準為 [PR #173](https://github.com/bynanci/storytelling/pull/173) · [`12cf37f`](https://github.com/bynanci/storytelling/commit/12cf37fe9dd12e9d78499f9555b8e6821212273e)。[T01–T05 驗證](m4-02-transport.zh-TW.md)涵蓋已合併的套件與橋接程式。原提交通過 27 項檢查，合併後的 15 項（[CI 12/12](https://github.com/bynanci/storytelling/actions/runs/51977305632) · [SK-E06 3/3](https://github.com/bynanci/storytelling/actions/runs/51977305739)）也已通過。這些檢查早於本次新增的交接測試。[Rust 工具紀錄](m4-03-handoff.md)涵蓋獨立的交接工具。[既有六項 SDK 工作](../../.github/workflows/ci.yml)會在原有 TypeScript 測試後建置交接工具，並執行這份比對。本機對工作流程的初次檢查因缺少交接工具建置步驟而失敗。更新後確認新增兩步，若移除這兩步則工作流程和原本一致。程式行為與公開介面沒有改變。

最初將 SDK 回傳的審查包與[舊 CLI 輸出](m4-01-readonly-sdk/baseline-bundle.stdout)逐位元組比對時，最後一個位元組造成差異。舊輸出含有完整的 6,838 個審查包位元組，尾端另有一個 LF。測試會確認此差異，並直接將 SDK 原始輸出交給 Rust。選取的提案不會刪除換行。新增的兩項回歸測試首次執行均通過，沒有觀察到產品程式失敗。

在 Linux 和 Rust 1.89.0 上，Node 22.20.0 和 24.22.1 各通過兩項測試。這項檢查使用前述兩個 debug 執行檔。未使用真實媒體、真人試用、主機操作或授權。#109 的正式執行流程仍需另外驗收。移除兩個新增的 CI 步驟、測試及相關連結即可還原，沒有儲存格式變動。
