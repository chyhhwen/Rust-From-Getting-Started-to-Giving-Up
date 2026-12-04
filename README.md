# Rust 從入門到放棄：30 天學會 Rust（以 Yarncat 為教材）

每天約 1 小時、共 30 天的 Rust 入門課程。課程以桌寵程式 [Yarncat（毛球貓）](https://github.com/chyhhwen/Yarncat) 的原始碼為對照教材，從安裝 Cargo 一路學到並行、測試與 I/O，最後兩天做結業專題，並在真正的 Yarncat 專案裡加上一個新功能。

## 事前準備

1. 到 [rustup.rs](https://rustup.rs) 安裝 Rust。Windows 請一併安裝「Visual Studio C++ Build Tools」。
2. 確認版本：

   ```text
   rustc --version
   cargo --version
   ```

3. 下載這個 repo，從 [Day 1](day01/README.md) 開始讀。

## 怎麼使用

整個 repo 是一個 Cargo workspace，每一天（`day01`～`day30`）都是一個獨立的套件：

```text
day05/
├─ README.md       ← 當天的課程內容
├─ Cargo.toml
├─ src/bin/q1.rs   ← 你的練習檔：把 todo!() 換成你的程式碼
└─ examples/q1.rs  ← 參考解答
```

先進到某一天的資料夾再執行：

```text
cd day05
cargo run --bin q1        # 跑你自己寫的練習
cargo run --example q1    # 跑參考解答
```

想一次檢查 30 天的程式都能編譯，在 repo 根目錄執行：

```text
cargo check --workspace --all-targets
```

> 請不要在根目錄用 `cargo build` 一次編譯全部：每一天都有叫 `q1` 的執行檔，會互相覆蓋。

例外：

- **Day 13** 的題目是多檔案模組，練習檔在 `src/bin/q1/main.rs` 等資料夾裡，執行指令一樣是 `cargo run --bin q1`。
- **Day 29** 是一個完整的命令列專案：練習在 `day29/`，參考解答在 `day29/solution/`，用 `cargo run -- …` 與 `cargo test` 執行。
- **Day 30** 只有題 1、題 2，真正的修改要在 Yarncat 專案裡完成，參考解答是 `day30/yarncat-patch/` 裡的 patch 檔。

## 課程大綱

### 第一週：打地基

| 天 | 主題 |
| --- | --- |
| [Day 1](day01/README.md) | 安裝、Cargo 與第一支程式 |
| [Day 2](day02/README.md) | 變數、可變性與常數 |
| [Day 3](day03/README.md) | 數字型別與轉型 |
| [Day 4](day04/README.md) | tuple、陣列與型別別名 |
| [Day 5](day05/README.md) | 函式與表達式 |
| [Day 6](day06/README.md) | 流程控制 |
| [Day 7](day07/README.md) | 所有權（本週核心） |

### 第二週：用型別說話

| 天 | 主題 |
| --- | --- |
| [Day 8](day08/README.md) | 借用與參照 |
| [Day 9](day09/README.md) | 字串與 slice |
| [Day 10](day10/README.md) | struct 與 impl |
| [Day 11](day11/README.md) | enum 與 Option |
| [Day 12](day12/README.md) | match 與模式 |
| [Day 13](day13/README.md) | 模組與可見性 |
| [Day 14](day14/README.md) | 集合：Vec、HashMap、BTreeMap、HashSet |

### 第三週：寫出可靠又好讀的程式

| 天 | 主題 |
| --- | --- |
| [Day 15](day15/README.md) | Result 與 `?` 運算子 |
| [Day 16](day16/README.md) | Option／Result 的組合子 |
| [Day 17](day17/README.md) | 泛型 |
| [Day 18](day18/README.md) | trait 與 derive |
| [Day 19](day19/README.md) | 生命週期 |
| [Day 20](day20/README.md) | 閉包 |
| [Day 21](day21/README.md) | 迭代器 |

### 第四週：並行、測試與真實世界

| 天 | 主題 |
| --- | --- |
| [Day 22](day22/README.md) | 智慧指標：Box、Rc、Arc |
| [Day 23](day23/README.md) | Mutex 與共享狀態 |
| [Day 24](day24/README.md) | 執行緒與原子型別 |
| [Day 25](day25/README.md) | channel 與訊息傳遞 |
| [Day 26](day26/README.md) | 測試 |
| [Day 27](day27/README.md) | 檔案與網路 I/O |
| [Day 28](day28/README.md) | 巨集、屬性、條件編譯與 unsafe |

### 結業專題

| 天 | 主題 |
| --- | --- |
| [Day 29](day29/README.md) | 專題（上）：貓咪日記命令列工具 |
| [Day 30](day30/README.md) | 專題（下）：替毛球貓加一個新功能 |

## 學習建議

- 先自己寫，卡住超過 15 分鐘再看解答；看完把解答關掉，自己重寫一次。
- 還沒寫的練習檔執行時會停在 `todo!()` 並印出 `not yet implemented`，這是正常的。
- 遇到編譯錯誤，從第一個錯誤開始讀，`help:` 那段通常就是解法。

## 授權

本專案以 [Apache License 2.0](LICENSE) 授權。
