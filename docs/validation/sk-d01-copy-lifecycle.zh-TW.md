<!-- SPDX-License-Identifier: MIT -->
# SK-D01 · 為什麼仍看到舊提示？

[English](sk-d01-copy-lifecycle.md) · [操作步驟](../PLATFORMS.zh-TW.md#copy-lifecycle) · [#113](https://github.com/bynanci/storytelling/issues/113)

團隊把 Skill 當作 npm 開發依賴，並為 Codex 和 Claude Code 各啟用一份副本。製作人更新套件後，剪輯師可能仍看到舊指引。先比對完整目錄，再決定是否換掉副本。

## 演練步驟與結果

從專案根目錄執行 `bash scripts/test_skills_cli.sh`。既有測試會用 npx 執行 `skills@1.8.1`，可能需要下載安裝工具。套件變更使用本機封裝檔與 npm 離線命令。測試不啟動代理程式、不存取個人安裝目錄，也不發布套件。

1. A 來自目前的原始碼。B 僅在臨時封裝目錄的 `SKILL.md` 增加一行，開發版號相同。粗剪筆記只存在測試專案。
2. 安裝 B 後，確認依賴符合 B，兩份代理程式副本仍符合 A。[修正前的檢查](https://github.com/bynanci/storytelling/actions/runs/52100076770/job/161098706456)在 `6e8569b` 發現 Codex 的副本與 B 不同，命令遇到第一個差異就停止。
3. [明確更新副本後](https://github.com/bynanci/storytelling/actions/runs/52100468879/job/161100088753)，`64db7f4` 的兩份副本都符合 B。還原 A 的套件描述與鎖定檔並執行 `npm ci`，依賴回到 A，兩份副本仍是 B。再次更新後兩份副本都回到 A，鎖定檔與原始內容逐位元組相同。
4. 移除依賴後，套件目錄、描述檔的開發依賴項目與鎖定檔的套件紀錄均已移除。兩份副本仍符合 A。測試只移動這兩個目錄，核對移出的內容與粗剪筆記。原有的預覽同步也通過鎖定檔重播檢查。

[這份測試](../../scripts/test_skills_cli.sh)使用託管 Linux 與 Node 24.22.1。兩份套件都是本機演練資料。歷代候選版、其他平台、帳號層級安裝、連結目錄還原、代理程式重新載入、乾淨工作站及使用者專案回復均未驗證。這是開發版證據，#112 與 G5 仍待驗收。
