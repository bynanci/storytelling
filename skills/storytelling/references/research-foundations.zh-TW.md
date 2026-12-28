# 研究基礎

[English](research-foundations.md) · 繁體中文

這份選讀書目查核於 2026-11-11，涵蓋讀者怎麼理解故事、作者怎麼做決定、改稿、跨媒體溝通和評估。選文沒有採用系統性回顧的方法。表中前兩欄交代出處和研究範圍，最後一欄是 **Storytelling 團隊從中想到的做法**。這些資料尚不足以證明本技能能改善所有語言或媒介的寫作品質。

寫稿時可搭配[編輯規則](editorial-rules.zh-TW.md)和[工作流程](research-workflows.zh-TW.md)，只看與眼前問題有關的來源。

<a name="證據登錄"></a>

## 查過哪些資料，能用在哪裡？

| 編號和出版資料 | 讀了哪些部分，原研究談什麼 | 寫稿時怎麼用，有哪些限制 |
| --- | --- | --- |
| P01 · Zwaan、Langston、Graesser（1995），*The Construction of Situation Models in Narrative Comprehension: An Event-Indexing Model*，Psychological Science。[DOI](https://doi.org/10.1111/j.1467-9280.1995.tb00513.x) · [出版者摘要](https://www.psychologicalscience.org/journals/psychological-science/j.1467-9280.1995.tb00513.x/) | 摘要。以簡單文字敘事檢驗事件索引模型，透過時間、空間、主角、因果與意圖連結事件。 | 可以從這五個角度看故事接不接得起來。每段不必填滿五欄。作者刻意留白的地方，別替他補一個原因。 |
| P02 · Riedl、Young（2010），*Narrative Planning: Balancing Plot and Character*，JAIR 39，217–268。[論文](https://arxiv.org/abs/1401.3841) · [DOI](https://doi.org/10.1613/jair.2989) | 作者摘要與期刊紀錄。IPOCL 同時處理因果推進與角色目標，評估涉及角色意圖的理解。arXiv 於 2014 年存入；期刊論文出版於 2010 年。 | 分清角色想做什麼、作者想說什麼，以及觀眾已經知道什麼。故事適合用目標推進，再採用這個做法。符號規劃本身無法證明觀眾會有什麼感受。 |
| P03 · Segel、Heer（2010），*Narrative Visualization: Telling Stories with Data*，IEEE TVCG。[作者頁面](https://idl.uw.edu/papers/narrative) · [DOI](https://doi.org/10.1109/TVCG.2010.179) | 作者摘要與敘事視覺化的設計空間說明，描述作者引導與讀者探索。 | 寫下讀者第一眼會注意什麼，以及接下來可以自己探索哪些地方。換成海報、聲音或影片，效果還得再試。 |
| P04 · Lee、Liang、Yang（2022），*CoAuthor: Designing a Human-AI Collaborative Writing Dataset for Exploring Language Model Capabilities*，CHI。[論文](https://arxiv.org/abs/2201.06796) · [專案](https://coauthor.stanford.edu/) | 專案說明與摘要。資料集記錄 63 位作者、1,445 次英文寫作，含要求、採用、駁回與修改建議。 | 分開記下 AI 的提議和作者的決定。有人採用建議，還看不出他滿不滿意、作品有沒有變好，也無法確認他的身分。 |
| P05 · Masson、Zhao、Chevalier（2025），*Visual Story-Writing: Writing by Manipulating Visual Representations of Stories*，UIST。[作者論文](https://damienmasson.com/pdfs/visualstorywriting.pdf) · [DOI](https://doi.org/10.1145/3746059.3747758) | 摘要與第 5–7 節。兩次原型研究分別檢視規劃／審閱（12 人）與創作（8 人）；視覺表示協助定位與追蹤故事元素。研究一未確立顯著的認知負荷降低。 | 可以把哪些地方要跟著改畫成一張圖，再對照真正改完的稿子。畫圖能不能省力、對這個專案的交接有沒有幫助，還要另外驗證。 |
| P06 · Yang、Klein、Peng、Tian（2023），*DOC: Improving Long Story Coherence With Detailed Outline Control*，ACL。[論文](https://aclanthology.org/2023.acl-long.190/) | 出版者摘要。針對自動產生的長篇故事，以詳細階層大綱與控制器對照特定基準。 | 寫長篇時，先列簡短大綱，再看每一段是否符合選定的情節。短故事可以直接寫。論文量到的效果不能直接套到這項技能。 |
| P07 · Min 等（2023），*FActScore: Fine-grained Atomic Evaluation of Factual Precision in Long Form Text Generation*，EMNLP。[論文](https://aclanthology.org/2023.emnlp-main.741/) | 出版者摘要。以參考知識來源，評估模型生成傳記中的原子事實支持。 | 把文案裡的幾個說法拆開，逐項審。先找出處，再看原文能不能支持這句話。這裡採用人工核對表，沒有實作 FActScore，也沒有產生它的基準分數。 |
| P08 · Amershi 等（2019），*Guidelines for Human-AI Interaction*，CHI。[作者頁面](https://www.microsoft.com/en-us/research/publication/guidelines-for-human-ai-interaction/) · [DOI](https://doi.org/10.1145/3290605.3300233) | 作者摘要。18 項準則經多輪評估，其中包含 49 位實務工作者檢視 20 項 AI 產品。 | 說清楚工具的限制，讓作者有機會更正或拒絕。這些做法用來設計互動，無法證明作品的文學品質。 |
| P09 · Mayer、Moreno（2003），*Nine Ways to Reduce Cognitive Load in Multimedia Learning*，Educational Psychologist 38(1)，43–52。[出版者](https://www.tandfonline.com/doi/abs/10.1207/S15326985EP3801_6) · [DOI](https://doi.org/10.1207/S15326985EP3801_6) | 透過搜尋查閱出版者摘要；直接頁面回傳 403。討論多媒體教學中的有限處理容量與超載。 | 準備教材時，聽聽旁白和音效會不會搶走畫面的重點。這篇研究沒有規定每個鏡頭要幾秒、配樂要多密，也沒有要求拿掉字幕。無障礙需求照常保留。 |
| P10 · Zheng 等（2023），*Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena*，NeurIPS Datasets and Benchmarks。[論文 v4](https://arxiv.org/abs/2306.05685v4) | 作者摘要。聊天助理評估發現位置、冗長與自我偏好，以及推理限制。 | 請模型找出可能有問題的地方，比較時交換 A、B 的先後順序。模型的回覆不能算成讀者參與，也證明不了情緒效果。 |
| P11 · Mokhov、Mitchell、Peyton Jones（2018），*Build Systems à la Carte*，ICFP。[作者頁面](https://www.microsoft.com/en-us/research/publication/build-systems-la-carte/) · [DOI](https://doi.org/10.1145/3236774) | 作者與會議摘要、早期手稿導論。框架分開排程與是否重建的判斷。 | 先找哪些步驟受影響，再決定要重新驗證哪裡。登記過的引用只能幫忙查表上看得見的部分，沒寫明的關聯還得靠人讀出來。這裡借用軟體工程的思路，並未用它研究敘事。 |
| S01 · Moreau、Missier 編（2013），*PROV-DM: The PROV Data Model*。[W3C Recommendation](https://www.w3.org/TR/prov-dm/) | 摘要，以及實體／活動／代理者、衍生與修訂定義。**這是標準，不是研究論文。** | 分開記錄資料從哪裡來、經過哪些處理、由誰負責。填了來源，仍要另查真實性、權限和身分。本專案尚未聲稱採用 PROV 序列化或符合 PROV 標準。 |

## 這些來源不支持的推論

- 三幕劇、英雄旅程、衝突、圓滿結局和固定的情緒曲線都可以選。每份作品要用哪些手法，由作者決定。
- 讀者有什麼感受、看懂了多少，得聽他們怎麼說。光看情緒分數和表格填得齊不齊，回答不了這兩個問題。
- 分開看事件先後、揭曉順序和工作步驟。現有規劃工具只有在排工作時，才要求用有向無環圖（DAG）。
- 手邊少了製作某種成品的工具，無法據此斷定 Rust 做不到。分別列出資料格式能描述什麼、程式已支援哪些指令，以及還能用哪些外部工具。
- 論文能公開查閱，全文、圖片、資料集、模型權重或參考程式仍有各自的授權。套件只收原創摘要和模擬範例。日後要收錄其他內容時，逐項核對使用許可。

## 新增或修訂證據

留下篇名、作者、出版年、會議或期刊、原始網址或 DOI、查閱段落和存取限制。交代原本的任務和研究對象、適用的規則、反例和本專案的評估。分清理論、設計空間研究、實證結果、標準和工程上的類比。若兩份研究結論不同，兩份都留，再看哪一份更符合需要。

研究能幫我們提出值得試的問題。這套做法有沒有幫到預期的使用者，還得看他們實際使用的情況。
