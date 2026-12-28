# 在專案中使用 Storytelling

[English](PLATFORMS.md) · [繁體中文首頁](../README.zh-TW.md)

Storytelling 可在代理程式、一般對話或本機使用。代理程式是能載入指令並呼叫工具的應用程式。Skill 是一份含指引、範例與選用腳本的資料夾。[Skill 原始檔](../skills/storytelling)

<a id="source-checkout"></a>

## 已開啟原始碼，Codex 卻找不到 Storytelling

如果你把 Skill 裝在別的專案，請先[核對那份副本](#copy-lifecycle)。要修改 Storytelling 本身，請到專案根目錄執行下列指令。這幾項檢查都能離線進行。

```sh
git rev-parse --is-inside-work-tree &&
  git rev-parse --short HEAD &&
  git ls-files --error-unmatch -- scripts/test_skill_distribution.py \
    skills/storytelling/SKILL.md .agents/skills/storytelling
```

1. **找不到 Git 專案，或缺了檔案。** 即使已登入 GitHub，也要確認這個任務開啟的是哪個專案、哪個版本。如果工作區是空的，請在原任務選好程式碼庫，套用後再檢查一次。舊版可能還沒有下方的測試。
2. **版本正確，三個路徑也都列出來了。** 用 Python 3 單獨檢查 Codex 讀取指引的路徑。這一步不必安裝 npm 套件，也不會啟動 Codex。

```sh
python3 -B scripts/test_skill_distribution.py SourceCheckoutTest.test_codex_source_link -v
```

| 看到的結果 | 下一步 |
| --- | --- |
| 執行一項測試，顯示 `OK`，沒有跳過 | 連結指向原始碼裡的 Skill 目錄，裡面有中英文兩份指引。在 Codex 輸入 `/skills`，找到 Storytelling 後，再用 `$storytelling` 試寫一段。 |
| 缺少檔案，或連結指錯地方 | 先檢查本機有哪些改動。`.agents/skills/storytelling` 應指向 `../../skills/storytelling`。保留自己的修改後，再從選定的版本還原檔案。 |
| Windows 顯示 `skipped` | Git 把連結存成了文字檔，這次沒驗到連結。請到另一個專案加上 `--copy` 安裝。 |

這項測試只會核對檔案和連結。帳號權限和 Codex 能否載入指引，都要另外確認。

## 用 npx 安裝

在要使用 Skill 的專案根目錄執行。安裝工具需要 Node.js 22.20 以上版本。[安裝工具說明](https://github.com/vercel-labs/skills/blob/main/docs/commands.md)

```sh
npx skills add bynanci/storytelling --skill storytelling -a codex claude-code
npx skills list
```

清單應顯示 `storytelling`。請依安裝目標選用參數。

| 目標 | 參數 |
| --- | --- |
| 只安裝到 Codex 或 Claude Code | 使用 `-a codex` 或 `-a claude-code`。 |
| 互動選擇代理程式 | 省略 `-a` 與代理程式名稱。 |
| 安裝到使用者目錄 | 加上 `-g`。 |
| 專案無法使用符號連結 | 在 `add` 指令加上 `--copy`。 |

## 用 npm 固定版本

在有 `package.json` 的專案執行下列指令。第一行從 GitHub 安裝套件。第二行將 Skill 複製到指定的代理程式目錄。

```sh
npm install -D github:bynanci/storytelling
npx skills add ./node_modules/@bynanci/storytelling/skills/storytelling --skill storytelling -a codex claude-code --copy -y
```

1. 執行 `npx skills list`。確認清單列出 `storytelling`。
2. 提交 `package.json` 與 `package-lock.json`。團隊成員可依鎖定檔還原同一版。
3. 已安裝時，請先[檢查副本](#copy-lifecycle)，再更新或還原。

只需閱讀指引或執行 Python 腳本時，第一行即可。Rust 命令列工具須從原始碼另行建置。現行安裝範例使用 GitHub 來源。維護者發布到 npm 登錄檔後，才可用套件名稱直接安裝。

<a id="copy-lifecycle"></a>

### 更新、還原或移除專案副本

團隊可能已安裝新套件，開啟代理程式卻仍看到舊提示。使用 `--copy` 時，Codex 與 Claude Code 各自讀取獨立目錄。開發版本的版本號可能相同，須核對實際內容。

1. **變更前**記錄核准的 Git 提交，保存配對的 `package.json`、`package-lock.json` 和套件來源。將兩份 Skill 目錄備份到代理程式不會掃描的位置。保留專案資料和本機修改。在 POSIX 環境比對副本與已安裝的依賴。

   ```sh
   skill=node_modules/@bynanci/storytelling/skills/storytelling
   diff -qr "$skill/." .agents/skills/storytelling/.
   diff -qr "$skill/." .claude/skills/storytelling/.
   ```

   若原本的目錄遺失、由多人共用、使用符號連結或有本機修改，請先停止並與負責人核對。這裡示範兩份已核對的專案副本。未安裝的目標略過即可。
2. **更新**到專案核准的套件提交，檢閱鎖定檔差異，再對原本的目標重跑上方 `skills add` 複製步驟。重新比對各個目錄。內容一致時不會輸出差異。
3. **還原**時另開乾淨的工作副本，將配對的套件描述與鎖定檔一起還原，確認原始套件來源仍可用，再執行 `npm ci`。此命令會替換該工作副本的 `node_modules`。覆蓋代理程式副本前先核對它們與即將換下的版本是否相符。從還原後的依賴重新複製並比對兩個目錄。
4. **移除** npm 依賴時執行 `npm uninstall --save-dev @bynanci/storytelling`，檢閱兩個套件檔案的變更。代理程式的獨立副本仍會保留。若也要停用，僅將已核對的 Storytelling 目錄移至掃描範圍外的備份位置，再確認專案的 Skill 清單。保留其他 Skill、共用設定與專案檔案。

[開發版演練](validation/sk-d01-copy-lifecycle.zh-TW.md)在臨時專案使用本機封裝檔，範圍限於專案副本。帳號層級安裝與下方的連結同步方式均另行處理。

### 從 npm 依賴同步（選用）

若專案尚未安裝 Storytelling，可改用預覽版同步指令。先執行上節的 `npm install`。接著執行下列指令，以連結取代副本。舊有的 `skills add` 安裝會優先載入。[同步指令說明](https://github.com/vercel-labs/skills/blob/main/docs/commands.md#skills-experimental_sync)

```sh
npx --yes skills@1.8.1 experimental_sync --include @bynanci/storytelling --no-remote -a codex claude-code -y
```

這個範例指定工具版本、套件與代理程式。`--no-remote` 會略過遠端 Skill 宣告。請同時提交 `skills-lock.json` 與 npm 鎖定檔。在乾淨的持續整合（CI）環境先執行 `npm ci`。再執行同一條同步指令，並加上 `--frozen-lockfile`。

## 平台路徑與手動安裝

手動安裝時，請複製整個 `skills/storytelling/` 資料夾。專案路徑從使用專案的根目錄起算。`~` 代表使用者的家目錄。目的地已有同名資料夾時，請先比對內容。

| 平台 | 專案路徑 | 使用者路徑 | 啟用方式 |
| --- | --- | --- | --- |
| Codex | `.agents/skills/storytelling/` | `~/.agents/skills/storytelling/` | 在 `/skills` 選取 Skill。也可輸入 `$storytelling` 與需求。[官方說明](https://developers.openai.com/codex/skills/) |
| Claude Code | `.claude/skills/storytelling/` | `~/.claude/skills/storytelling/` | 用 `/skills` 檢查清單。輸入 `/storytelling` 與需求。[官方說明](https://code.claude.com/docs/en/skills) |
| Gemini CLI | `.gemini/skills/storytelling/` 或 `.agents/skills/storytelling/` | `~/.gemini/skills/storytelling/` 或 `~/.agents/skills/storytelling/` | 在受信任的工作區執行 `/skills list`。手動複製後執行 `/skills reload`。用自然語言指定 Storytelling。[官方說明](https://geminicli.com/docs/cli/using-agent-skills/) |
| Claude 網頁版 | 使用帳號設定 | 使用帳號設定 | 開啟 **Customize → Skills → + → Create skill → Upload a skill**。上傳 ZIP 後啟用。帳號需能使用 Skills 與程式碼執行。組織設定可能限制存取。[官方說明](https://support.claude.com/en/articles/12512180-use-skills-in-claude) |

在 Storytelling 原始碼目錄工作時，請先[檢查 Codex 使用的連結](#source-checkout)。

Claude 網頁版需要 ZIP 壓縮檔。請只壓縮 `storytelling` 資料夾。開啟 ZIP，確認第一層為 `storytelling/`。其中應包含 `SKILL.md`、`references/` 與 `scripts/`。[ZIP 格式說明](https://support.claude.com/en/articles/12512198-how-to-create-custom-skills)

在原始碼根目錄，可用下列 POSIX shell 指令封裝已提交的版本。若 ZIP 已存在，指令會拒絕覆寫。

```sh
(set -C; git archive --format=zip --prefix=storytelling/ HEAD:skills/storytelling > storytelling-skill.zip)
```

## 試用一次

> 兩個鄰居一起修好了門。請寫一段適合分享的口述，再提供兩種海報構圖。第二種構圖可以加上一把想像的紅傘。

應取得一份口述與兩種構圖。只有第二種構圖可以出現紅傘。不同平台的措辭可能不同。[更多案例](../skills/storytelling/references/examples.zh-TW.md)

## 獨立使用

| 用途 | 操作方式 |
| --- | --- |
| 人工創作或一般對話 | 閱讀與媒介相符的段落。把素材和指引交給對話工具，或自行起草。[Skill 指引](../skills/storytelling/SKILL.zh-TW.md) · [多步驟流程](../skills/storytelling/references/graph-loops.zh-TW.md) |
| 檢查工作順序 | 用 Python 3 執行規劃腳本。從標準輸入提供 JSON。追蹤檢查腳本可比對執行順序與記錄的結果。兩支腳本都可離線執行。[規劃腳本](../skills/storytelling/scripts/graph_plan.py) · [追蹤檢查腳本](../skills/storytelling/scripts/check_trace.py) |
| 檢查影片計畫 | 從原始碼根目錄執行 `cargo run --locked -p storytelling-cli -- validate examples/minimal-plan.json`。這份範例使用原生計畫格式。快照匯入與時間軸交換使用不同的輸入。[命令列指南](CLI_GUIDE.zh-TW.md) |

## 驗證範圍

| 項目 | 目前的證據 |
| --- | --- |
| 套件與安裝 | 測試會比對套件內容與原始檔。測試涵蓋 npx 與 npm 兩種安裝方式，以及依鎖定檔重播的預覽同步。目標目錄包括 Codex 與 Claude Code。 |
| 代理程式啟用 | 已在乾淨專案中測試 Codex 能否找到複製的 Skill。Claude Code、Gemini CLI 與 Claude 網頁版的使用方式依官方文件整理。安裝後請使用上方請求實測。 |
| 本機工具 | 專案 CI 會執行 Python 腳本與 Rust 命令列檢查。作品的措辭與品質仍受平台模型影響。 |

[Codex 探索測試](https://github.com/bynanci/storytelling/pull/58) · [CI 工作流程](https://github.com/bynanci/storytelling/actions/workflows/ci.yml) · [Agent Skills 規格](https://agentskills.io/specification)
