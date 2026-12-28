# Storytelling

<a name="storytelling-繁體中文文件"></a>

[English](README.md) · [試用範例](#把同一份素材做成廣播與海報) · [安裝](#從-skill-開始) · [貢獻指南](https://github.com/bynanci/storytelling/blob/main/CONTRIBUTING.zh-TW.md) · [持續整合](https://github.com/bynanci/storytelling/actions/workflows/ci.yml)

同一份採訪筆記，寫成社區電子報，開頭可以先交代發生了什麼。改成廣播，換個說法可能更好聽。Storytelling 是一套開源敘事工具，能幫你把手上的素材寫成口述稿、劇本、插畫構想或文案，並標出哪些細節有出處、哪些是後來想的點子。

用 Codex 或 Claude Code 的話，可以把[這份寫作指引](skills/storytelling/SKILL.zh-TW.md)裝成 **Agent Skill**，讓 AI 助理照著做。想自己寫，直接打開指引就行。

**先把素材貼上來，告訴助理這段話要給誰看。** 不用先選風格。像這樣就能開始。

> 幫我在鄰里群組揪大家週六來修傘。記得提醒每個人帶一把傘。

**可以直接貼進群組的版本**

週六一起來修傘吧！記得帶一把傘來。

想多看幾種寫法，說一聲要幾版就好。只給筆記、沒指定形式時，助理會先整理成一份簡短的口述大綱。換成海報或廣播，可以看看[同一則邀請怎麼換個說法](skills/storytelling/references/writing-zh-tw.zh-TW.md#notice)。

準備把粗剪交給同事？[交接工具](examples/consumer-sdk-v1/HANDOFF.zh-TW.md)會先指出最該處理的一件事，再列出完整清單。

<a name="why-storytelling"></a>

## 為什麼需要 Storytelling？

兩個鄰居一起修門。寫社區電子報時，可以先讓讀者看到他們怎麼搭把手。

> 一個人扶著門，另一個人把鉸鏈上的螺絲鎖緊。

講給朋友聽，你也許會先說結果，等對方問「怎麼修好的？」再往下講。

> 這回門總算關得上了，推到底也沒再刮到地板。

事情沒變，開頭由你選。你也可以讓插畫師在其中一張圖裡加把紅傘。那把傘只畫在你指定的版本，寫報導時仍然照筆記寫。[作者練習](https://github.com/bynanci/storytelling/blob/main/docs/narrative/N-01-AUTHOR-STUDY.zh-TW.md) · [設計依據](https://github.com/bynanci/storytelling/blob/main/docs/WHY_STORYTELLING.zh-TW.md)

<a name="try-one-source-set-in-two-media"></a>

## 把同一份素材做成廣播與海報

手上有一張活動公告、一幅工作桌示意圖，還有一段敲擊音效。看看這三樣東西怎麼用在不同地方。[活動公告與素材說明](skills/storytelling/references/workshop-demo.zh-TW.md) · [工作桌示意圖（SVG）](skills/storytelling/assets/umbrella-workshop/bench.svg) · [兩聲敲擊（WAV）](skills/storytelling/assets/umbrella-workshop/taps.wav)

![工作桌左側是收起的傘，右側是線軸。](skills/storytelling/assets/umbrella-workshop/bench.svg)

把下面這段話貼給助理，附上要用的圖和音檔。平台沒辦法開啟附件時，可以改用文字描述。

```text
我想邀請沒來過的鄰居參加修傘工作坊。
公告寫著週六舉辦，請每人帶一把傘。
工作桌示意圖左邊是一把收好的傘，右邊是一捲線。
音檔是合成的兩聲敲擊，沒有人聲。
請寫一段廣播開場，再給兩款海報構圖，一款用瑞士網格，一款用剪紙拼貼。
請把有出處的細節和你另外想到的點子分開標明。
```

| 要做什麼 | 初稿 | 依據和設計想法 |
| --- | --- | --- |
| 廣播開場 | 播兩聲敲擊，停一拍。「這個週六，帶把傘來，我們一起修傘！」 | 公告寫了日期和要帶的東西。敲擊聲來自音檔，停一拍是為了接上人聲。 |
| 海報 A · 瑞士網格 | 左邊放傘，右邊放線軸。圖下方排兩行字，靠左對齊「週六修傘」「請帶一把傘」。 | 照著示意圖放物件。文字的位置可以再調。 |
| 海報 B · 剪紙拼貼 | 用黃紙剪出撐開的傘面，讓一根線穿過弧線，指向「週六」。 | 撐開的傘和黃紙都只用在這一版。 |

配音員可以拿口播稿試錄，插畫師也能照著構圖起稿。要交付音檔或圖檔，還得用製作工具完成並檢查成品。[跨媒體樣板](skills/storytelling/references/multimodal-templates.zh-TW.md#mixed)

<a name="choose-a-template-and-an-approach"></a>

## 依情境選樣板與流派

每個範例都有一段可以直接修改的提問、兩種做法和檢查方式。想知道讀者看到什麼、別人接手時有沒有改對地方，可以試試[盲讀與改稿情境](https://github.com/bynanci/storytelling/blob/main/examples/README.zh-TW.md)。

| 想做什麼 | 可以怎麼寫 | 會拿到什麼 |
| --- | --- | --- |
| [日常敘事](skills/storytelling/references/multimodal-templates.zh-TW.md#everyday) | 從現場動作開始，或先說明結果。 | 一段可直接口述的故事，區分所見與感受。 |
| [編劇](skills/storytelling/references/multimodal-templates.zh-TW.md#screenplay) | 依事件順序寫實呈現，或用倒敘揭露物件的重要性。 | 場景、動作、對白與揭露時機。 |
| [插畫構思](skills/storytelling/references/multimodal-templates.zh-TW.md#illustration) | 用瑞士網格安排閱讀順序，或用剪紙形狀引導視線。 | 主體、視覺焦點、構圖與文字位置。 |
| [商業文案](skills/storytelling/references/multimodal-templates.zh-TW.md#copy) | 從引起注意寫到行動，或從讀者的問題寫到解法。 | 標題、內文、行動呼籲與待查證的主張。 |
| [腦力激盪](skills/storytelling/references/multimodal-templates.zh-TW.md#brainstorm) | 用替換或合併改造舊點子，或從失敗情境反推解法。 | 可比較的方案、篩選條件與試驗方法。 |
| [聲音敘事](skills/storytelling/references/multimodal-templates.zh-TW.md#audio) | 聲音日記先播放環境音。口述隨筆先交代敘事觀點。 | 旁白、音效、停頓與聲音來源。 |
| [影片規劃](skills/storytelling/references/multimodal-templates.zh-TW.md#video) | 用動作接續鏡頭，或用形狀與概念連接畫面。 | 鏡頭順序、對應素材與缺少的畫面。 |

<a name="start-with-the-skill"></a>

## 從 Skill 開始

<a name="install-for-an-agent"></a>

<a name="安裝到-agent"></a>

### 安裝到 AI 助理

1. 準備 Node.js 22.20 或更新版本。
2. 開啟要使用 Skill 的專案目錄。
3. 執行安裝與查詢命令。

```sh
npx skills add bynanci/storytelling --skill storytelling -a codex claude-code
npx skills list
```

只用一個平台，就在 `-a` 後保留那個平台的名稱。省略 `-a codex claude-code` 可在安裝時選擇平台。

<a name="install-as-an-npm-dependency"></a>

<a name="作為-npm-開發依賴安裝"></a>

### 使用 npm 鎖定版本

1. 開啟含有 `package.json` 的專案。
2. 從 GitHub 安裝套件。
3. 把 Skill 複製到 AI 助理的目錄。

```sh
npm install -D github:bynanci/storytelling
npx skills add ./node_modules/@bynanci/storytelling/skills/storytelling --skill storytelling -a codex claude-code --copy -y
```

把 `package.json` 和 `package-lock.json` 一起提交。日後更新 npm 套件，記得再跑一次複製指令，助理才會讀到新版。套件裡有寫作指引、範例、練習素材和 Python 腳本。要用 Rust 命令列工具，請另外從原始碼建置。

<a name="use-the-installed-skill"></a>

<a name="叫用已安裝的-skill"></a>

### 開始使用

| 環境 | 如何開始 |
| --- | --- |
| Codex | 專案目錄為 `.agents/skills/storytelling/`。輸入 `$storytelling`。 |
| Claude Code | 專案目錄為 `.claude/skills/storytelling/`。輸入 `/storytelling`。 |
| 其他支援 Agent Skills 的工具 | 依該工具的說明載入 Skill。可用工具與呼叫方式由平台決定。 |
| 直接使用 Markdown | 開啟[敘事指引](skills/storytelling/SKILL.zh-TW.md)。依工作情境選擇樣板。 |
| 應用程式或自動化工作 | 呼叫[本機命令列工具](#快速開始)。依命令讀取文字或 JSON 輸出與結束碼。 |

手動安裝時，請複製含授權檔的完整 Skill 目錄。[Skill 目錄](skills/storytelling) · [跨平台安裝與驗證](https://github.com/bynanci/storytelling/blob/main/docs/PLATFORMS.zh-TW.md)

<a name="working-with-sources-and-revisions"></a>

## 核對素材與修改草稿

[研究、14 項編輯規則與六個流程](docs/research/README.zh-TW.md)提供一手來源、適用限制與既有任務對照。依任務載入，不需新增安裝。

- **哪一句來自原文？** 把筆記和草稿放在一起，逐一分清楚哪些是作者提供的事實、哪些是推測、哪些是新加的點子。[修訂範例](skills/storytelling/references/examples.zh-TW.md)
- **哪一步要先做？** 例如先確認更正後的日期，再改口播和海報。隨附的 Python 腳本可以排出順序、核對執行紀錄。[流程與重試規則](skills/storytelling/references/graph-loops.zh-TW.md)
- **原文在哪裡？** 有 Graphify 索引時，可以先找出相關段落，再回到原文確認這句話有沒有根據。[索引查詢指引](skills/storytelling/references/graphify-tools.zh-TW.md)

<a name="quick-start"></a>
<a name="optional-rust-cli"></a>
<a name="cross-media-rust-support"></a>

<a name="選用-rust-cli"></a>

<a name="rust-對跨模態創作的支援進度"></a>

## 快速開始

用 Rust 開發時，可以從[提供八種操作的唯讀 SDK](docs/SDK_CONSUMER_V1.zh-TW.md)和[工程驗收紀錄](docs/validation/sdk-acceptance-2026-11-17.zh-TW.md)開始。[Node.js 範例](examples/typescript-consumer-v1/README.zh-TW.md)示範如何在本機檢查改稿、找出需要補拍的鏡頭，並確認上一版的審查還適不適用。這些檢查不會改動剪輯專案。正式執行和發布仍要分別審核。

命令列工具（CLI）可獨立在本機執行。以下範例使用 Rust 1.89.0 與開發版 `0.1.0-dev.0`。執行範例不需要 AI 訂閱、模型金鑰或剪輯器。[Rust 工具鏈安裝程式](https://rustup.rs/)

```sh
git clone https://github.com/bynanci/storytelling.git
cd storytelling
cargo run --quiet --locked -p storytelling-cli -- render-narrative tests/fixtures/narrative-v1/n03-author-reviewed-v1.json
```

跑完「鄰居修門」這個例子，會看到一份口述大綱和兩張插畫的構圖說明。每一版都附上來源編號、版次和類別。只有遠景的構圖提到紅傘。這個範例只讀文字資料，不會開啟媒體檔案。[敘事文件格式（英文）](https://github.com/bynanci/storytelling/blob/main/docs/narrative/NARRATIVE_DOCUMENT_V1.md) · [完整輸出與測試紀錄（英文）](https://github.com/bynanci/storytelling/blob/main/docs/validation/n03-narrative-cli.md)

要把粗剪交給同事，可以先用[唯讀交接工具](examples/consumer-sdk-v1/HANDOFF.zh-TW.md)找出缺少的鏡頭、還要確認的草稿，以及先前的審查為什麼不再適用。

```sh
cargo run --quiet --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked --bin storytelling-handoff -- --zh-tw --demo
```

### 查出修改影響哪些草稿

`NarrativeRevisionLedgerV1` 從一份敘事文件開始，每次修改都往後追加一筆。第一道指令列出原始資料、歷次草稿和作者的決定。後兩道指令各查一筆更正，看看哪些版本會受影響。

```sh
cargo run --quiet --locked -p storytelling-cli -- track-narrative-revisions tests/fixtures/narrative-v1/n04-revision-history-v1.json
cargo run --quiet --locked -p storytelling-cli -- query-narrative-impact tests/fixtures/narrative-v1/n04-revision-history-v1.json shared-observation-change
cargo run --quiet --locked -p storytelling-cli -- query-narrative-impact tests/fixtures/narrative-v1/n04-revision-history-v1.json b-only-detail-change
```

更正大家共用的那則筆記，口述稿和兩份插畫都得再看一遍。只改構圖 B 的細節，就只要複查 `illustration-close`。工具會列出直接引用原文的稿件，間接提到的內容要另外核對。紀錄能留下作者的決定，無法核實是誰輸入的。[修訂紀錄格式（英文）](https://github.com/bynanci/storytelling/blob/main/docs/narrative/NARRATIVE_REVISION_LEDGER_V1.md) · [預期輸出與驗證紀錄（英文）](https://github.com/bynanci/storytelling/blob/main/docs/validation/n04-narrative-revisions.md)

### 檢查敘事順序規則（N-08）

同一場修傘活動，可以先報日期再播敲擊聲，也可以讓聽眾先聽到兩聲敲擊，再揭曉要做什麼。`NarrativeStyleProfileV1` 會按文件版次和口述段落的編號，檢查順序是否符合你的安排。

```sh
cargo run --quiet --locked -p storytelling-cli -- check-narrative-style tests/fixtures/narrative-v1/n08-umbrella-openings-v1.json tests/fixtures/narrative-v1/n08-style-profile-v1.json
```

程式用 JSON 列出順序檢查的結果。哪種開場好聽、作者要用哪一版，還得另外決定。第二版把 S3 想像成敲門聲，錄音本身只能聽出兩聲敲擊。維護者回報，兩次正式表單的閱讀結果都符合原訂的質性條件。兩次都先讀 A 再讀 B，沒有留下隨機分派方式，私人回覆也未經獨立查核。[N-08 設定與驗證紀錄（英文）](https://github.com/bynanci/storytelling/blob/main/docs/validation/n08-style-profile.md)

### 製作錄音提示表（N-09）

錄音時，照表看哪裡要說話、停多久、什麼時候播那兩聲敲擊。旁白要等錄完才知道多長，停頓先估時間，WAV 則沿用檔案資料列出的長度。程式會檢查指定不得重疊的音軌有沒有撞在一起，不會讀取音檔或混音。

```sh
cargo run --quiet --locked -p storytelling-cli -- render-cue-sheet tests/fixtures/narrative-v1/n09-umbrella-source-v1.json tests/fixtures/narrative-v1/n09-cue-sheet-v1.json
```

提示表採用獨立的 `NarrativeCueSheetV1` 格式，只接受規格列出的欄位。原本的 `NarrativeDocumentV1` 不變。製作人員可以拿提示表安排錄音，指令本身不會錄音。[規格](docs/narrative/NARRATIVE_CUE_SHEET_V1.zh-TW.md) · [N-09 重播證據](docs/validation/n09-cue-sheet.zh-TW.md)

<a name="video-integrations"></a>

### 影片整合

```sh
cargo run --locked -p storytelling-cli -- validate examples/minimal-plan.json
cargo run --locked -p storytelling-cli -- plan-story tests/fixtures/planner-v1/valid.json
```

第一個範例回傳 `ok: true`，列出一份素材與兩個鏡頭。第二個範例依作者指定的順序，把 `detail` 排在 `opening` 前方。輸出為 JSON。[規劃輸入範例](https://github.com/bynanci/storytelling/blob/main/tests/fixtures/planner-v1/valid.json) · [CLI 契約](https://github.com/bynanci/storytelling/blob/main/docs/CONTRACTS.zh-TW.md)

| 工作 | 工具支援範圍 |
| --- | --- |
| 檢查鏡頭計畫 | 檢查素材引用、剪輯限制與鏡頭順序。 |
| 比對檔案內容 | 對指定檔案或標準輸入計算 SHA-256。輸入上限為 16 MiB。 |
| 交換剪輯資料 | 接受指定格式的單一連續畫面軌。支援靜態圖片與影片硬切。影片匯出須明確選擇只保留畫面。可交付 OpenTimelineIO（OTIO）檔案。 |
| 審閱剪輯提案 | 儲存審閱紀錄。以目前輸入比對該紀錄。可將選定剪點匯出為 OTIO。 |

團隊曾在 Linux 上用 FilmCraft CLI 0.18.0 測試一個每秒 25 格的模擬專案。測試包含存檔後重開、重新匯入，以及用 CPU 預覽 45 格、解析度 192×108 的畫面。另一次單鏡頭測試讓程式正常結束，刻意不傳回結果，再重開專案核對。所有平台都還沒開放正式寫入。音訊交接和全解析度輸出也有待驗證。[支援範圍與驗收清單](https://github.com/bynanci/storytelling/blob/main/docs/validation/m3-07-filmcraft/README.zh-TW.md) · [CLI 指南與輸入格式](https://github.com/bynanci/storytelling/blob/main/docs/CLI_GUIDE.zh-TW.md) · [剪輯器與版本紀錄（英文）](https://github.com/bynanci/storytelling/blob/main/docs/migration/records/M1-03.md) · [復原測試（英文）](https://github.com/bynanci/storytelling/blob/main/docs/validation/m3-03-filmcraft-execution.md)

<a name="architecture-and-contributions"></a>

## 架構與參與開發

Skill 位於 `skills/storytelling/`。Rust 工作區分為四個套件。

| 套件 | 職責 |
| --- | --- |
| `storytelling-core` | 定義資料交換型別與精確時間。 |
| `storytelling-engine` | 在記憶體內驗證輸入與規劃順序。 |
| `storytelling-cli` | 讀取輸入，執行命令，寫出結果。 |
| `storytelling-journal` | 使用 SQLite 保存操作紀錄。 |

提交新樣板時，請附上合成素材、預期輸出與檢查方式。回報平台相容性時，請列出平台版本、安裝位置與實際結果。[貢獻指南](https://github.com/bynanci/storytelling/blob/main/CONTRIBUTING.zh-TW.md) · [架構](https://github.com/bynanci/storytelling/blob/main/docs/ARCHITECTURE.zh-TW.md) · [工作清單](https://github.com/bynanci/storytelling/blob/main/TASKS.zh-TW.md) · [開發路線圖](https://github.com/bynanci/storytelling/blob/main/ROADMAP.zh-TW.md) · [需求追溯](https://github.com/bynanci/storytelling/blob/main/docs/REQUIREMENTS.zh-TW.md) · [開發流程](https://github.com/bynanci/storytelling/blob/main/docs/SDLC.zh-TW.md)

[回報問題](https://github.com/bynanci/storytelling/issues/new/choose) · [安全政策](https://github.com/bynanci/storytelling/blob/main/SECURITY.zh-TW.md)

<a name="license"></a>

## 授權

專案的原創程式碼、文件及 Skill 採用 MIT 授權。逐檔清單另列採用 Apache-2.0 的元件。清單保留各元件的來源與上游聲明。[MIT 授權](LICENSE) · [Skill 授權](skills/storytelling/LICENSE) · [Apache-2.0 授權](https://github.com/bynanci/storytelling/blob/main/LICENSES/Apache-2.0.txt) · [逐檔來源與聲明（英文）](https://github.com/bynanci/storytelling/blob/main/PROVENANCE.md)
