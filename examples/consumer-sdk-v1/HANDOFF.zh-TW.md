<!-- SPDX-License-Identifier: MIT -->
# 粗剪交接前，找出還要處理的事

[English](HANDOFF.md) · [設計紀錄](../../docs/adr/0015-read-only-handoff.md) · [測試紀錄](../../docs/validation/m4-03-handoff.md)

在專案根目錄使用專案指定的 Rust 工具鏈執行。範例全部採用合成資料，無須影片庫或剪輯軟體。

```sh
cargo run --quiet --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked --bin storytelling-handoff -- --zh-tw --demo
```

**先看「建議先做」。** 這次會看到「確認這次是否要審查 read-only-next。」先核對版本，避免花時間審錯稿。下方的完整待辦仍列出缺鏡頭的段落和需要重查來源的插畫。各區資料獨立，即使編號相同，也不會把另一份提案視為已補拍的證據。

每次只提示一件事。先處理檢查失敗的輸入，接著依序看過期審查、缺少的鏡頭、引用舊來源的版本和片長落差。同類事項依報告順序處理。沒有待辦時，建議與清單都會省略。

以下命令適用於 POSIX shell。執行第一個命令後留在同一目錄，設定三個簡短路徑。Windows 的執行檔名需加 `.exe`。

```sh
tool=examples/consumer-sdk-v1/target/debug/storytelling-handoff
samples=examples/consumer-sdk-v1/scenarios
fixtures=tests/fixtures
"$tool" --zh-tw --demo complete
"$tool" --zh-tw --help
```

第二組示範改用對應齊全的素材，省略修訂紀錄，核對未變更的審查。「可以規劃」只說明素材對應完整。「審查仍適用」只說明審查包符合本次輸入。工具未連接剪輯軟體，也沒有操作權限，兩組示範都無法執行剪輯。

## 匯入後沒收到回覆，要重送嗎？

用以下三個畫面演練交接。它們呈現兩個獨立合成專案留下的紀錄。開頭的警告
說明本次操作的限制，沒有開啟檔案、媒體、日誌或剪輯軟體。

```sh
"$tool" --zh-tw --demo import
"$tool" --zh-tw --demo lost-reply
```

[第一個專案](../../docs/migration/records/M1-03.md)重新開啟後，三段素材順序相同，
縮小預覽共 45 格。這項結果不能拿來判斷另一個專案。

[第二個專案](../../docs/validation/m3-03-filmcraft-execution.md)先停在 `outcome_unknown`。
主機已成功退出，但呼叫端沒收到回覆。**不要重送。** 再次匯入可能讓同一個
鏡頭出現兩次。先請團隊說明需要哪份紀錄才能判斷，再看下一個畫面。

```sh
"$tool" --zh-tw --demo readback
```

核對操作編號。當時的紀錄顯示一段素材在線，共 25 格，沒有重試，也拒絕了
遲到回覆。將畫面的 SHA-256 和[歷史報告](../../tests/oracles/m3-03-filmcraft-v1/evidence.json)
中 `import_operation` 的第四筆事件比對。再執行一次 `--demo lost-reply`
會回到相同的判斷點。

固定示範無法判定目前專案狀態。實際遇到中斷時請看[復原手冊](../../docs/validation/m3-06-recovery/README.zh-TW.md)。
這裡的結束碼 0 只代表成功顯示示範。

## 製作團隊接下來要做什麼？

### 月台短片，分清補拍清單與旁白稿的段落

```sh
rail="$samples/railway"
"$tool" --zh-tw --share --coverage "$rail/open.json" --narrative "$rail/script.json"
"$tool" --zh-tw --share --coverage "$rail/selected.json"
"$tool" --zh-tw --share --coverage "$rail/complete.json"
```

開場是無旁白的月台時鐘，第一句旁白講的卻是車門。兩份表都從 `unit-1@1` 開始。分派開場鏡頭時看素材表，找第一句台詞時查同次匯出的旁白稿。兩份輸入各自通過檢查後，工具會比對文件識別碼與版本。即使兩者相同，仍應核對原始匯出檔。

第一份素材表要為月台時鐘選鏡頭，還少一個街景。選好特寫後只剩街景要補。特寫的 `[6/5, 17/10) s` 是來源素材區間，與它在時間軸上的位置分開看。最後一份已補上一影格的街景。畫面時間改變時，即使台詞沒改，仍須[成對下載旁白稿與提示表](../../docs/validation/n10-openfilm-handoff.zh-TW.md)。分享前請先查看原文。

### 烘焙課回顧，分派補拍和授權確認

```sh
"$tool" --zh-tw --coverage "$samples/workshop.json"
"$tool" --zh-tw --share --coverage "$samples/workshop.json"
```

`mix@2` 已指定拍攝雙手的畫面，範圍從 2.5 秒到 4.5 秒，含起點、不含終點。其餘兩段需要分開處理。工具會依選取順序先指出第一個缺口 `oven@1`。

- 攝影人員依 `oven@1` 的備註，補拍出爐的麵包放上網架的近景。
- 製作人依 `serve@1` 的備註，查核學員是否同意入鏡，或改選只拍成品的畫面。

這些原因由作者提供。工具無法判定肖像授權，也沒有打開影片確認畫面。第二個命令會省略所有備註，保留兩個待辦編號及診斷位置。

### 市集短片，確認 15 秒內可以放哪些鏡頭

```sh
"$tool" --zh-tw --plan "$samples/market-recap.json"
"$tool" --zh-tw --plan "$fixtures/planner-v1/conflicting.json"
```

陶藝師雙手工作 8 秒，作品特寫 5 秒，共 13 秒。優先選用的訪談長 9 秒，加上雙手畫面就會超過上限，因此未選用。這份提案雖短於目標，仍然有效。若訪談不可少，剪輯師可以另選素材範圍後重新規劃。

第二個命令示範條件互相衝突，預期結束碼為 1。`opening` 同時列在必選和排除清單中。請先回到原始規劃要求確認取捨。這次沒有產生提案。

### 社區報導，確定口述和插畫要改哪幾版

```sh
"$tool" --zh-tw --narrative "$fixtures/narrative-v1/n03-author-reviewed-v1.json"
ledger="$fixtures/narrative-v1/n04-revision-history-v1.json"
"$tool" --zh-tw --impact "$ledger" shared-observation-change
"$tool" --zh-tw --impact "$ledger" b-only-detail-change
```

更正誰鎖緊門鉸鏈的螺絲，直接影響口述稿和兩幅插畫。移動想像中的紅傘則只影響近景。請區分「當時受影響」與「最新狀態」。作者曾接受 `C01@1`，目前 `illustration-close@3` 仍須依新版重查。`creative_proposal` 表示想像的細節，`supplied_observation` 表示提供者聲明的觀察。來源標記不代表已查證事實。

### 剪輯交付，找出舊審查過期的原因

```sh
p="$fixtures/consumer-sdk-v1/proposal-response.json"
s="$fixtures/openfilm/finite-v1/video-trim.json"
c="$fixtures/story-review-v1/context.json"
"$tool" --zh-tw --review "$p" "$s" "$c"
"$tool" --zh-tw --review "$p" "$s" "$c" --against "$p" "$s" "$samples/next-target.json"
"$tool" --zh-tw --check docs/validation/m4-01-readonly-sdk/baseline-bundle.stdout "$p" "$s" "$c"
```

`--review` 用原始提案回應、快照與審查設定在記憶體建立審查包。`--against` 用第二組輸入核對同一包資料。目標版本由 `read-only` 改為 `read-only-next`，原審查包的識別碼仍保留。`--check` 可直接檢查既有審查包。它只能顯示本次輸入的目標版本，原始目標只留下摘要值。

請保留 `plan-story` 的原始回應，連最後的換行也要保留。重新排版 JSON 可能使 `artifact` 發生變更。`--plan` 僅預覽另一份獨立請求，不會替換已審查的提案。

如果同事使用 [Node 範例](../typescript-consumer-v1/README.zh-TW.md#用-rust-工具重開審查包)，可以重跑[兩個工具的交接測試](../../docs/validation/m4-client-handoff.zh-TW.md)。請保留提案回應的原始位元組，包括原本有無尾端換行。遭拒絕的審查包無法判定是否仍適用。

### 換機後版本號一樣

沿用上面的提案、快照與設定，換一份剪輯軟體的建置聲明。

```sh
"$tool" --zh-tw --share --review "$p" "$s" "$c" --against "$p" "$s" "$samples/other-build.json"
```

兩份設定都寫 FilmCraft 0.18.0。只有 `context.host.binary_sha256` 不同，舊審查已過期。請剪輯人員私下核對建置識別碼，再審查正確的版本。如果聲明缺少提案所需的功能，檢查會遭拒。請確認實際支援情形，勿自行補填功能名稱。工具只讀取選定的聲明，不會檢查電腦上安裝的程式。

## 兩位剪輯師收到不同結果

製作人送出匯入後一直沒收到回覆。同事改用另一個名稱開啟同一專案，第二筆請求遭拒。這能說明第一筆匯入的結果嗎？

```sh
"$tool" --zh-tw --demo owner-conflict
```

請分開看兩列。**EX13** 只拒絕第二筆請求。**EX14** 保留第一筆結果不明的狀態，即使重啟或重新核准也一樣。不要重送、改名再試或拿另一個專案的回讀當證據。請目前的持有人查核原始嘗試，釐清結果前保持專案隔離。

這是[紙上演練](../../docs/validation/m3-06-recovery/README.zh-TW.md)。工具不會檢查專案、判定目前由誰持有或解除鎖定。遇到實際事故時，請私下保留操作識別與證據。

## 檔案、隱私與結束碼

- 繁中請把 `--zh-tw` 放在最前面。要分享時，接著在輸入選項前加上 `--share` 隱藏全部原因。一般模式會將原因加上引號，遇到斜線或反斜線會隱藏整段，以減少意外顯示路徑的機會。因此分數等一般文字也可能被隱藏。其他私人文字可能仍出現在本機。分享前請再確認各種識別碼、版本與摘要值。
- 明確選取一般檔案。檔名以減號開頭時，請加 `./`。工具會跟隨指向一般檔案的符號連結，請使用可信且無人同時替換檔案的本機目錄。工具不會掃描目錄、上傳、存檔、打開媒體或讀取標準輸入。終端機歷史和重新導向的輸出須自行管理。
- 每區最多選一次。`--review` 和 `--check` 擇一。每次執行都會重新核對輸入，失敗時不沿用上一次的結果。
- 結束碼 0 代表檢查完成，包含素材缺漏、未達目標及審查過期。1 代表輸入遭拒或無法顯示，2 代表命令用法有誤，3 代表本機讀寫失敗。多區同時失敗時，優先回報 3。請查看標準輸出中的各區報告。結束碼 0 不提供授權，也不能作為執行剪輯的條件。
