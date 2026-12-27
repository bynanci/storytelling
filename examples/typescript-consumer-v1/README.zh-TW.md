<!-- SPDX-License-Identifier: MIT -->
# Node.js 唯讀 Storytelling 用戶端

[English](README.md) · [可執行範例](example.mjs) · [公開型別](src/views.ts) · [驗證記錄](../../docs/validation/m4-02-transport.zh-TW.md)

用這個本機範例找出需要重審的稿件、列出缺少的鏡頭，或檢查已保存的粗剪是否仍對應目前的目標版本。每次呼叫都會透過新的本機子程序使用 Rust SDK。它不會開啟剪輯軟體、讀取媒體或授予寫入權限。

## 跑一次範例

從全新簽出的專案根目錄開始。使用 Rust 1.89.0、Node.js 22.20.0 或 24.22.1 與 npm，讓 Cargo 和 npm 取得鎖定版本的依賴，並保留預設的 Cargo 輸出目錄。額外建置的 Rust 範例只供測試對照使用。

```sh
cargo build --locked -p storytelling-cli --features readonly-transport --bin storytelling --example readonly_reference
npm ci --ignore-scripts --no-audit --no-fund --prefix examples/typescript-consumer-v1
npm test --prefix examples/typescript-consumer-v1
npm run example --prefix examples/typescript-consumer-v1 -- "$PWD/target/debug/storytelling"
```

Windows 請執行前三行，再以 PowerShell 跑最後一步。

```powershell
npm run example --prefix examples/typescript-consumer-v1 -- (Resolve-Path ./target/debug/storytelling.exe).Path
```

輸出使用**彼此獨立的合成案例**。缺鏡頭的案例會停下來，不會自行補畫面或送進規劃器。

| 情境 | 判讀與下一步 |
| --- | --- |
| 社區電子報 | `door-repair` 的一項共同觀察改動會影響三種稿件。採用現有圖片前，先重看 `illustration-close`。 |
| 補拍清單 | `S03` 缺少對應素材，安排補拍或調整選取。另一筆錯誤區間會回傳 `video_coverage.invalid_range`，位置為 `$.mappings[0].source_range.end`。 |
| 粗剪交接 | 保存同一次準備得到的提案、OTIO 與審查包。初次查核相符，改動目標版本後會列出 `context.target_revision`。應重新審查，仍不能執行剪輯。 |

## 用 Rust 工具重開審查包

完成上述建置後，在專案根目錄執行以下兩行，使用 Cargo 預設的輸出目錄。

```sh
cargo build --locked --manifest-path examples/consumer-sdk-v1/Cargo.toml --bin storytelling-handoff
node --test examples/typescript-consumer-v1/handoff.test.mjs
```

[交接測試](handoff.test.mjs)會把合成審查包交給 [Rust 交接工具](../consumer-sdk-v1/HANDOFF.zh-TW.md)。測試會建立臨時副本，結束時刪除。因為需要額外的執行檔，這一步與 `npm test` 分開，六個 SDK 工作都會執行兩者。測試分別使用 CLI 保存的提案和 Node 新產生的提案，兩者都要保留原始位元組。目標版本改變會讓審查過期，提案多一個換行會改變交付內容，包內的 OTIO 損壞則會被拒絕。[交接驗證紀錄](../../docs/validation/m4-client-handoff.zh-TW.md)也涵蓋烘焙課補拍和獨立的市集短片。

## 呼叫本機套件

這個未發布的 ESM 範例包含自己的型別宣告。先建置套件，`npm test` 已包含這一步。套件內可直接用名稱匯入，其他本機專案可指向此目錄。

```ts
import { createReadonlyClientV1 } from 'storytelling-readonly-example';

export async function inspect(executable: string, bytes: Uint8Array, signal: AbortSignal) {
  const made = createReadonlyClientV1({ executable, timeoutMs: 30_000 });
  if (!made.ok) return made.error.code;
  const result = await made.client.videoCoverage(bytes, { signal });
  if (!result.ok) return result.error.code;
  return result.value.mappings.filter((m) => m.status === 'unresolved');
}
```

在應用程式設定中選擇**可信任的本機執行檔絕對路徑**，Windows 需包含磁碟機代號。不要從故事文件取得路徑。呼叫端負責選擇並限量讀入來源。用戶端會在啟動子程序前複製一般 `Uint8Array`，拒絕共用或已分離的記憶體。每個實例同時只能處理一筆，忙碌時回傳 `client.busy`。預設時限為 30 秒，可設為 1 至 120,000 毫秒。若無法確認子程序結束，該實例會保持鎖定直到觀察到退出。

| 相容性項目 | 適用範圍 |
| --- | --- |
| 本機程序 | 開啟 `readonly-transport` 才支援 `storytelling sdk-readonly-v1`。固定參數，不經 shell。 |
| 封裝 | `storytelling.readonly`、STRO wire 1、Rust `consumer_v1` facade 1。每次回應均檢查 V1 檢視型別。 |
| 文件 | 支援既有第 1 版輸入。欄位與第一項錯誤由原 SDK 判定。 |
| 設定檔 | `storytelling.narrative-video-coverage.v1`、`storytelling.fixed-window-planner.v1`、`storytelling.planner-otio-visual-ticks.v1` |
| 版本資訊 | 保留套件與編譯器原字串。編譯器改版可能使審查過期。無法辨識的通訊、介面、檢視或輸出設定檔版本會被拒絕。 |
| 大小 | 標頭 16 KiB，含封裝的請求 16 MiB、回應 64 MiB。程序實際記憶體用量可能更高。 |

用 `describe` 查能力、`validatePlan` 驗證計畫、`renderNarrative` 讀稿件，並用 `trackRevisions`、`queryImpact` 與 `videoCoverage` 追查版本與鏡頭。成功呼叫 `planStory` 後，保存一次 `value.proposalResponse`，原樣交給 `prepareStoryReview` 和 `checkStoryReview`。外部提案也要保留原始位元組，包括末尾換行。重新編碼可能改變識別值。讀取位元組會得到副本。可攜的審查資料仍須交回後端查核。

先檢查 `ok`，再讀錯誤層。介面拒絕輸入時，`domain` 保留原始代碼、可為空的位置及可取得的詳情位元組。`transport` 表示程序回傳結構化拒絕，`client` 會附清理狀態。即使呼叫成功，素材仍可能不足或審查已過期。沒有核准、寫入、重試或復原剪輯的入口。

詳見[採用的協定](../../docs/proposals/m4-02-readonly-transport/protocol.md)與[決議紀錄](../../docs/validation/m4-02-transport-g2.md)。
