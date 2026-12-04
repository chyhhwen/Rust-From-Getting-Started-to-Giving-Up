# Day 29｜專題（上）：貓咪日記命令列工具

[← Day 28](../day28/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 30 →](../day30/README.md)

> 結業專題　·　預計 1～2 小時

## 今天的目標

- 寫一支真的能用的命令列工具 `diary`，讀寫跟 Yarncat 一模一樣格式的 `diary.json`。
- 練習把程式分成「純邏輯」（`src/lib.rs`）和「跟外面打交道」（`src/main.rs`）兩層。
- 把前 28 天學到的東西串起來用一次。

## 生活小故事：貓保母的記帳本

小明要出差一個禮拜，請鄰居小美當毛球的貓保母。小美很細心，準備了一本記帳本，每天記下：今天摸了毛球幾次、陪牠玩雷射光玩了幾秒、牠躲進紙箱嚇人幾次。每一頁的標題是日期，同一天如果來了兩次，就把數字加在同一頁；本子只有 30 頁，寫滿了就撕掉最舊的那頁。

小明回來後，想一眼看到「這週總共被摸了幾次」，可是一頁一頁翻、一個一個加太累了。小美還說，這本記帳本的格式是照著毛球貓桌寵的電子日記設計的：桌寵每天也會自動寫一本一模一樣格式的日記，放在電腦的「圖片」資料夾裡。

小明決定寫一個小工具：`add` 把今天的數字記進去，`show 7` 算出最近七天的總和，`top` 找出毛球最受寵的那一天。它要能直接讀桌寵寫的那本日記，也要能指定讀別本。

動手之前，小明先把工作分成兩半：一半是「怎麼算」（加總、檢查日期、只留 30 天），這部分完全不碰檔案，可以用測試一條一條確認；另一半是「怎麼跟外面打交道」（讀命令列、讀寫檔案、印出結果），這部分越薄越好。

| 故事裡 | Rust 裡 |
| --- | --- |
| 每天一頁，同一天的數字加在同一頁 | `diary_add` 和 `entry().or_default()` |
| 撕掉最舊的那頁 | `pop_first()`，只留 30 天 |
| 一眼看到這週總數 | `summary(days, 7)` |
| 格式跟桌寵的電子日記一樣 | 跟 Yarncat 相同的 `Diary` 結構（serde） |
| 指定讀別本 | `--file 路徑` |
| 「怎麼算」和「怎麼跟外面打交道」分開 | `lib.rs`（純邏輯、好測試）和 `main.rs`（命令列、檔案） |

## 要做出來的東西

```text
diary add 2026-12-04 pets=3 toy_laser_sec=40    # 把數字加進 12 月 4 日
diary show 7                                     # 最近 7 天每個欄位的總和
diary top                                        # 最近 30 天裡，被摸最多次的一天
diary --file 測試.json show 7                     # 讀別的日記檔
```

日記檔的格式跟 Yarncat 一模一樣（`main.rs` 第 609–639 行），所以可以直接讀毛球貓真正的 `diary.json`：

```json
{
  "version": 1,
  "days": {
    "2026-12-04": { "pets": 4, "toy_laser_sec": 40 }
  }
}
```

欄位是前端決定的，常見的有：`pets`（被摸幾次）、`purr_sec`（呼嚕幾秒）、`toy_ball_sec`／`toy_laser_sec`／`toy_wand_sec`（玩毛線球、雷射光、逗貓棒幾秒）、`snacks`、`treats`、`big_bubbles`、`litter`、`scratch`、`boo`、`flops`。

## 用到的觀念

| 天 | 觀念 | 用在哪 |
| --- | --- | --- |
| 9 | 字串、`valid_day` | 檢查日期 |
| 12 | `let ... else`、slice 模式 | 拆命令列參數 |
| 13 | 模組、`pub` | `lib.rs` 和 `main.rs` 分開 |
| 14 | `BTreeMap`、`entry` | 日記的資料結構 |
| 15、16 | `Result`、`?`、組合子 | 錯誤處理、讀檔失敗就用空日記 |
| 18 | `derive(Serialize, Deserialize)`、`#[serde(default)]` | 讀寫 JSON |
| 19 | 生命週期 | `top_day` 回傳借來的日期 |
| 21 | 迭代器 | `summary` |
| 26 | 測試 | `lib.rs` 的 `mod tests` |
| 27 | 暫存檔加改名 | 存檔 |
| 28 | `#[cfg]` | 預設路徑依作業系統不同 |

## 專案結構

這一天不是 q1、q2、q3，而是一個完整的小專案，練習和參考解答各一份：

```text
day29/
├─ README.md
├─ Cargo.toml          函式庫和執行檔都叫 diary
├─ src/
│  ├─ lib.rs           練習：純邏輯＋測試（diary_add、summary 已經寫好，你要寫 top_day 和測試）
│  └─ main.rs          練習：命令列（add、show、top、--file）
└─ solution/           參考解答，結構一樣
   ├─ Cargo.toml       函式庫叫 diary_solution，執行檔叫 diary-solution
   └─ src/
      ├─ lib.rs
      └─ main.rs
```

一個套件同時有 `src/lib.rs` 和 `src/main.rs` 時，Cargo 會編出一個函式庫和一個執行檔。`main.rs` 用 `use diary::...` 使用函式庫裡 `pub` 的東西，就像使用別人寫的套件一樣。這樣分的好處是：`lib.rs` 完全不碰檔案和命令列，`cargo test` 可以把所有計算都測過一遍；`main.rs` 只負責接線。

執行方式（`cargo run` 和程式的參數之間要加 `--`）：

```text
cd day29
cargo run -- --file 測試.json add 2026-12-04 pets=3
cargo test

cd day29/solution
cargo run -- --file 測試.json show 7
cargo test
```

> **注意**：完成題 3 之後，不加 `--file` 會讀寫毛球貓真正的日記（`圖片\YarnCat\diary.json`）。`show`、`top` 只會讀，可以放心試；`add` 會真的把數字加進去，外傳「午睡夢遊記」也會讀到。想練習 `add`，請用 `--file` 指定一個測試檔。

## 幾個新東西

### 讀命令列參數

```rust
let args: Vec<String> = std::env::args().skip(1).collect();
```

`std::env::args()` 是一個迭代器，第 0 個是程式自己的路徑，所以 `skip(1)`。執行 `diary add 2026-12-04 pets=3` 時，`args` 是 `["add", "2026-12-04", "pets=3"]`。

### 用 slice 模式拆參數

```rust
let [_, day, pairs @ ..] = args.as_slice() else {
    usage();
};
```

第 12 天的模式也能用在 slice 上：第 0 個不要（`add`），第 1 個叫 `day`，剩下的全部（`..`）綁到 `pairs`（`@`）。參數不夠就走 `else`，印出用法。

### 結束程式並回傳狀態碼

```rust
fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2)
}
```

- `eprintln!` 印到「標準錯誤」，錯誤訊息習慣印在這裡，不會跟正常輸出混在一起。
- `exit(2)` 立刻結束程式，回傳狀態碼 2。慣例是 0 代表成功，其他數字代表失敗；命令列工具常用 2 代表「參數用錯了」。
- 回傳型別 `!` 讀作 never，表示「這個函式永遠不會回來」，所以它可以用在任何需要值的地方，例如 `let ... else` 的 `else` 裡。

### 環境變數

```rust
let home = std::env::var_os("USERPROFILE")?;   // Windows：C:\Users\你的名字
let home = std::env::var_os("HOME")?;          // macOS／Linux：/Users/你的名字
```

`var_os` 回傳 `Option<OsString>`：沒有這個變數就是 `None`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1、2、3 | `cd day29`，`cargo run -- …`、`cargo test` | `cd day29/solution`，`cargo run -- …`、`cargo test` |

### 題 1：`add` 和 `show`

完成 `diary add` 與 `diary show N`，參數格式錯誤時印出用法並以 `std::process::exit(2)` 結束。也替 `lib.rs` 寫至少三個測試，`cargo test` 全過。

步驟建議：

1. 先看 `lib.rs`：`valid_day`、`valid_field`、`parse_pair`、`diary_add`、`summary` 都是前幾天寫過的，已經放好了。
2. 在 `main.rs` 的 `Some("add")` 拆出日期和 `欄位=數字`，用 `parse_pair` 轉成 `HashMap`，交給 `diary_add`，再 `save`。
3. 在 `Some("show")` 把天數轉成數字（最多 30），用 `summary` 算出總和並印出來。
4. 讀檔失敗或 JSON 壞掉就從空的日記開始（`load` 已經寫好，照 `diary_add` 第 673–676 行的做法）；寫檔用暫存檔加改名（`save` 已經寫好）。

參考解答的輸出（`--file` 指到一個新的測試檔）：

```text
> diary --file 測試.json add 2026-12-01 pets=5 purr_sec=30
已寫入 測試.json（2026-12-01）
> diary --file 測試.json add 2026-12-02 pets=9 toy_laser_sec=40
已寫入 測試.json（2026-12-02）
> diary --file 測試.json add 2026-12-04 pets=3 toy_laser_sec=40 pets=1
已寫入 測試.json（2026-12-04）
> diary --file 測試.json show 7
            pets  18
        purr_sec  30
   toy_laser_sec  80
> diary --file 測試.json show 1
            pets  4
   toy_laser_sec  40
> diary --file 測試.json add 2026/12/04 pets=3
錯誤：日期不對：2026/12/04
> diary --file 測試.json show
用法：
  diary [--file 路徑] add YYYY-MM-DD 欄位=數字 [欄位=數字……]
  diary [--file 路徑] show 天數
  diary [--file 路徑] top
```

（`>` 後面是輸入的指令，實際要打 `cargo run -- --file 測試.json add ……`。）

### 題 2：`top`

加一個 `diary top` 指令：找出最近 30 天「摸貓次數 `pets`」最多的那一天。先在 `lib.rs` 完成 `top_day`（一樣多的時候回傳比較新的那天），再在 `main.rs` 接上。

提示：`top_day` 有兩個參照參數又回傳參照，要標生命週期（第 19 天），回傳的日期是借自 `days` 的。

參考解答的輸出（接續題 1 的測試檔）：

```text
> diary --file 測試.json top
最近 30 天裡，2026-12-02 被摸了 9 次，是最多的一天
```

### 題 3（挑戰）：讀毛球貓真正的日記

讓 `diary` 預設讀「圖片\YarnCat\diary.json」（Windows 用環境變數 `USERPROFILE`、macOS 用 `HOME` 組出路徑），也接受 `--file 路徑` 指定別的檔案；拿你自己電腦上毛球貓真正的日記試試看（用 `show` 和 `top`）。

提示：`args.iter().position(|a| a == "--file")` 找出 `--file` 在第幾個；找到就把它和下一個參數從 `args` 拿掉，剩下的才是指令。

兩個要注意的地方：

- Windows 檔案總管顯示的「圖片」，真正的資料夾名稱是 `Pictures`。
- 如果「圖片」資料夾被 OneDrive 搬到別的地方，`USERPROFILE\Pictures` 會找不到日記。Yarncat 是用 Tauri 的 `picture_dir()` 問作業系統「圖片」資料夾真正在哪裡，比我們的寫法可靠；遇到這種情況就用 `--file` 指定。

### `cargo test` 的參考輸出

參考解答的 `lib.rs` 有 7 個測試（測試會同時執行，所以印出的順序每次可能不同）：

```text
running 7 tests
test tests::add_then_summary ... ok
test tests::keeps_only_30_days ... ok
test tests::parse_pair_works ... ok
test tests::reads_yarncat_format ... ok
test tests::rejects_bad_input ... ok
test tests::summary_counts_recent_days_only ... ok
test tests::top_day_finds_the_most ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## 小結

- 一個套件可以同時有函式庫（`lib.rs`）和執行檔（`main.rs`）；純邏輯放函式庫，才好測試。
- `std::env::args()` 讀參數，slice 模式拆參數，`eprintln!` 加 `exit(2)` 處理用錯的情況。
- 跟別的程式共用檔案時，格式要一致（同一個 `Diary` 結構），寫檔要用暫存檔加改名，讀檔要容忍壞掉的內容。
- 明天要把今天的 `summary` 接回真正的毛球貓。

## 延伸閱讀

- 《Rust 程式設計語言》[第 12 章 I/O 專案：建立一個命令列程式](https://rust-lang.tw/book-tw/ch12-00-an-io-project.html)：一步一步做出一個類似 grep 的工具，跟今天的結構很像。
- 想讓參數解析更完整（`--help`、自動產生用法說明），可以研究 [clap](https://docs.rs/clap) 這個套件。
