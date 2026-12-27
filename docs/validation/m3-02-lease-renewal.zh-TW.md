<!-- SPDX-License-Identifier: MIT -->
# M3-JL03／JL06 · 續約不得提早交出執行權

[English](m3-02-lease-renewal.md) · [日誌契約](../migration/M3-02-OPERATION-JOURNAL.md) · [回歸測試](../../crates/storytelling-journal/tests/journal.rs) · [復原程序 #105](m3-06-recovery/README.zh-TW.md)

執行程序 A 已寫下送出標記，仍在等匯入結果。A 延長租約後，一筆較短或較早送出的續約才進入資料庫。若日誌直接覆蓋到期時間，程序 B 就可能提前接手，將仍在等候的操作轉成結果不明。這次測試只用暫存 SQLite，沒有呼叫剪輯器。

## 預期行為

| 條件 | 觀察 |
| --- | --- |
| A 在 101 毫秒取得 1,000 毫秒租約，在 200 續約 1,000 毫秒 | 到期時間由 1,101 延至 1,200 毫秒。 |
| A 在 300 續約 10 毫秒，再重開資料庫 | B 在 1,199 仍收到 `AlreadyClaimed`。原操作仍為 `Dispatching`，歷史未增加。 |
| 另一連線較晚送進時間戳記為 150 的續約，或期限恰為 1,200 | 期限均保持 1,200。於 1,199 再續約 100 毫秒可延至 1,299。 |
| 未再延長的另一案例到達 1,200 | A 的租約已過期。B 接手後進入第二個持有期，第一筆操作為 `OutcomeUnknown`。A 無法續約，B 無法再次送出。 |
| 時長為零、到期時間溢位，或已回讀確認套用 | 仍分別拒絕無效輸入或已終止的操作。 |

先檢查輸入、意圖、持有人、持有期、期限和狀態，再於同一筆即時寫入交易中，僅在新期限更晚時更新資料列。相同或更早的有效要求會成功，但不改動資料列。資料庫架構與事件格式維持 V1。

## 重現與證據

執行 `cargo test --locked -p storytelling-journal --test journal`。兩版使用同一份測試。

- 修正前 [`c6256bc`](https://github.com/bynanci/storytelling/commit/c6256bc96a5a7b62bb952be988333501677167fd) · [Linux](https://github.com/bynanci/storytelling/actions/runs/52096753789/job/161088079146) · [Windows](https://github.com/bynanci/storytelling/actions/runs/52096753789/job/161088079275)。30 項通過、2 項失敗。B 提早取得持有期 2，另一連線讀到 1,150 而非預期的 1,200。
- 修正後 [`2e974c2`](https://github.com/bynanci/storytelling/commit/2e974c2a50b1c523d8883bdf780e13f00bcf39b8) · [Linux](https://github.com/bynanci/storytelling/actions/runs/52096986932/job/161088895844) · [Windows](https://github.com/bynanci/storytelling/actions/runs/52096986932/job/161088895987) · [Linux release](https://github.com/bynanci/storytelling/actions/runs/52096986932/job/161088895878)。32 項通過，無失敗或略過。

時鐘由呼叫端提供。租約到期不代表主機已停止。結果不明時請停止重送，按復原程序保留證據。正式執行與主機回讀仍由 #103 至 #105 追蹤。
