<!-- SPDX-License-Identifier: MIT -->
# 月台時鐘與車門，兩份清單各有第一段

[English](n10-openfilm-handoff.md) · [操作範例](../../examples/consumer-sdk-v1/HANDOFF.zh-TW.md) · [#129](https://github.com/bynanci/storytelling/issues/129) · [#109](https://github.com/bynanci/storytelling/issues/109)

短片從月台時鐘開始，第二段車門打開時才有旁白。素材表將時鐘編為 `unit-1@1`。旁白稿略過無台詞的段落，於是車門也編為 `unit-1@1`。製作人若只看編號，就可能派錯補拍工作。請一起保存同次審查的素材表、旁白稿與提示表。交接工具會提示文件識別碼或版本不同的情況。即使兩者相同，仍要核對原始匯出檔。

## 選鏡頭前後有什麼變化？

| 匯出檔 | 預期檢查結果 |
| --- | --- |
| open | 開場兩個鏡頭都合用，尚未選定。最後還少一段街景。輸入有效，報告列出索引 0 與 2，暫停規劃。 |
| selected | 選定開場特寫，來源素材區間是 [6/5, 17/10) 秒。只剩索引 2 待補。 |
| complete | 補上 1/25 秒的街景後，素材聲明齊全。車門仍取自 [1/10, 3/10) 秒。 |
| script 與 cues | 車門在時間軸上的估計區間是 [1600, 1800) 毫秒。街景時間未知。 |
| pickup-script 與 pickup-cues | 台詞沒變。街景估計在 [2000, 2040) 毫秒。新的一對文件有新的識別碼。 |

[交接測試](../../examples/typescript-consumer-v1/handoff.test.mjs)比對 CLI、Node 客戶端與 Rust 畫面。舊稿配新提示表、新稿配舊提示表都應以結束碼 1 拒絕，在 `$.document_id` 回報 `narrative.cue.document_mismatch`。讀取端比較宣告的文件識別碼，不會重算 OpenFilm 的快照雜湊或驗證檔案真偽。手動改過的副本仍可能沿用識別碼。

<a name="repeated-shot"></a>
## 同一段影片在片中出現兩次

剪輯師想用同一個鏡頭前後呼應，製片則想知道第三段到底要不要補拍。
測試會在暫存資料夾複製一份 `railway/selected.json`，把第一段的剪點改成和第二段一樣。
這是刻意安排的例子。就算兩段用的是同一個畫面，也得看過影片才能決定合不合適。

兩段都取自 `video-1@1`，從第 0.1 秒開始，到第 0.3 秒前結束。
請分開保留 `unit-1@1` 和 `unit-2@1`，只在第二段提醒前面用過。
`unit-3@1` 還沒選畫面，先問剪輯師有沒有合適的鏡頭，再決定要不要補拍。

[OpenFilm 的模擬操作](n10-openfilm-handoff.md#two-uses-of-one-cut)把這段原片分別放在時間軸的第 1 秒和第 2 秒。
兩段都在片長的 10%、50% 和 90% 處各查一次，六次都找到指定的片段。另有 42 次模擬操作因版本不同、剪輯尚未儲存、時間超出範圍等原因停下來。
這裡以程式模擬介面和播放器，沒有打開剪輯軟體。照下方指令重跑的是 Storytelling 讀取測試。

## 在 Storytelling 專案重播

使用專案指定的 Rust 工具鏈與 [Node 設定](../../examples/typescript-consumer-v1/README.md)。最後三個命令使用 POSIX shell。

```sh
cargo test --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --test handoff
cargo build --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --bin storytelling-handoff
cargo build --locked -p storytelling-cli --features readonly-transport --bin storytelling --example readonly_reference
npm ci --ignore-scripts --no-audit --no-fund --prefix examples/typescript-consumer-v1
npm run build --prefix examples/typescript-consumer-v1
node --test examples/typescript-consumer-v1/handoff.test.mjs
rail=examples/consumer-sdk-v1/scenarios/railway
target/debug/storytelling render-video-coverage - < "$rail/open.json"
target/debug/storytelling render-cue-sheet "$rail/script.json" "$rail/cues.json"
target/debug/storytelling render-cue-sheet "$rail/pickup-script.json" "$rail/pickup-cues.json"
```

[初次測試](https://github.com/bynanci/storytelling/actions/runs/52093942543/job/161079010388)在 `60a99bd` 有 27 項通過。兩列 `unit-1@1` 都顯示後，新增的提示檢查失敗。修正後，`cdffc98` 的 [Linux Rust](https://github.com/bynanci/storytelling/actions/runs/52094280021/job/161080267675) 有 28 項通過。[Node 22](https://github.com/bynanci/storytelling/actions/runs/52094280021/job/161080267664) 與 [Node 24](https://github.com/bynanci/storytelling/actions/runs/52094280021/job/161080267721) 在 Linux 各通過 4 項交接測試。Rust 另測版本改變、標示相同及任一檔案被拒絕的情形。缺檔或拒絕的檔案不參與比對。提示不改變結束碼、缺漏清單或首要建議。

## 重新產生匯入資料

產生器來自 OpenFilm [`a0488c3`](https://github.com/bynanci/open-film/commit/a0488c39a463189c9dd2f41799fc4b344cefd938)，附 [Apache-2.0 授權](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/LICENSE)及[聲明](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/NOTICE)。本次另寫情境、測試和說明，僅收錄合成 JSON 輸出。未將上游程式、測試檔、剪輯專案、媒體、依賴套件或執行檔移入本儲存庫。

| 匯出程式 | Git blob |
| --- | --- |
| [storytelling.ts](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/packages/exporters/src/storytelling.ts) | `ee7bf4458decf0de17bc6b29e7af887c3ee644e5` |
| [storytelling-text.ts](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/packages/exporters/src/storytelling-text.ts) | `1c422a923d3d006e43eb2aa74938a22827ee14d4` |
| [storytelling-narration.ts](https://github.com/bynanci/open-film/blob/a0488c39a463189c9dd2f41799fc4b344cefd938/packages/exporters/src/storytelling-narration.ts) | `bbaaf5fe35d08bb48d7e4be437f27e6b0145a625` |

實際產生時使用 Node 24.24.0，在記憶體中去除型別並載入本機文字模組。合成故事及剪輯資料保持原樣，選擇不存在的鏡頭會被拒絕。若要自行重現，請在上述 OpenFilm 版本另備的工作目錄與鎖定依賴中，將[重現程式](n10-openfilm-handoff.md#recreate-the-declared-inputs)存為根目錄的 `railway.mjs`，執行 `node --import tsx railway.mjs`。輸出只有大小和雜湊值。

比較的是緊湊 UTF-8 `JSON.stringify` 結果，未附檔尾換行。範例檔為方便閱讀有檔尾換行，比對時請解析後依原鍵值順序重新序列化。

| 輸入 | 位元組 | SHA-256 |
| --- | ---: | --- |
| [open.json](../../examples/consumer-sdk-v1/scenarios/railway/open.json) | 1780 | `a0d995bd2a6802a583d6b0535fec7318e32aa0972be8ed9ed28e67786e25a1b9` |
| [selected.json](../../examples/consumer-sdk-v1/scenarios/railway/selected.json) | 1855 | `65d3cdfca5b0373b511b0c9d900d4843813bd1d1d55515f1fd94dfe3f9967581` |
| [complete.json](../../examples/consumer-sdk-v1/scenarios/railway/complete.json) | 1929 | `92139511cb85d1bb9a8f1a6ad6467603cba6f6e6a8cd27901a56018c5557bee0` |
| [script.json](../../examples/consumer-sdk-v1/scenarios/railway/script.json) | 721 | `68a075971c710d65812edf2baa51f615fde6ee38b4f71cd57d451a4e3b3136fc` |
| [cues.json](../../examples/consumer-sdk-v1/scenarios/railway/cues.json) | 1002 | `c78ea7ebd1527dd60df5c29551a4fe771f8906096360370e02a3f1bc3448b9e7` |
| [pickup-script.json](../../examples/consumer-sdk-v1/scenarios/railway/pickup-script.json) | 721 | `b813330edb8676aba861042a011b998230bfd0ae2843952274dc0e91a4035af8` |
| [pickup-cues.json](../../examples/consumer-sdk-v1/scenarios/railway/pickup-cues.json) | 1010 | `9eccb77cb73e6ddc241e019ec2efd8fc5e2ef3c08395d464a2bf8bb9afd39527` |

以上僅驗證供應的聲明。未檢視影片、測量旁白、觀察作者、驗收 B/C/D、連接剪輯器或授權寫入。
