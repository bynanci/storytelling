<!-- SPDX-License-Identifier: MIT -->
# M4-R02 · 唯讀 TypeScript 傳輸驗證

[English 與完整重跑指令](m4-02-transport.md) · [Issue #108](https://github.com/bynanci/storytelling/issues/108) · [決議](m4-02-transport-g2.md) · [從乾淨目錄開始](../../examples/typescript-consumer-v1/README.zh-TW.md)

## 範圍與先後順序

使用者採納 [#151 的 `999de22`](https://github.com/bynanci/storytelling/commit/999de2230d18fff1bf05383d7fe7be014a913934) 完整唯讀設計。T01–T05 以合併後的 `33a362c` 為基準。原協定、型別、範例與 [64 項案例說明](../proposals/m4-02-readonly-transport/cases.json)保留原貌。多個案例可共用一組測試，部分項目另需 GitHub 執行結果。

- **T01**　新增指令前，兩筆合法輸入都[回傳使用方式並以 2 結束](m4-02-transport/cli-red.json)。[先行測試](https://github.com/bynanci/storytelling/commit/d976a64af102970acd90bb953e08ff18ae4d715f)要求完整回應位元組相符。後續測試發現 serde 也可用陣列填入結構，現已另外要求物件形狀。
- **T02**　每個領域操作只呼叫一次既有 Rust 介面。[橋接程式](../../crates/storytelling-cli/src/readonly_transport/mod.rs)不開檔。審查紀錄、OTIO、審查包均來自同一次準備結果，提案沿用規劃器單次編碼的位元組。
- **T03**　[修正前的 Node 測試](m4-02-transport/node-red.json)記錄未拒絕異常退出及錯誤回應。之後 20 組測試中又有 2 組失敗。現在收到無效前綴會立即拒絕，且必須觀察到程序退出才接受串流關閉。
- **T04**　Linux 與 Rust 1.89.0 的除錯、發行建置各通過 363 項預設功能及 395 項全功能測試，各保留 4 項原有略過測試。格式、全目標全功能 Clippy 和 rustdoc 通過，後兩項禁止警告。原 SDK 14 項、影片覆蓋 8 項通過，影片覆蓋另有 1 項既有略過。Node 22.20.0 與 24.22.1 各通過 24 組測試和範例。這些是基於 #151 的實作結果，後續合併會改變總數。
- **T05**　合併前須核對同一提交的 Linux、Windows、macOS 及兩個 Node 版本，並保留原本的品質、依賴、Rust 與資料包檢查。合併後另核對主分支。實際託管結果以 PR 與議題記錄為準。

## 驗收對照

| 需求 | 案例 | 證據與限制 |
| --- | --- | --- |
| M4-R02.1 | TS-G04、G10 | [公開型別](../../examples/typescript-consumer-v1/src/views.ts)、嚴格編譯及[回應檢查](../../examples/typescript-consumer-v1/src/schema.ts)。未知版本或設定檔遭拒，前一版編譯器的有效合成記錄會標為過期。 |
| M4-R02.2 | TS-G01、G02 | [逐項比對](../../examples/typescript-consumer-v1/test/parity.test.mjs)八項公開結果與[直接 Rust 呼叫](../../crates/storytelling-cli/examples/readonly_reference.rs)。兩條路共用敘事轉換，因此再以[固定預期值](../../examples/typescript-consumer-v1/test/integration.test.mjs)查核來源、順序、分數字串、換行與審查位元組。 |
| M4-R02.3 | TS-G03 | 保留原始代碼、可為空的路徑、完整詳情及多項錯誤的先後次序。涵蓋 21 個影片診斷識別碼和模擬詳情編碼失敗。 |
| M4-R02.4 | TS-G05、G09 | 拒絕禁用操作、路徑與虛構授權。用假環境值、測試目錄及含特殊字元的路徑檢查程序啟動，另核對 11 份資料雜湊。目錄比對只能查檔案變動，無法保證任意執行檔沒有讀取或連網行為。 |
| M4-R02.5 | TS-G06–G08 | [程序](../../crates/storytelling-cli/tests/readonly_transport.rs)、[輸出上限](../../crates/storytelling-cli/src/readonly_transport/output.rs)與[生命週期](../../examples/typescript-consumer-v1/test/lifecycle.test.mjs)檢查大小、深度、重複欄位、數字、EPIPE、配對、取消、截止與清理。訊號競態使用模擬子程序。 |
| M4-R02.6 | TS-G10 | 依[說明](../../examples/typescript-consumer-v1/README.zh-TW.md)安裝後跑[範例](../../examples/typescript-consumer-v1/example.mjs)。補拍清單與可規劃的完整素材分開處理。 |
| M4-R02.7 | TS-G11 | [功能開關](../../crates/storytelling-cli/tests/readonly_gate.rs)、SDK、影片覆蓋、四種建置、依賴與託管檢查。既有來源和對照向量未改動。 |
| M4-R02.8 | TS-G12 | [量測程式](../../examples/typescript-consumer-v1/benchmark.mjs)與[逐次原始結果](m4-02-transport/measurements.json)，含輸入與結果雜湊、順序、範圍及百分位數。 |

## 2026-12-26 UTC 本機樣本

Linux x64、AMD EPYC 9V74、Node 24.22.1 與 Rust 1.89.0 發行版。每種輸入先跑 5 對暖機，再以種子 108 交替安排 30 對量測，逐對核對結果雜湊。後端只計 SDK 呼叫，複製另計請求快照。Rust 參照程序含啟動與結果解碼。Node 全程含快照、啟動、傳輸、檢查、解碼與等待結束，各欄有重疊，單位為毫秒。

| 操作 | 後端中位數 | 複製中位數 | Rust 程序中位數 | Node 中位數 | Node 第 95 百分位 |
| --- | ---: | ---: | ---: | ---: | ---: |
| `render_narrative` | 0.220 | 0.029 | 3.487 | 3.274 | 6.301 |
| `track_revisions` | 0.348 | 0.041 | 3.647 | 4.163 | 8.195 |
| `video_coverage` | 0.196 | 0.031 | 2.936 | 3.288 | 13.387 |
| `plan_story` | 0.135 | 0.024 | 2.592 | 2.774 | 6.582 |
| `prepare_story_review` | 0.398 | 0.030 | 3.035 | 3.298 | 8.992 |

150 對量測及 25 對暖機均完成，值相符且零逾時。`process.resourceUsage()` 量得 Node 程序最高 RSS 為 78,736 KiB。子程序 RSS 未知。本機數據無法推論其他設備的加速幅度或發布門檻。

## 依賴與回復

本次為工程自審。CLI 沿用工作區鎖定的 serde。私有範例執行時只用 Node 內建模組。開發依賴為 TypeScript 5.9.3（Apache-2.0）、@types/node 22.18.6（MIT）和間接相依的 undici-types 6.21.0（MIT）。鎖檔保留完整性資訊，安裝時關閉腳本，本機 npm 稽核回報零項已知問題。

呼叫端必須自行信任執行檔、限制來源讀取量和並行實例數。關閉選用功能並移除本機套件即可回復，不必遷移文件或資料庫。未進行真人觀察、實際媒體探測、核准、宿主程式操作、執行器測試、復原或套件發布。
