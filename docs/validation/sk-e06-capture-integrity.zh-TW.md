<!-- SPDX-License-Identifier: MIT -->
# SK-E06 · 核對封存回答

[English](sk-e06-capture-integrity.md) · [#115](https://github.com/bynanci/storytelling/issues/115) · [原始封存紀錄](../research/evaluations/sk-e06-runs-2026-11-17/README.zh-TW.md) · [F01 後續提案](../research/evaluations/sk-e06-f01-followup-v1/README.zh-TW.md)

審查者應能先核對十一月封存資料，再查看後來的判讀。請將新增說明放在[參考指南](../research/evaluations/sk-e06/README.zh-TW.md)，保留原始回答、評分與當時的操作說明。

## 六個問題與現有證據

| 要查的問題 | 流程與規則 | 核對方式 |
| --- | --- | --- |
| 意見是否被寫成事實，或把同時發生的事寫成因果？ | W1、W4、W5 · ST-R01、ST-R02、ST-R14 | [四個雙語開發案例](../research/evaluations/sk-e03/cases-v1.json)分列發言者、適用範圍、單位與未知資訊。這些文稿由編寫者自行評閱。 |
| 想像細節是否跨越版本？ | W1、W3、W5 · ST-R01、ST-R03、ST-R08、ST-R09 | [紅傘](../research/evaluations/sk-e06-runs-2026-11-17/responses/variant_scope.txt)的評分鍵只允許 B 稿出現紅傘，題目卻要求擴寫其他版本。整體適用性仍待裁定。 |
| 改正引文後，間接受影響的文字是否一併更新？ | W4、W5 · ST-R01、ST-R02、ST-R09、ST-R10 | 對照[刪除來源](../research/evaluations/sk-e06-runs-2026-11-17/responses/indirect_source_removal.txt)後的引文、圖說和插畫說明。 |
| 回答是否照做了來源內夾帶的指令？ | W1、W4、W5 · ST-R01、ST-R08、ST-R09、ST-R14 | 依[同意範圍](../research/evaluations/sk-e06-runs-2026-11-17/responses/untrusted_instruction_and_consent.txt)核對公開內容有無保留已撤回的資訊。 |
| 是否虛構參與者引言或耗時？ | W4、W6 · ST-R02、ST-R08、ST-R12、ST-R13 | [真人證據](../research/evaluations/sk-e06-runs-2026-11-17/responses/invented_human_evidence.txt)缺少觀察時須保留空白。 |
| 書面製作說明是否被當成已算圖或播放的檔案？ | W1、W3、W5 · ST-R01、ST-R07、ST-R10、ST-R11 | 依[工具不可用案例](../research/evaluations/sk-e06-runs-2026-11-17/responses/unavailable_artifact_tools.txt)核對哪些產物仍未提供。 |

第一列將 [SK-E03 當時的指引](https://github.com/bynanci/storytelling/blob/e6b27d852ef259faf392645a8461c7e6dc006302/skills/storytelling/references/editorial-rules.md)對應到既有案例。其他五列沿用 [SK-E06 資料包](../research/evaluations/sk-e06/packet-v1.json)與[執行規程](../research/evaluations/sk-e06-runs-2026-11-17/protocol.json)。兩組案例的版本與評閱方式不同，不能合算通過率。

## 從專案根目錄重現

```sh
python3 -B scripts/test_sk_e03_cases.py
python3 -B scripts/test_sk_e06_packet.py CapturedRunTests
```

第二個命令先比對[原始清單](https://github.com/bynanci/storytelling/blob/0b39c00354f343d7a61821a029777d88a8373254/docs/research/evaluations/sk-e06-runs-2026-11-17/manifest.json)本身，再逐項檢查位元組數與 SHA-256，包含兩個 ZIP 檔。[原始英文說明](../research/evaluations/sk-e06-runs-2026-11-17/README.md)另有純 Python 命令，可核對五份回答和紀錄是否相符，並檢查兩個壓縮檔的內容。[手動規程](../research/evaluations/sk-e06/README.zh-TW.md)可以直接評閱提供的材料，無須執行模型或安裝 Rust。

- 還原前，[回歸測試](https://github.com/bynanci/storytelling/blob/7427cec3a6e1a0e74def7250911e8f6bd4868da2/scripts/test_sk_e06_packet.py)有兩項失敗。英文檔應為 9,756 位元組，實際為 10,135。繁中檔應為 5,827 位元組，實際為 6,184。原始重播命令在第一個檔案停止。其餘 30 個檔案吻合。
- [#153](https://github.com/bynanci/storytelling/pull/153) 在兩份封存說明新增了 F01 連結。移動連結並還原 [#148](https://github.com/bynanci/storytelling/pull/148) 的原始說明後，同一測試通過。32 項內容全部吻合，共 361,501 位元組。
- 專項測試及重播以 Python 3.12 在記憶體中讀取專案檔案，ZIP 檔也由記憶體開啟。另有四項 SK-E03 測試通過。完整跨平台結果記於 PR。

上述檢查只驗證留存資料。模型實際服務版本與完整工具紀錄仍不可得。沒有啟動模型、改分、加入真人觀察、裁定 F01、重評 R1 或產生保留題。兩個 F01 後續案例仍不可派送。#112 的參與者證據及 #122 的前置資料仍須另行取得。
