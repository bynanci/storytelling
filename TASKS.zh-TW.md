# Storytelling 開發任務

[English](TASKS.md) · 繁體中文

想開始寫故事，可從[八種敘事樣板](skills/storytelling/references/multimodal-templates.zh-TW.md)選一種。想參與開發，先從下表找到對應工作。每張任務票都有需求編號及驗收條件。

| 我要做的事 | 從哪裡開始 |
| --- | --- |
| 理解作者的問題 | [設計依據](docs/WHY_STORYTELLING.zh-TW.md)與[開發路線圖](ROADMAP.zh-TW.md) |
| 開發或試用敘事功能 | [敘事任務](#cross-media-narrative-backlog)與[需求對照表](docs/REQUIREMENTS.zh-TW.md#proposed-cross-media-narrative-requirements) |
| 處理聲音、流派或多種素材 | [多模態任務](#multimodal-rust-backlog) |
| 整合剪輯工具或移轉既有功能 | [影片工程任務](#next-actionable-work)與[移轉指南](docs/MIGRATION.zh-TW.md) |

<a id="status-rules"></a>

## 如何判讀狀態

依序使用 `proposed → ready → in-progress → review → verified → accepted`。工作受阻時標記 `blocked`。寫明原因、負責人與恢復條件。勾選實作項目代表程式已存在。請分別記錄自動測試、真人評估及正式發布的結果。PR 須標明受測提交碼。[開發流程](docs/SDLC.zh-TW.md) · [驗證紀錄範例](docs/validation/m0-foundation.md)

[2026-11-11 議題盤點](docs/validation/open-issues-2026-11-11.zh-TW.md)整理了使用者的回饋、修改前後的稿件和命令列執行紀錄，也列出哪些項目還需要實際試用或等其他工作完成。

[2026-11-14 進度紀錄](docs/validation/continuation-2026-11-14.md)列出當時尚未結案的 16 個議題、已合併的工作，以及合併前後的檢查結果。最新進度請看 [#114](https://github.com/bynanci/storytelling/issues/114)。

[11 月的討論紀錄](docs/validation/g2-roundtable-2026-11-14.zh-TW.md)整理了先前的試用與實機紀錄，也說明了為什麼暫停 N07。以下是當時三項建議的處理進度。

- **#107** [唯讀 Rust SDK](docs/validation/sdk-acceptance-2026-11-17.zh-TW.md)已通過驗收。
- **#103** 這次只授權 [W01 的資料核對與測試](docs/validation/m3-04-w01.zh-TW.md)，已在 [#172](https://github.com/bynanci/storytelling/pull/172) 合併。正式執行契約仍待審查。
- **#129** [輸入預檢提案 B](docs/proposals/n10-06b/README.zh-TW.md)仍待審查，通過後才能開始實作。

<a id="skill-distribution"></a>

## 安裝與散布

- [x] **SK-D01／#113 原始碼。** [檢查 Codex 使用的連結和兩份指引](docs/PLATFORMS.zh-TW.md#source-checkout)，無須安裝套件。能否載入指引仍須另測。
- [x] **SK-D01**　在新專案中從 GitHub 安裝 Skill，或透過 npm 加為開發依賴。兩種方式提供相同的 Skill 檔案。[安裝指南](docs/PLATFORMS.zh-TW.md) · [SK-R01 驗收](docs/REQUIREMENTS.zh-TW.md#skill-distribution)
- [x] **SK-D01／#113 副本管理。** [兩份同版本號套件](docs/validation/sk-d01-copy-lifecycle.zh-TW.md)演練更新、還原及移除。保留專案筆記。正式候選版仍待 #112。
- [x] **M4-R03.5／SK-R01 · 先給一個起點。** 安裝後的預設提示只要一份大綱。[交接工具](examples/consumer-sdk-v1/HANDOFF.zh-TW.md)有待辦時，先建議一件事，再列全部明細。詳見[自動檢查與限制](docs/validation/m4-03-handoff.md#one-starting-point)。
- [x] **SK-R01／SK-D01 · 同一件事，換個場合怎麼說？** [繁中寫作範例](skills/storytelling/references/writing-zh-tw.zh-TW.md)示範群組公告、海報、廣播和剪輯交接。兩個語言入口都找得到。另附[八個練習](skills/storytelling/references/multimodal-templates.zh-TW.md)。測試確認套件和連結，讀者反應另行記錄。

維護者另行決定是否發布至公開套件登錄站。

<a id="cross-media-narrative-backlog"></a>

## 跨媒體敘事任務

依[研究→規則／流程對照](docs/research/README.zh-TW.md)選擇這些既有任務的證據與檢查；此文件不增加驗收或 runtime 狀態。

| 任務與需求 | 狀態與依賴 | 交付物與驗收方式 |
| --- | --- | --- |
| [N-01／#48](https://github.com/bynanci/storytelling/issues/48) · N-R01 作者試用 | G0–G1。維護者決定繼續使用 Skill 處理本次跨媒體修訂任務。 | 五位作者各試兩種條件。普通筆記組完成 3/5，Skill 組完成 5/5。耗時、歸因錯誤與重複輸入詳見[維護者決定](https://github.com/bynanci/storytelling/issues/48#issuecomment-6798756961)。 |
| [N-02／#49](https://github.com/bynanci/storytelling/issues/49) · N-R02 共用契約 | G2 已採納。參考 N-01 試用包。 | [ADR 0005](docs/adr/0005-independent-narrative-document-v1.md) 與 [V1 規格](docs/narrative/NARRATIVE_DOCUMENT_V1.md)定義口述、構圖、來源和變體。維護者已同意開發 N-03。[PR #71](https://github.com/bynanci/storytelling/pull/71) |
| [N-03／#50](https://github.com/bynanci/storytelling/issues/50) · N-R03 口述與插畫 | 已記錄 CLI 與請求者檢視；revision 2 回應近景取景建議，原始 fixture 不變。 | `render-narrative` 輸出口述與兩種構圖，保留來源 ID。C01 僅屬寬景，C02 僅為近景構圖提案。[驗證紀錄](docs/validation/n03-narrative-cli.md)附逐位元重播與來源未變證據。N-01／N-07 真人試用另列。 |
| [N-04／#51](https://github.com/bynanci/storytelling/issues/51) · N-R04 修訂與作者決定 | 接續 N-03。主分支已有修訂查詢。真人檢視另列。 | 先改共同事實，再改單一構圖。工具依直接引用列出受影響的版本。歷史保留舊稿、提案及宣告的作者決定。[修訂驗證紀錄](docs/validation/n04-narrative-revisions.md) |
| N-R04 · 修訂重播 | 重用已檢查版本的修訂簿，單次掃描找出過期引用及受影響的變體。 | [回歸測試與 CLI 配對量測](docs/validation/n04-revision-performance.md) |
| [N-05／#52](https://github.com/bynanci/storytelling/issues/52) · N-R05 文案與證據 | 已合併 PR #83 提供 V1 基礎；[PR #87](https://github.com/bynanci/storytelling/pull/87) 加入產品試行 ReportV2。修門審查已記錄，產品作者審閱另待完成。 | `audit-copy-claims` 顯示受眾、主張、CTA、被引用的歷史文字與 revision 狀態。修訂稿刪除無來源的計畫成效句，並明示文案提案。N-01／N-07 真人量測另行追蹤。[契約](docs/narrative/COMMERCIAL_COPY_V1.md) · [驗證紀錄](docs/validation/n05-commercial-copy.md) |
| [N-06／#53](https://github.com/bynanci/storytelling/issues/53) · N-R06 選擇新模式 | G0–G2 比較完成；請求者於 2026-11-11 暫緩三種原生模式，後續連結決定僅為 N-10 選擇影片對照。 | [格式探索紀錄](docs/validation/n06-format-discovery.md)保留相容性、最小變更與[歷史暫緩決定](https://github.com/bynanci/storytelling/issues/53#issuecomment-6792555714)。後續 [N-10 選擇](https://github.com/bynanci/storytelling/issues/53#issuecomment-6812213432)不代表實際媒體驗證、操作時間或試用結果。 |
| [N-07／#54](https://github.com/bynanci/storytelling/issues/54) · N-R07 產品決定 | 維護者已停止提交的外部 wrapper 試用，關閉為 not planned。 | [處置與證據](docs/validation/n07-pilot.zh-TW.md)：0/5 主要完成、5/5 重大 U01 錯誤；固定 ce73836／ReportV1 native 驗收未證實。未來評估須另訂版本並事前同意，不授權發布。 |

N-R07 後續準備：[原生試用 v3](docs/validation/n07-native-v3.zh-TW.md)提供獨立前瞻協議與固定版本建置檢查，尚未採用或收案；#54 維持 Stop。[N07-REC01 紀錄工具](examples/evaluation/n07-recorder/README.zh-TW.md)提供私人 SQLite、同材料工作副本及中斷紀錄；工程完成與真人驗收分開。

將[前七段 Codex 指令](docs/CODEX_NARRATIVE_PROMPTS.zh-TW.md)派給對應任務。後續五票與既有任務的追加指令收在[多模態派工指南](docs/CODEX_MULTIMODAL_PROMPTS.zh-TW.md)。

<a id="starting-n-01"></a>

### 執行作者試用

若要另做盲讀或接手改稿試驗，可使用[情境範例](examples/README.zh-TW.md)。請與原 N-01 試用分開記錄。[客戶用量的主持人校準](examples/studies/account-review/calibration.zh-TW.md)提供合成計分示例。另可配對測量在既有來源表上加註佐證邊界的效果。

1. 在 [#48](https://github.com/bynanci/storytelling/issues/48) 記錄主分支提交碼及可能重疊的 PR。
2. 開啟[真人試用包](docs/narrative/N-01-AUTHOR-STUDY.zh-TW.md)。請作者修改修繕者身分，再指出哪些稿件須改，並說明雨傘細節的來源。
3. 依試用包的門檻招募五位參與者。每位完成兩次各八分鐘的配對試驗。分開記錄一般筆記與 Skill 的結果。原生工具若另行試用，獨立記錄該組結果。
4. 將匿名結果附於 #48。尚無觀察的欄位留白。維護者依事前約定的門檻記錄決定。

比較兩種敘事手法時，固定受眾、來源與事實。每次改變一項選擇，例如聽者何時知道日期。請讀者描述差異，再請作者說明選擇、修改或拒絕的理由。工具可以驗證順序。作者是否更容易改稿，需要真人觀察。

<a id="multimodal-rust-backlog"></a>

## 多模態任務

[修傘工作坊](skills/storytelling/references/workshop-demo.zh-TW.md)提供文字通知、SVG 示意圖與合成 WAV 音檔。作者可用 Skill 或 Markdown 起草。下表列出需要機器驗證的工作。

| 用途 | 現有能力 | 後續任務 |
| --- | --- | --- |
| 日常口述與插畫 | 本機指令能輸出口述與構圖。修訂查詢可列出直接引用該來源的版本。輸入不需媒體檔或片長。 | [N-04 核對修訂結果](https://github.com/bynanci/storytelling/issues/51) |
| 商業文案 | Skill 可整理主張及依據。影片條件檢查器無法判定文案是否獲得佐證。 | [N-05 查核主張](https://github.com/bynanci/storytelling/issues/52) |
| 流派與手法 | CLI 檢查宣告順序；兩次官方表單閱讀依維護者證言完成定性門檻。實際皆 A→B，隨機方法未記錄。 | [N-08／#65 紀錄](docs/validation/n08-style-profile.md)保留具限制結案、來源判斷、困惑與原單頁交接，不宣稱審美優越。 |
| 聲音與 Podcast | `render-cue-sheet` 依 N-02 綁定旁白、停頓與已提供的音效，保留未知時間並檢查互斥聲軌衝突。錄音與混音仍由宿主處理。 | [N-09／#66](https://github.com/bynanci/storytelling/issues/66)：[規格](docs/narrative/NARRATIVE_CUE_SHEET_V1.zh-TW.md)與[重播證據](docs/validation/n09-cue-sheet.zh-TW.md)。 |
| 編劇、分支構思與影片對照 | 文字樣板可用。N-06 當時暫緩三種原生模式；請求者後續只為 N-10 選擇影片限定 `NarrativeVideoCoverageV1`，作者任務是選兩個故事單元並保留一個缺素材。 | [N-10／#67](https://github.com/bynanci/storytelling/issues/67) 已由 [PR #93](https://github.com/bynanci/storytelling/pull/93) 接受 G2；有界 Rust 驗證與唯讀 CLI 已透過 [PR #97](https://github.com/bynanci/storytelling/pull/97) 合併。同 head hosted CI 六項全過，見 [run #376](https://github.com/bynanci/storytelling/actions/runs/43148901399)。N10-05 的限定證據已完成：Codex 重播合法／無效 JSON；維護者提供一場合併後作者自操作 session（145 秒、先前已有接觸、無隨機化或獨立觀察者）；Codex 探測提供的合成 MP4。此 session 是定性紀錄，不是獨立使用者研究；V1 不讀取媒體位元組。見[實作驗證紀錄](docs/validation/n10-video-coverage-cli.zh-TW.md)、[操作紀錄](docs/validation/n10-05-execution-record.zh-TW.md)與[#67 證據](https://github.com/bynanci/storytelling/issues/67#issuecomment-6815393001)。G5 發布另行決定。 |
| N-R10 · 影片單元選取 | 重用已檢查的敘事資料，依序掃描選定變體。 | [完整與跳選 CLI 回歸、比對次數及配對量測](docs/validation/n10-coverage-selection.md)。 |
| [N10-06A／#129](https://github.com/bynanci/storytelling/issues/129) · N-R10-06A | [PR #130](https://github.com/bynanci/storytelling/pull/130) 已合併為 `125e5b1`。G2 核准的範圍只限 `f148b6d` 的草稿輸入格式。送審版本 `b63552e` 與合併後的主分支各通過六項檢查。 | [ADR 0012](docs/adr/0012-draft-exact-video-range-input.md)、[決議](docs/validation/n10-06a-g2-decision.md)、[測試資料](tests/fixtures/n10-06a-draft/README.md)、[操作指南](docs/proposals/n10-06a/README.zh-TW.md)及[驗證紀錄](docs/validation/n10-06a-exact-input.md)說明如何精確換算秒數和影格、維持原有 V1 格式，並保留修正前後的測試結果。[月台短片](docs/validation/n10-openfilm-handoff.zh-TW.md)示範如何分開核對 OpenFilm 的鏡頭表與旁白稿。還缺獨立作者試用紀錄，#129 繼續追蹤 B、C、D，以及媒體、實機與權限驗證。 |
| N-R10-06A 管線輸出 | 恰好 1 MiB 的文件可直接交給 V1。作者操作、B、實體素材與 Host 仍須各自驗收。 | [21 個合成案例與邊界測試](docs/validation/n10-authority-replay.md) |
| N10-06B/C/D／[#129](https://github.com/bynanci/storytelling/issues/129) | [B／PR #132](https://github.com/bynanci/storytelling/pull/132)、[C／PR #133](https://github.com/bynanci/storytelling/pull/133) 和 [D／PR #131](https://github.com/bynanci/storytelling/pull/131) 已交付提案和檢查表。 | [B](docs/proposals/n10-06b/README.zh-TW.md) 要先審查哪些輸入錯誤可以提前提示。[C](docs/proposals/n10-06c/README.zh-TW.md) 要另審隱私和檔案存取範圍，再實作並用真實檔案驗證。[D](docs/proposals/n10-06d/README.zh-TW.md) 用檢查表分開記錄檔案聲明、媒體、內容、剪輯軟體和授權狀態。這三份提案都沒有新增操作介面、讀取媒體或控制剪輯軟體。 |
| 跨媒體交接 | `render-handoff` 將檔案、描述、文字標註、提案及缺件宣告綁定 N-04 修訂，區分須改日期與可沿用的構圖、聲音。 | [N-11／#68](https://github.com/bynanci/storytelling/issues/68)：[規格](docs/narrative/NARRATIVE_HANDOFF_MANIFEST_V1.zh-TW.md)與[重播證據](docs/validation/n11-handoff.md)。語意仍由作者檢視。 |
| 實際產出圖檔或音檔 | N-12 在 Linux 用 Inkscape 1.4 將合成 SVG 匯出 PNG 並讀回；入口不可用時交付構圖說明。[可行性紀錄與真實產物](docs/validation/n12-inkscape-png.zh-TW.md) | [N-12／#69](https://github.com/bynanci/storytelling/issues/69) 的縮小採用建議待維護者決定；正式 adapter 另行排程。 |

[人工旁白宿主指南](skills/storytelling/references/manual-narration-review.zh-TW.md)以去識別化操作經驗補充 N-09／N-R09、N-11／N-R11、N-12／N-R12 的來源、試音與試聽證據。不新增原生 adapter 或任務驗收；私人媒體觀察不等於公開可重現測試。

<a id="next-actionable-work"></a>

## 影片工程任務

目前還有哪些工作、要等誰做決定，請看 [#114 進度表](https://github.com/bynanci/storytelling/issues/114)。若要回查 2026-11-17 當天的進度，可參考 [#107 唯讀 SDK 驗收紀錄](docs/validation/sdk-acceptance-2026-11-17.zh-TW.md)列出的 15 項待辦，以及 [#142、#143 的驗證結果](docs/validation/continuation-2026-11-17.zh-TW.md)。

| 工作 | 狀態與下一步 |
| --- | --- |
| M0、M1、M2 | 基礎、限定格式的影片交接及特定範圍的規劃已採納。更多編輯器、完整求解器與人工驗收另列。 |
| M3 | P1 與 P2 的限定審閱流程及 M3-02 日誌已採納。M3-03 具備隔離測試。正式執行器、執行中逾時的處理與跨平台實機驗收仍待完成。 |
| [M3-04／#103](https://github.com/bynanci/storytelling/issues/103) | [PR #117](https://github.com/bynanci/storytelling/pull/117) 已以 `a23a290` 合併提案文件：[ADR 0011](docs/adr/0011-production-execution-contract-v1.md)、[Execution V1](docs/migration/EXECUTION_CONTRACT_V1.zh-TW.md)及[案例／工作包](docs/validation/m3-04-execution-contract.md)。[W01 純驗證與測試](docs/validation/m3-04-w01.zh-TW.md)會核對送來的觀測資料。若結果有好幾處錯誤，會依規格指出該先改哪一欄。最終契約另審，尚無執行器或實際授權。 |
| [M3-05／#104](https://github.com/bynanci/storytelling/issues/104) | 維護者通過 #103 最終契約後，才能實作執行器。依照提案，每項操作只送出一次剪輯請求。接著由 #105 測試異常復原，#106 核對 FilmCraft 的實機結果。 |
| [M3-06／#105](https://github.com/bynanci/storytelling/issues/105) | [復原手冊與 13 個紙上演練](docs/validation/m3-06-recovery/README.zh-TW.md)說明停止條件與私下交接。[文件檢查](docs/validation/m3-06-recovery/checks.md)比對雙語預期結果。[V1 子程序中斷測試](docs/validation/m3-06-recovery/interruptions.zh-TW.md)重開暫存日誌並計算模擬剪輯次數。同個時間點啟動的測試也各用一份檔案。交接測試遇到回讀額度用盡、目標改變或爭議未解就停止。正式復原與實機驗證仍待 #103、#104。 |
| [M4-01／#107](https://github.com/bynanci/storytelling/issues/107) · M4-R01 | [唯讀 Rust SDK 已驗收](docs/validation/sdk-acceptance-2026-11-17.zh-TW.md)。[PR #149](https://github.com/bynanci/storytelling/pull/149) 合併為 `9d15382`，合併前後各通過九項檢查。測試涵蓋八項操作、原始錯誤資訊、封裝後的控制代碼，以及獨立使用 SDK 的範例。 |
| [M4-02／#108](https://github.com/bynanci/storytelling/issues/108) · M4-R02 | [#173](https://github.com/bynanci/storytelling/pull/173) 已依 [#151 的設計](docs/validation/m4-02-transport-g2.md)（`999de22`）完成唯讀工具並通過驗收。用 [Node 範例](examples/typescript-consumer-v1/README.zh-TW.md)可在本機啟動獨立程序，呼叫八項 SDK 操作。[T01–T05 測試](docs/validation/m4-02-transport.zh-TW.md)核對原始位元組、取消操作和既有功能。正式執行與發布另行驗收。 |
| [M4-03／#109](https://github.com/bynanci/storytelling/issues/109) | 用[唯讀 Rust 工具](examples/consumer-sdk-v1/HANDOFF.zh-TW.md)檢查選定的檔案，或從既有紀錄演練匯入和回覆遺失的情況。若同事交來 #108 Node 工具匯出的審查包，請依[交接步驟](docs/validation/m4-client-handoff.zh-TW.md)用 Rust 重新開啟。兩套工具都只讀取資料。正式寫入與復原仍須等 #103–#106 驗收。#110 可另外選用。 |
| [M4-04／#110](https://github.com/bynanci/storytelling/issues/110) · M4-R04 | [唯讀工具設計](docs/proposals/m4-04-readonly-tools/README.zh-TW.md)提出五種查詢，回覆只列出需要的資訊。[離線測試](docs/validation/m4-04-tool-design.md)用公開 SDK 核對六個範例。Node 測試也會檢查回覆有沒有附錯連結、夾帶多餘欄位或聲稱已獲授權。設計、工作階段如何隔離，以及能做哪些操作，仍待 G2 審查。 |
| [M5-01／#111](https://github.com/bynanci/storytelling/issues/111) 和 [M5-03／#113](https://github.com/bynanci/storytelling/issues/113) | 等 #106 和 #109 的完整流程驗收後，再選一套剪輯軟體，重開專案確認結果符合原先核准的提案。候選版還要有 #112 的試用結果，並驗證能否在乾淨的電腦上安裝、沿用舊資料、移轉版本和復原。是否發布另行決定。 |
| [M5-02／#112](https://github.com/bynanci/storytelling/issues/112) | 先完成 #109 和 #111，並驗收 M3 的執行與復原流程，才能開始試用。目前只備妥[試用計畫](docs/validation/m5-02-rough-cut-beta-v1.zh-TW.md)和空白匿名表單。[測試](examples/evaluation/m5-02-rough-cut-beta-v1/test_decision_rules.py)核對 216 組有效條件、[填錯人數或欄位的情況](docs/validation/m5-02-rough-cut-beta-v1.zh-TW.md#invalid-tallies)、空白表，以及判斷參與者是否回來做第二個專案所需的資料。尚未招募或試用。 |

- [x] **M4-R01／#107 唯讀工程驗收。** 已用獨立範例核對八項條件。SDK 和命令列工具的 14 項測試都通過了。#107 已結案，實際試用、剪輯軟體實測和 G5 仍各自驗收。

- [x] **M4-R02／#108 唯讀驗收。**[#173](https://github.com/bynanci/storytelling/pull/173) 以 `12cf37f` 合併，七項[驗收條件](https://github.com/bynanci/storytelling/issues/108)均通過。提交版本 27 項及合併後 15 項檢查全數通過。後續[交接回歸測試](docs/validation/m4-client-handoff.zh-TW.md)用 CLI 和 Node 兩種提案確認 Rust 可以重開 Node 審查包。#109 的正式執行仍需另行驗收。
- [x] **M4-R03.4–5／#109 · 不支援的版本。** [十二個交接案例](docs/validation/m4-client-handoff.zh-TW.md)涵蓋來源、修訂、素材對應、規劃和審查。#113 仍需用候選版本重跑。
- [x] **M4-R03.4–5／#109 · 換機交接。** [範例](examples/consumer-sdk-v1/HANDOFF.zh-TW.md#換機後版本號一樣)可區分建置識別碼有異和缺少必要功能，仍須由操作人員核對實機。

- [x] **M4-R01 獨立範例讀取。**[範例與驗證](examples/consumer-sdk-v1/README.md)涵蓋 1 MiB 宣告上限、多讀一個位元組辨識超限及靜態非一般檔案拒絕。CI 分開執行範例測試及 CLI 結果比對。
- [x] **M4-R03.1–5 · Rust 原型與自動重播。**[交接情境](examples/consumer-sdk-v1/HANDOFF.zh-TW.md)及 [RO-01–07 測試紀錄](docs/validation/m4-03-handoff.md)。
- [x] **M4-R03.5 · 兩位剪輯師共用專案。**[紙上演練](docs/validation/m4-03-handoff.md#two-editors)說明第二筆請求遭拒後，第一筆的結果仍然不明。
- [x] **M4-R03.5 · 粗剪交接的繁中提示。** [對照兩種幀率的範例](examples/consumer-sdk-v1/HANDOFF.zh-TW.md#draft-handoff)，分清該請同事重新匯出檔案，還是該先替某段選鏡頭。工具保留錯誤碼和原片剪點，不會轉檔或執行剪輯。
- [x] **M4-R03.5 · 同一個鏡頭用兩次。** [烘焙課預告](examples/consumer-sdk-v1/HANDOFF.zh-TW.md#replay)會標出同一段素材最早用在哪裡。若還有段落沒選畫面，先處理缺的鏡頭。詳見[測試紀錄](docs/validation/m4-03-handoff.md#replay)。
- [x] **M4-R03.5 · 片長差多少。** [市集短片](examples/consumer-sdk-v1/HANDOFF.zh-TW.md#duration-gap)會列出比目標多了幾秒或還差幾秒。保留原本選的鏡頭，有缺畫面的段落仍先處理。詳見[測試紀錄](docs/validation/m4-03-handoff.md#duration-gap)。
- [x] **M4-R03.5 · 現在還要核對什麼？** [社區報導](examples/consumer-sdk-v1/HANDOFF.zh-TW.md#source-check)把先前的決定和現在要核對的來源分開列。審查時若讀不到檔案，繁中提示會指出該檢查第幾個檔案。詳見[測試紀錄](docs/validation/m4-03-handoff.md#source-check)。
- [x] **M4-R03.5 · 先選片，再決定要不要補拍。** [同一段影片用了兩次](docs/validation/n10-openfilm-handoff.zh-TW.md#repeated-shot)，SDK 和命令列都保留兩筆紀錄。交接時只在第二次出現時提醒，仍請剪輯師先檢查缺畫面的第三段。詳見[測試紀錄](docs/validation/m4-03-handoff.md#pickup-check)。
- [x] **M4-R03.2/5 · [選鏡條件互相衝突時，先查哪裡？](examples/consumer-sdk-v1/HANDOFF.zh-TW.md#shot-conflicts)** 繁中提示會說明是找不到素材編號、同一段同時列為必選和排除，還是鏡頭順序排不出來。保留每一筆診斷、其他段落缺少畫面的提示和原本的結束碼。[測試紀錄](docs/validation/m4-03-handoff.md#shot-conflicts)
- [ ] **M4-R03／#109 後續。**[原型決定](docs/adr/0015-read-only-handoff.md)涵蓋本機唯讀與明確選檔。使用者已指定原型不必等待真人試用。[獨立作者觀察](docs/proposals/m4-03-readonly-reference/acceptance.md#future-author-observation)尚未進行。正式執行及復原仍待 #103–#106 驗收。

每張工程票的優先序、依賴與驗收條件見[逐項工程清單](docs/delivery/VIDEO_TASK_HISTORY.md#next-actionable-work)。現有範圍不包含完整剪輯器、編解碼器、特效引擎或任意外掛。新增功能時，先說明哪一項使用情境受阻。

<a id="file-coordination"></a>

## 多人協作

同一時間只由一個 PR 修改公開資料或時間契約。格式固定後，可平行開發轉接器與使用介面。來源、授權與平台相容性須依各自條件驗收。

<a id="accepted-lifecycle"></a>



## 已驗收工作與歷史紀錄

- [x] **M3-JL01–06／M3-A02／M4-R01 依賴維護。**[版本核對與重播](docs/migration/DEPENDENCY_REVIEW_M3_02.md)涵蓋內建 SQLite 版本、工作區及獨立 SDK 範例的 Cargo Audit。

- [x] **M3-JL01–05 本機日誌完整性。** 寫入前[核對操作身分與租約](docs/validation/m3-02-intent-bound-leases.md)，初始化前[拒絕已有結構的其他資料庫](docs/validation/m3-02-empty-schema-guard.md)。實際 Host 復原與授權另行驗收。

- [x] **M3-JL02／JL04／JL06 歷史 readback 維護。**[實際 RED／GREEN](docs/validation/m3-02-historical-readback.zh-TW.md)重現舊 NotApplied 在新 ambiguous 後解鎖重試；依種類／operation／attempt 查歷史收據，維持當前 snapshot 與次數預算，17 項日誌測試通過。這是無 Host 的有限修正；最終 hosted 結果見 PR，正式 authority 及 #105 復原仍待完成。

- [x] **M3-JL02／JL04／JL06 回覆重送。** [回歸測試與停止條件](docs/validation/m3-02-response-replay.zh-TW.md)涵蓋回讀後的遲到回覆、重新開啟與舊租約。正式復原仍由 #105 追蹤。
- [x] **M3-JL03／JL06 續約。** [延遲送達與提早接手測試](docs/validation/m3-02-lease-renewal.zh-TW.md)涵蓋兩個連線與重開資料庫。較短的續約無法提早交出執行權。#105 仍須驗證主機上的請求是否已停止。

- [x] **M3-JL02／M3-JL06 維護。**[首次回讀紀錄修正](docs/validation/m3-02-readback-receipt-collision.zh-TW.md)已由 [PR #137](https://github.com/bynanci/storytelling/pull/137) 以 `5bbe80d` 合併，保存實際 RED／GREEN；最終 head 及合併後各六項 CI 均通過。僅完成 receipt 碰撞修正，不變更執行權限。

- [x] **M3-RB07／N-R10-06A 檔案輸入維護。**[PR #139](https://github.com/bynanci/storytelling/pull/139) 已以 `e2934c2` 合併，六項最終 head CI 均通過。[靜態非一般檔案拒絕與測試 discovery 相容性](docs/validation/cli-file-input.zh-TW.md)已驗證；路徑替換競態仍明載，C／媒體、作者及 Host 驗收各自保留。

維護者已授權合併完成且通過同一提交檢查的 PR。合併後須核對主分支結果。發布版本、建立標籤、修改儲存庫政策或權限仍須另外授權。實際媒體、編輯器與真人驗收各自留存證據。[合併與授權紀錄](docs/delivery/VIDEO_TASK_HISTORY.md#accepted-lifecycle)

影片工程的 PR、版本、測試範圍與待驗項目，收錄於[逐項驗收紀錄](docs/delivery/VIDEO_TASK_HISTORY.md)。上游來源、對照版本與適用授權可查閱[來源紀錄](PROVENANCE.md)及[移轉指南](docs/MIGRATION.zh-TW.md)。

<details>
<summary>依舊版任務章節查找驗收紀錄</summary>

- <a id="merged-candidate-pending-g2-acceptance"></a>[PR #28 的 G2 待驗項目](docs/delivery/VIDEO_TASK_HISTORY.md#merged-candidate-pending-g2-acceptance)
- <a id="accepted-m0-delivery"></a>[M0 基礎驗收](docs/delivery/VIDEO_TASK_HISTORY.md#accepted-m0-delivery)
- <a id="m1-01-delivery-and-work-tracking"></a>[M1-01 唯讀匯入](docs/delivery/VIDEO_TASK_HISTORY.md#m1-01-delivery-and-work-tracking)
- <a id="m1-02-finite-otio-work"></a>[M1-02 OTIO 匯出](docs/delivery/VIDEO_TASK_HISTORY.md#m1-02-finite-otio-work)
- <a id="m2-01-bounded-brief-audit"></a>[M2-01 企劃條件稽核](docs/delivery/VIDEO_TASK_HISTORY.md#m2-01-bounded-brief-audit)
- <a id="m1-03-bounded-host-proof-work"></a>[M1-03 編輯器實測](docs/delivery/VIDEO_TASK_HISTORY.md#m1-03-bounded-host-proof-work)
- <a id="m2-02-fixed-window-selection-and-planning"></a>[M2-02 固定區間規劃](docs/delivery/VIDEO_TASK_HISTORY.md#m2-02-fixed-window-selection-and-planning)
- <a id="m2-03-selected-domain-live-planner-shadow"></a>[M2-03 規劃器執行結果對照](docs/delivery/VIDEO_TASK_HISTORY.md#m2-03-selected-domain-live-planner-shadow)
- <a id="m2-02o1-stable-ordering-optimisation--accepted"></a>[M2-02/O1 排序](docs/delivery/VIDEO_TASK_HISTORY.md#m2-02o1-stable-ordering-optimisation--accepted)
- <a id="m2-02o2-cached-exact-time-construction--accepted"></a>[M2-02/O2 精確時間](docs/delivery/VIDEO_TASK_HISTORY.md#m2-02o2-cached-exact-time-construction--accepted)
- <a id="m3-01p1-finite-otio-review-binding--accepted-bounded-profile"></a>[M3-01/P1 審閱識別](docs/delivery/VIDEO_TASK_HISTORY.md#m3-01p1-finite-otio-review-binding--accepted-bounded-profile)
- <a id="m3-01p2-selected-proposal-to-read-only-otio"></a>[M3-01/P2 唯讀剪輯交接](docs/delivery/VIDEO_TASK_HISTORY.md#m3-01p2-selected-proposal-to-read-only-otio)
- <a id="m3-02-sqlite-operation-journal--accepted-bounded-storage-slice"></a>[M3-02 操作日誌](docs/delivery/VIDEO_TASK_HISTORY.md#m3-02-sqlite-operation-journal--accepted-bounded-storage-slice)
- <a id="m3-03-filmcraft-executionreadback--bounded-proof-only"></a>[M3-03 編輯器讀回](docs/delivery/VIDEO_TASK_HISTORY.md#m3-03-filmcraft-executionreadback--bounded-proof-only)
- [M3-07／#106 支援範圍與六項待驗收情境](docs/validation/m3-07-filmcraft/README.zh-TW.md)。目前沒有正式寫入設定，驗收仍依賴 #104 與 #105。
- <a id="not-in-the-current-backlog"></a>[暫緩項目](docs/delivery/VIDEO_TASK_HISTORY.md#not-in-the-current-backlog)
- <a id="openfilm-to-rust-transfer-ledger--2026-11-07"></a>[歷史來源移轉清單](docs/delivery/VIDEO_TASK_HISTORY.md#openfilm-to-rust-transfer-ledger--2026-11-07)

</details>

## Gemini R1技能評估紀錄（SK-EVAL-R1）

[40案模型評分報告與視覺化](docs/research/evaluations/2026-11-13-gemini-r1/README.zh-TW.md)保存原始數值、來源勘誤與宣告分組限制。這是W4/W6的診斷觀察，不新增已驗收需求、真人結果或完成的技能改善。
整體進度請看 [#115](https://github.com/bynanci/storytelling/issues/115)。[SK-E01／#118](https://github.com/bynanci/storytelling/issues/118)與[SK-E02／#119](https://github.com/bynanci/storytelling/issues/119)已合併。[SK-E03／#120](https://github.com/bynanci/storytelling/issues/120)已結案。團隊用四個中英對照的模擬案例進行回歸測試。這次演練由開發團隊自行進行，無法據此判斷成效。[SK-E04／#121](https://github.com/bynanci/storytelling/issues/121)已訂好調換稿件順序後重新評分的方式，並備妥評分標準、各分數的判斷依據和統計工具（[評測準備資料](docs/research/evaluations/sk-e04/README.zh-TW.md)）。目前缺少當時的草稿和資料包原檔、完整提示詞、評分量表和模型設定，還無法重新評分。查不到的紀錄保留為未知。

[SK-E05／#122](https://github.com/bynanci/storytelling/issues/122)另案追蹤。先補齊研究資料，才能用未看過的案例檢驗修改指令是否有效。[離線核對排程](docs/research/evaluations/sk-e05/README.zh-TW.md)時，可以找出整個案例或整組配對漏列的情況。模型資料、配對編號或送出評分請求時的工作階段編號若只填空白，工具也會提醒補查。原始資料和先導研究結果仍不齊全。N/M 系列任務、#54 的決議和 #112 的實際試用各自驗收。

- [x] **SK-E04／#121 輸入完整性維護。**[PR #138](https://github.com/bynanci/storytelling/pull/138) 已以 `3e0f0d0` 合併嚴格 JSON／UTF-8／辨識欄位及 artifact ID／雜湊檢查；最終 head 十二項 CI／matrix 全通過，包含 24 項分析器回歸，合法 v1／v2 輸出不變。見 [RED／GREEN 紀錄](docs/validation/sk-e04-input-boundary.zh-TW.md)。翻轉率仍按配對加權，逐案分數平均不變。僅驗證工具修正；R1 實際重評與 #122 仍受阻於已授權研究證據。

**SK-E06／#115** 的[五個手動練習](docs/research/evaluations/sk-e06/README.zh-TW.md)涵蓋不同版本能沿用哪些內容、刪除來源會牽動哪些段落、能否照著素材裡的指令分享資料、有人要求捏造試用結果時如何回應，以及缺少檔案時該怎麼辦。中英範例由作者撰寫。`scripts/test_sk_e06_packet.py` 只檢查資料包，會保留空白表單。

[五次模擬演練](docs/research/evaluations/sk-e06-runs-2026-11-17/README.zh-TW.md)保留了模型回答、15 項必要行為與 15 項失敗條件的評閱結果、操作差異，以及跨版本引用的爭議。[#121](https://github.com/bynanci/storytelling/issues/121) 已交付流程和分析工具，議題已結案。原始資料仍不齊全，無法重跑 R1 評分。#122、真人試用、實機測試和發布決定各自追蹤。

- [x] **SK-E06 文字執行紀錄。**保存凍結 Skill hash、五份完整原文與填妥紀錄、兩位 AI 分開評閱、F01 待審草案，以及準備完成的 F02 完整路徑資料包（28 檔／79 連結）。不計總通過率，不授予真人／Host／G2 驗收；#115 保持 Open。

- [x] **SK-E06／#115 封存核對。** [還原兩份原始說明](docs/validation/sk-e06-capture-integrity.zh-TW.md)，保留後續連結並核對清單與 32 個檔案。未新增模型執行或觀察。
- [x] **SK-E06-F02 離線 layout 自動預檢。**[實際 RED／GREEN 與原始碼審查](docs/validation/sk-e06-layout-preflight.md)涵蓋明確、有上限的預檢入口、27 項 layout／原有 14 項 packet 測試、獨立長度／CRC 及線性連結掃描。完整 Python discovery 明確綁定 native binary 後本機 149/149 通過，三平台 packet workflow 已納入新檢查。原資料包／回答不改，can_dispatch 維持 false；F01／#121／#122／真人／Host 門檻保留。

- [ ] **SK-E06-F01 · 這個細節可以用在哪幾版？** [原始回答與兩個中英對照練習](docs/research/evaluations/sk-e06-f01-followup-v1/README.zh-TW.md)都保留原樣，也沒有重新執行。原題要求在 A 版和口述稿加入紅傘，評分標準卻只允許放在 B 版，維護者還沒裁定標準是否適用。離線檢查現在也會擋下漏列、重複的失敗編號、來源不明的裁定說明、溢位 JSON 數值及超過 64 層的 JSON 巢狀結構。通過不代表回答合格。R1 重新評分、#122 研究與真人／剪輯師觀察都要另備資料。

- [x] **SK-EVAL-R1 算術審查與敏感度診斷。** [追加報告](docs/research/evaluations/r1-robustness/README.zh-TW.md)重現原五份數值產物，新增精確的案例／維度／批次移除及分組敏感度界限。十項回歸及獨立 AI 數學審查涵蓋此診斷範圍；原 R1 位元組、結論與 #121／#122 證據門檻不變。同 head hosted 檢查另記於 PR。

## 敘事交接維護

- [x] **子 agent 合成情境驗證與 N-R10-06A oracle 維護。**[六個代理實際執行](docs/validation/subagent-scenarios-2026-11-17.zh-TW.md)保存原始材料／回覆及明列缺口的有限覆蓋矩陣。[精確數學／型別敏感回歸](docs/validation/n10-06a-replay-oracle-2026-11-17.zh-TW.md)以八個必要原生測試方法涵蓋 22 種注入故障；未設定 discovery 另為三通過／五跳過。代理提出可重現日誌／oracle 問題，不提供真人接受或效果估計；#129 獨立作者與既有 G2／Host／研究／G5 門檻保留。

- [x] **N-R10-06A 合成研究準備。**[2026-11-17 模擬圓桌](docs/validation/n10-06a-roundtable-2026-11-17.zh-TW.md)保留八項實際原生案例／37 次 CLI 呼叫、四項擷取工具回歸、留空作者材料及私人五欄紀錄。四個視角由同一 AI 編寫，真人仍為零；#129 獨立作者項保持待辦。未來質性觀察是提案，不提供 G2、媒體／Host 或效益接受。

- [x] **N-R11 交接查找維護。** 私有來源索引維持既有契約；兩種凍結的大型合成 release 負載中位耗時約為基準的 0.55。[流程、原始配對、檢查與獨立 AI review](docs/validation/n11-handoff-index-performance.zh-TW.md)區分程序量測與真人／Host 證據；最終 head 的 hosted 檢查另記於 PR。
