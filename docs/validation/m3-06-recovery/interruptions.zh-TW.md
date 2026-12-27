<!-- SPDX-License-Identifier: MIT -->
# 剪輯途中程序突然停止

[English](interruptions.md) · [操作手冊](README.zh-TW.md) · [#105](https://github.com/bynanci/storytelling/issues/105) · [測試原始碼](../../../crates/storytelling-journal/tests/interruptions.rs)

## 從哪裡判斷能否重送

剪輯師遇到逾時，想知道能否再送一次。同時比對已保存的操作和目標內容。
即使目標看起來沒變，原先的工作仍可能在排隊。即使收到成功回覆，回讀
也可能還沒存好。兩種情況都要先停下來。

測試在暫存目錄使用既有的 [V1 日誌](../../migration/M3-02-OPERATION-JOURNAL.md)
與 SQLite。父程序啟動同一個測試執行檔的另一份程序，讓它提交帶有編號的
嘗試，在指定位置直接以 73 結束，不執行連線的解構程序。父程序核對退出碼，
再重開同一個資料庫。獨立檔案以附加位元組的方式記錄每次模擬剪輯。
完整套用一次會留下 `cut`，兩次會留下 `cutcut`，部分套用則留下 `cu`。

| 中斷情境 | 子程序結束時保留的狀態 | 父程序核對事項 |
| --- | --- | --- |
| 呼叫前逾時 | 結果不明，目標空白 | 回讀不明確時不能再試。 |
| 剛提交送出標記就退出 | 正在送出，目標空白 | 新持有人接手時追加復原事件，結果變為不明。 |
| 原工作仍在排隊 | 結果不明，目標空白 | 重啟與更換持有人前後都擋下重送，之後原剪輯只出現一次。 |
| 呼叫後逾時 | 結果不明，已有一筆剪輯 | 即使看見剪輯，只要舊工作還能改動目標，就不能判定完成。 |
| 剪輯完成但回覆遺失 | 正在送出，已有一筆剪輯 | 新持有人回讀現況，不再送出。 |
| 回讀後、提交前退出 | 成功回覆，沒有回讀事件 | 父程序必須重新觀察。 |
| 回讀提交後退出 | 已套用的觀察和摘要 | 重開後再次準備相同操作，歷史不變。 |
| 部分套用 | 部分完成回覆，內容不完整 | 確認後維持終止狀態，不重送或復原剪輯。 |

測試另行提供舊工作已停止的條件。租約過期或子程序結束都不能證明這件事。
只有前兩種情況在確認已停止、回讀明確顯示未套用後，才刻意要求第二次 V1 嘗試。
第一次嘗試的遲到回覆無法改寫新嘗試。原持有人的回覆也不能改寫接手者的紀錄。
最終重開後再比對觀察摘要、嘗試事件、儲存狀態和目標內容。重複或無法辨識的
內容都維持不明。

另一項儲存測試在交易已更新資料列後，讓 SQLite 寫入事件失敗。送出標記失敗時，
原操作仍在準備狀態，沒有剪輯。最終回讀儲存失敗時，已經發生一次剪輯，日誌
仍為結果不明。重開後要重新回讀，禁止再送。故障只注入可丟棄的測試資料庫。

## 重現與解讀

在專案根目錄使用 Rust 1.89 執行

```sh
cargo test --locked -p storytelling-journal --test interruptions
cargo test --locked -p storytelling-journal --test interruptions --release
```

測試框架列出一項忽略的子程序入口。父程序會在八個情境中分別指定這個入口。
未啟動子程序、發生 panic 或測試框架正常結束，父程序都會判定失敗。

基準為 [`b01d0aa`](https://github.com/bynanci/storytelling/commit/b01d0aa9e7cf6c2f9147733c1fe33f12ce6348be)。
[第一版測試](https://github.com/bynanci/storytelling/commit/b3fdbe6c97d25499c2f886799cf91d440763d396)
將所有回讀都視為不明。[Linux](https://github.com/bynanci/storytelling/actions/runs/52084488001/job/161048817112)
與 [Windows](https://github.com/bynanci/storytelling/actions/runs/52084488001/job/161048816889)
各通過一項、失敗三項。已停止且空白的目標無法判為未套用，排隊與已提交回讀
兩例都停在結果不明。格式檢查也指出陣列換行問題。補上已停止時的內容判讀
並修正格式後，`4a91fb1` 的 [Linux 除錯](https://github.com/bynanci/storytelling/actions/runs/52084688274/job/161049438112)、
[Windows 除錯](https://github.com/bynanci/storytelling/actions/runs/52084688274/job/161049437876)、
[macOS 除錯](https://github.com/bynanci/storytelling/actions/runs/52084688274/job/161049437964)
與 [Linux 發行模式](https://github.com/bynanci/storytelling/actions/runs/52084688274/job/161049437705)
皆在預設與所有功能組態通過最初四項測試。另加的儲存測試及最終提交結果見 PR。
失敗反映的是測試用的判讀邏輯，既有日誌行為沒有改動。

本次涵蓋 M3-JL02–05，演練 M3-EX04–06 的部分情況。逾時與排隊由腳本設定，
子程序確實中途退出並重開資料庫。停電、實機程序控制、正式執行器、整個專案
的隔離、當下授權、素材查驗與原生回讀仍待 #103–#106 驗證。沒有新執行介面、
資料庫遷移或剪輯器存取。回退時一併移除測試和文件。
