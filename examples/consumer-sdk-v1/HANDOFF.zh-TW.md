<!-- SPDX-License-Identifier: MIT -->
# 粗剪交接前，找出還要處理的事

[English](HANDOFF.md) · [設計紀錄](../../docs/adr/0015-read-only-handoff.md) · [測試紀錄](../../docs/validation/m4-03-handoff.md)

同事傳來一份粗剪，先確認版本，再看哪裡缺畫面。請在專案根目錄用指定的 Rust 工具鏈執行下列指令。練習用的是模擬資料，手邊沒有影片或剪輯軟體也能試。

```sh
cargo run --quiet --manifest-path examples/consumer-sdk-v1/Cargo.toml --locked --bin storytelling-handoff -- --zh-tw --demo
```

**先看「建議先做」那一行。** 這個例子會提醒你「請先確認這次要審的是不是 read-only-next。」先問清楚，免得審錯版。往下看「待辦」，還有一段缺畫面、一幅插畫要核對來源。每一區都分開檢查。別的提案裡有同樣的編號，也不能拿來證明這個鏡頭已經補拍了。

工具每次只建議先做一件事。檔案讀不進來，先查檔案。接著依序看哪份審查過期、哪一段缺畫面、哪一版還在引用舊資料，最後再看片長和目標差多少。同一類有好幾項，就從報告列出的第一項開始。沒有待辦時，建議和清單都不會出現。

以下命令適用於 POSIX shell。執行第一個命令後留在同一目錄，設定三個簡短路徑。Windows 的執行檔名需加 `.exe`。

```sh
tool=examples/consumer-sdk-v1/target/debug/storytelling-handoff
samples=examples/consumer-sdk-v1/scenarios
fixtures=tests/fixtures
"$tool" --zh-tw --demo complete
"$tool" --zh-tw --help
```

換成 `--demo complete`，這份範例沒有附修訂紀錄，審查資料也沒變。「可以開始排鏡頭」表示各段都選好了素材。「審查仍適用」表示資料跟上次相符。兩種示範都沒有連接剪輯軟體，沒有打開媒體檔，也沒有取得剪輯授權。

## 匯入後沒收到回覆，要重送嗎？

下面三個畫面重播兩個不同測試專案的紀錄。開頭會提醒你，這次沒有開啟專案檔、媒體、日誌或剪輯軟體。

```sh
"$tool" --zh-tw --demo import
"$tool" --zh-tw --demo lost-reply
```

[第一個專案](../../docs/migration/records/M1-03.md)重新開啟後，三段素材順序相同，
縮小預覽共 45 格。這項結果不能拿來判斷另一個專案。

[第二個專案](../../docs/validation/m3-03-filmcraft-execution.md)先停在 `outcome_unknown`。
剪輯程式正常結束，送出匯入要求的人卻沒收到回覆。**不要重送。** 剛才那一筆可能已經匯入了，同一個鏡頭會有重複出現的風險。先想想要看哪一份紀錄才能確認，再看下一個畫面。

```sh
"$tool" --zh-tw --demo readback
```

先核對操作編號。當時的紀錄顯示一段素材已連結，共 25 格。當時沒有重試，晚到的回覆也遭到拒絕。將畫面的 SHA-256 和[歷史報告](../../tests/oracles/m3-03-filmcraft-v1/evidence.json)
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

第一份素材表裡，月台時鐘和街景都還沒選好畫面。第二份選了時鐘特寫，只剩街景待確認。
特寫的 `[6/5, 17/10) s` 標的是原片的起訖時間，和剪進成片後的位置無關。第三份多了一格街景。
只要改過剪點，即使台詞一字沒動，也請[一起下載旁白稿和提示表](../../docs/validation/n10-openfilm-handoff.zh-TW.md)。分享前請先查看原文。

如果剪輯師刻意讓同一個特寫前後呼應，[兩段都可以留](../../docs/validation/n10-openfilm-handoff.zh-TW.md#repeated-shot)。
至於還缺的街景，先問剪輯師有沒有選好鏡頭。素材庫裡找得到合適的畫面，就選好再匯出。真的沒拍到才考慮補拍。

<a name="draft-handoff"></a>

### 手上的檔案是草稿，還是真的少了一個鏡頭？

請分開執行下面三行檢查。第一行檢查會以結束碼 1 停下來，另外兩行才會列出鏡頭。

```sh
draft="$fixtures/n10-06a-draft/frames-ntsc-unresolved"
"$tool" --zh-tw --share --coverage "$draft.draft.json"
"$tool" --zh-tw --share --coverage "$draft.expected-v1.json"
"$tool" --zh-tw --share --coverage "$fixtures/n10-06a-draft/frames-30-unresolved.expected-v1.json"
```

- **拿到草稿。** 第一份檔案最外層沒有 V1 要求的版本欄位，畫面會顯示 `video_coverage.invalid_shape` 和 `$.schema_version`。光看錯誤碼，還不能判定檔案是哪種格式。先跟對方要一份 V1 素材對照檔，保留原檔。若手上確實是 N10-06A 草稿，可依[轉換說明](../../docs/proposals/n10-06a/README.zh-TW.md)啟用 `draft-video-input`，再用 `draft-video-coverage-input <FILE> --emit-v1` 匯出。交接工具不會替你轉檔。
- **檔案讀得進來，還有畫面沒選。** 後兩份是專案附的 V1 匯出範例。第一份的 `S02@1` 取自原片 `[0/1, 1001/200) s`，另一份取自 `[5/2, 9/2) s`。這是原片剪點，成片排在哪裡要另外看。兩份都還沒替 `S03@1` 選鏡頭。先請剪輯師找找有沒有合適的畫面，再決定要不要補拍。
- **要轉交同事。** 加上 `--share` 會隱藏手寫備註。轉傳之前，再看一次素材編號和版本名稱。工具只檢查表裡的資料，沒有打開影片，也不能授權剪輯。

### 烘焙課回顧，分派補拍和授權確認

```sh
"$tool" --zh-tw --coverage "$samples/workshop.json"
"$tool" --zh-tw --share --coverage "$samples/workshop.json"
```

`mix@2` 已指定拍攝雙手的畫面，範圍從 2.5 秒到 4.5 秒，含起點、不含終點。其餘兩段需要分開處理。工具會依選取順序先指出第一個缺口 `oven@1`。

- 攝影人員依 `oven@1` 的備註，補拍出爐的麵包放上網架的近景。
- 製作人依 `serve@1` 的備註，查核學員是否同意入鏡，或改選只拍成品的畫面。

這些備註由作者提供。工具無法判定肖像授權，也沒有打開影片確認畫面。第二個命令會省略所有備註，保留兩個待辦編號及診斷位置。

<a name="replay"></a>

### 烘焙課預告，片尾是故意重播的嗎？

```sh
"$tool" --zh-tw --coverage "$samples/replay.json"
"$tool" --zh-tw --share --coverage "$samples/replay.json"
```

片尾的 `ending@1` 下方會提醒你，片頭的 `mix@2` 也用了這個鏡頭。兩段都選了
`hands-camera@1` 從第 2.5 秒到第 4.5 秒的畫面。想讓學員再看一次摺麵糰的手勢，
就保留重播。要是貼錯了，回到原本的對照表，替片尾換個鏡頭。

先處理的還是 `oven@1`。麵包出爐時，鏡頭被擋住了，先問攝影師有沒有拍到別的角度。
分享版會保留重播提示，隱藏工作人員的備註。

工具只比對這份表裡的素材編號、版本和起訖時間，四項都相同才會提示。畫面要不要留，
由你決定。工具不會開啟影片。

<a name="duration-gap"></a>

### 市集短片，確認 15 秒內可以放哪些鏡頭

```sh
"$tool" --zh-tw --plan "$samples/market-recap.json"
"$tool" --zh-tw --plan "$fixtures/planner-v1/conflicting.json"
```

「這版長 13 秒，離 15 秒的目標還差 2 秒。」陶藝師製陶時的手部特寫占 8 秒，成品特寫占 5 秒。
訪談雖然排在優先清單裡，光是訪談的 9 秒加上手部特寫的 8 秒，就超過了 15 秒的上限。
如果訪談一定得留，請先重新選取素材範圍，再排一次鏡頭。短一點也可以的話，這版就能用。

如果目標改成 14.5 秒，同一版就還差 1.5 秒。明細會保留原本的 `29/2 s`。
能在小數點後三位內寫完的秒數才會改用小數，像 `1/3` 秒就保留分數。
要是得先處理缺的鏡頭，待辦清單的「請確認片長」也會列出差距。

<a name="shot-conflicts"></a>

### 這個鏡頭到底要不要用？

執行第二個指令時，工具會先問你要保留還是排除 `opening`。剪輯師手動挑了兩個鏡頭，第二個就是 `opening`，但排除清單裡也有它。畫面上的 `$.brief.manual_selected_asset_ids[1]` 指的就是第二筆。先和剪輯師對照兩份清單，確認要改哪一邊。這次不會排出鏡頭順序，結束碼為 1。

有時候問題出在編號。假設素材清單裡找不到 `tower`，先查編號有沒有打錯，還不能據此判斷檔案遺失。

如果剪輯師把特寫排在開場前，另一條要求卻指定先播開場，就得先決定哪個鏡頭在前。牽涉三個以上的鏡頭時，請沿著清單看一遍，找出哪一步又繞回了第一個鏡頭。

工具會先指出第一個要處理的問題，下面仍列出所有衝突。別的段落要是還缺畫面，提示也會留著。即使加了 `--share`，報告仍會顯示素材編號，轉交前請先看過一遍。

<a name="source-check"></a>

### 社區報導，確定口述和插畫要改哪幾版

```sh
"$tool" --zh-tw --narrative "$fixtures/narrative-v1/n03-author-reviewed-v1.json"
ledger="$fixtures/narrative-v1/n04-revision-history-v1.json"
"$tool" --zh-tw --impact "$ledger" shared-observation-change
"$tool" --zh-tw --impact "$ledger" b-only-detail-change
```

社區電子報要更正一件事。修門那天，究竟是誰鎖緊了鉸鏈上的螺絲？口述稿、遠景和近景都提到這件事。查 `shared-observation-change` 會看到這三個版本當時都受影響，現在也都已引用更正後的 `S02@2`。

為什麼近景還要再看一次？因為後來有人提議把紅傘移到門框後方。查 `b-only-detail-change` 只會列出近景。作者當初在近景採用了紅傘的構想，在遠景則沒採用。請對照近景引用的 `C01@1` 和後來的 `C01@2`，再決定傘要放哪裡。

工具會標明哪些是提供者的描述、哪些是作者的解讀、哪些是創作構想。要確認當天發生了什麼，仍得另外查證。

### 剪輯交付，找出舊審查過期的原因

```sh
p="$fixtures/consumer-sdk-v1/proposal-response.json"
s="$fixtures/openfilm/finite-v1/video-trim.json"
c="$fixtures/story-review-v1/context.json"
"$tool" --zh-tw --review "$p" "$s" "$c"
"$tool" --zh-tw --review "$p" "$s" "$c" --against "$p" "$s" "$samples/next-target.json"
"$tool" --zh-tw --check docs/validation/m4-01-readonly-sdk/baseline-bundle.stdout "$p" "$s" "$c"
```

第一次審查時，在 `--review` 後面依序放提案原檔、專案快照和審查設定檔。工具會在記憶體裡建立審查包。要看換了版本後原本的審查還適不適用，就在 `--against` 後面照同樣順序放新版資料。這裡只把目標版本從 `read-only` 改成 `read-only-next`，原審查包的識別碼仍會保留。

已有審查包就用 `--check`，先放審查包，再放上面三個檔案。舉例來說，工具若讀不到專案快照，請檢查 `--against` 後面的第 2 個檔案。用 `--check` 時，快照排在第 3 個。這種查法只顯示本次選的目標版本，原先的版本只留了摘要值。

請保留 `plan-story` 的原始回應，連最後的換行也要保留。重新排版 JSON 可能使 `artifact` 發生變更。`--plan` 僅預覽另一份獨立請求，不會替換已審查的提案。

如果同事使用 [Node 範例](../typescript-consumer-v1/README.zh-TW.md#用-rust-工具重開審查包)，可以重跑[兩個工具的交接測試](../../docs/validation/m4-client-handoff.zh-TW.md)。請原樣保留提案回應的每個位元組，包括檔尾有沒有換行。審查包要是讀不進來，就還無法判斷原先的審查是否適用。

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

**EX13** 只能告訴你第二筆請求遭拒。看 **EX14**，第一筆有沒有匯入仍不清楚。重啟程式或重新核准，答案也不會改變。請目前負責寫入的人核對第一筆匯入的紀錄。查清楚之前，讓專案維持隔離。別重送、換個名字再試，或用另一個專案的紀錄來推斷結果。

這是[紙上演練](../../docs/validation/m3-06-recovery/README.zh-TW.md)。工具不會檢查專案、判定目前由誰負責寫入或解除鎖定。遇到實際事故時，請私下保留操作識別與證據。

## 檔案、隱私與結束碼

- 繁中請把 `--zh-tw` 放在最前面。要分享時，接著在輸入選項前加上 `--share` 隱藏所有手寫備註。一般模式會將備註加上引號，遇到斜線或反斜線會隱藏整段，以減少意外顯示路徑的機會。因此分數等一般文字也可能被隱藏。其他私人文字可能仍出現在本機。分享前請再確認各種識別碼、版本與摘要值。
- 明確選取一般檔案。檔名以減號開頭時，請加 `./`。工具會跟隨指向一般檔案的符號連結，請使用可信且無人同時替換檔案的本機目錄。工具不會掃描目錄、上傳、存檔、打開媒體或讀取標準輸入。終端機歷史和重新導向的輸出須自行管理。
- 每區最多選一次。`--review` 和 `--check` 擇一。每次執行都會重新核對輸入，失敗時不沿用上一次的結果。
- 結束碼 0 代表檢查完成，包含素材缺漏、未達目標及審查過期。1 代表輸入遭拒或無法顯示，2 代表命令用法有誤，3 代表本機讀寫失敗。多區同時失敗時，優先回報 3。請查看標準輸出中的各區報告。結束碼 0 不提供授權，也不能作為執行剪輯的條件。
