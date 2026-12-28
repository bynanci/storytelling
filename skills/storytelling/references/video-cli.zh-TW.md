<a name="用本機命令列工具交接影片提案"></a>

# 把選好的鏡頭交給下一位剪輯師

[English](video-cli.md) · [八秒短片範例](multimodal-templates.zh-TW.md#video)

手上只有文字或照片說明，可以先寫分鏡和旁白，把還缺的畫面列出來。要讓別人重做一次選鏡，或拿到能匯入的時間軸，再核對手邊的檔案。

Storytelling 命令列工具（CLI）讀取你指定的檔案，結果送到標準輸出，通常會顯示在終端機。候選片段可由素材管理工具提供。只想寫文案、畫構圖或編劇，直接使用 Storytelling 技能就好。

<a name="選擇已具備的執行方式"></a>

## 先確認電腦上有什麼

| 目前手邊有什麼 | 下一步 |
| --- | --- |
| 已經編譯好程式 | 在專案根目錄執行 `./target/release/storytelling --help`。Windows 用 `target/release/storytelling.exe`。 |
| 只有原始碼 | 先確認已安裝 `rust-toolchain.toml` 指定的工具。若相依套件都已下載，執行 `cargo build --offline --release --locked -p storytelling-cli`。 |
| 只安裝了 Skill | 用作者指定的執行檔，或在 `PATH` 找得到程式時執行 `storytelling --help`。確認有所需的子命令，再準備自己的輸入檔。缺程式或檔案就先交文字稿，附上缺件清單。 |

<a name="選擇輸入"></a>

## 要交給對方什麼？

OpenTimelineIO（OTIO）用來交換時間軸。要交選鏡理由、審查資料或時間軸，準備的檔案各有不同。

| 準備好的檔案 | 執行指令 | 可以拿到的結果 |
| --- | --- | --- |
| 原生素材與鏡頭計畫（M0） | `validate <PLAN>` | 檢查填入的素材編號和原片起迄時間。 |
| 剪輯需求、候選片段、提供的分數、時長和鏡頭數上限 | `plan-story <REQUEST>` | 拿到 `planning.plan`，以及各片段入選或略過的理由。 |
| 完整選鏡結果、相符的 `finite-v1` 剪輯快照和審查設定 | `prepare-story-review <PROPOSAL> <SNAPSHOT> <CONTEXT>` | 拿到一份 JSON，裡面有 OTIO 時間軸和審查紀錄。 |
| 同樣三份檔案 | `export-story-otio <PROPOSAL> <SNAPSHOT> <CONTEXT>` | 取得 OTIO 時間軸。作者有需要時再另存。 |
| 上次整份審查結果，加上目前的三份檔案 | `check-story-review <BUNDLE> <PROPOSAL> <SNAPSHOT> <CONTEXT>` | 核對填入的資料和時間軸。結果已過期或輸入遭拒時，結束碼為 1。 |

交給審查指令的是 `plan-story` 成功時的**完整結果**。單獨取出的 `planning.plan` 可以交給 `validate`。先確認素材編號、填入的雜湊值和可用長度都來自同一份快照。

這套交接方式只處理一條連續的畫面軌，照片和影片之間直接切換。使用影片前須明確接受只保留畫面（`picture_only`）。聲音、效果和動畫要另做。作者核准和實際寫入剪輯軟體也要分開處理。

<a name="用隨附合成資料重播"></a>

## 用專案附的範例跑一次

先用原始碼編譯 release 版，再到專案根目錄執行下面的 Bash 指令。範例用的是模擬資料，已設定只保留畫面。結果只會顯示在終端機。

```bash
set -o pipefail
./target/release/storytelling plan-story tests/fixtures/story-review-v1/planner-request.json |
  ./target/release/storytelling prepare-story-review - \
    tests/fixtures/openfilm/finite-v1/video-trim.json \
    tests/fixtures/story-review-v1/context.json
```

成功時可以看到 `ok`、`review` 和 `otio`。這個例子取用原片第 1/3 秒到第 4/3 秒。換成自己的素材，請沿用作者指定的剪點、來源編號和格式轉換選項。遇到錯誤，記下這次的結束碼和診斷訊息，再查[命令列指南](https://github.com/bynanci/storytelling/blob/main/docs/CLI_GUIDE.zh-TW.md)。
