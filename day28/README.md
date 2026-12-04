# Day 28｜巨集、屬性、條件編譯與 unsafe

[← Day 27](../day27/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 29 →](../day29/README.md)

> 第四週：並行、測試與真實世界　·　預計 1 小時

## 今天的目標

- 知道名字後面有 `!` 的是巨集，會用 `macro_rules!` 寫一個簡單的巨集。
- 認識屬性 `#[...]`，並用 `#[cfg(...)]` 讓同一份程式在不同平台編譯出不同的版本。
- 理解 `unsafe` 是什麼、不是什麼，以及怎麼負責任地使用它。

## 生活小故事：印章、標籤、素食版和配電室

小明在公司負責寄保險文件，每封信都要寫一長串回郵地址。寫到第十封他就受不了，跑去刻了一顆地址印章：蓋一下，整串地址就出現在信封上。印章本身不是地址，而是「一按就幫你寫出一整段字」的工具。有的印章還能調整，例如日期章，轉一下就印出不同的日期。

公文右上角常常貼著小標籤：「機密」「急件」「僅限內部」。標籤不是公文的內容，卻會改變大家怎麼處理它：急件先送、機密要上鎖、僅限內部的不能寄出去。

員工餐廳有一本食譜，很多道菜都附註一段「素食版：把豬肉換成豆腐」。廚房只準備一本食譜，看今天做哪一種版本，就照那一段做；用不到的那一段，廚師連看都不看。

走廊盡頭有一間配電室，門上寫著「非專業人員禁止進入」。裡面的電線沒有任何防護，操作錯誤可能讓整層樓停電。公司沒有把門焊死，因為總得有人去維修；只是規定進去的人要有證照、要留紀錄，只在必要時進去，事情做完就出來。

| 故事裡 | Rust 裡 |
| --- | --- |
| 一蓋就寫出整串地址的印章 | 巨集：`println!`、`vec!` 會在編譯時展開成一段程式碼 |
| 可以轉動的日期章 | `macro_rules!` 的參數，例如 `$n:expr` |
| 公文右上角的標籤 | 屬性 `#[...]`：改變編譯器怎麼處理這段程式 |
| 食譜裡的「素食版」 | 條件編譯 `#[cfg(...)]`：依平台決定要不要編譯 |
| 非專業人員禁止進入的配電室 | `unsafe`：編譯器檢查不到的操作，由你負責 |
| 要留紀錄、做完就出來 | `unsafe` 的範圍越小越好，旁邊寫清楚理由 |

## 原理

### 1. 巨集：在編譯時產生程式碼

你從第 1 天就在用巨集了：`println!`、`format!`、`vec!`、`assert_eq!`、`todo!`。名字後面的 `!` 就是巨集的記號。

巨集和函式的差別：函式在**執行時**被呼叫；巨集在**編譯時**被展開成一段程式碼，再交給編譯器檢查。所以巨集可以做函式做不到的事，例如接受不定數量的參數（`println!("{} {}", a, b)`），或在編譯時就檢查格式字串對不對。

### 2. 用 `macro_rules!` 寫自己的巨集

```rust
macro_rules! meow {
    () => {                       // meow!()
        println!("喵");
    };
    ($n:expr) => {                // meow!(3)：$n 接住一個表達式
        for _ in 0..$n {
            print!("喵");
        }
        println!();
    };
}

meow!();      // 喵
meow!(3);     // 喵喵喵
```

- 寫法跟 `match` 很像：左邊是要比對的模式，右邊是要展開成的程式碼，由上往下比對。
- `$n:expr` 表示「這裡接一個表達式，叫它 `$n`」。其他常用的還有 `$name:ident`（一個名字）、`$t:ty`（一個型別）。
- `$( ... ),*` 可以比對「重複很多次、用逗號隔開」的東西，`vec![1, 2, 3]` 就是這樣做出來的。

巨集很強大，但比函式難讀，錯誤訊息也比較難懂。**能用函式解決，就用函式**。

### 3. 程序式巨集：derive 和自訂屬性

還有一種巨集是用 Rust 程式寫的，叫程序式巨集（procedural macro），它在編譯時讀進你的程式碼、產生新的程式碼：

- `#[derive(Debug, Serialize)]`：替 struct 產生實作（第 18 天）。
- `#[tauri::command]`：把普通函式變成前端可以呼叫的指令。
- `serde_json::json!({...})`、`tauri::generate_handler![...]`：長得像函式呼叫的程序式巨集。

你多半是使用它們，不太需要自己寫。

### 4. 屬性：貼在程式碼上的標籤

```rust
#[derive(Debug)]            // 自動產生 Debug 實作
#[allow(dead_code)]         // 這裡沒用到也不要警告
#[test]                     // 這是一個測試
#[repr(C)]                  // 照 C 語言的規則排列欄位
#[must_use]                 // 呼叫的人沒使用回傳值就警告
#![allow(unused_variables)] // 有驚嘆號的是「內部屬性」：套用在整個檔案或模組
```

屬性不是程式的內容，而是告訴編譯器「這段程式要怎麼處理」。

### 5. 條件編譯：`#[cfg(...)]`

```rust
#[cfg(target_os = "windows")]
fn opener() -> &'static str { "explorer" }

#[cfg(target_os = "macos")]
fn opener() -> &'static str { "open" }

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn opener() -> &'static str { "xdg-open" }
```

`#[cfg(條件)]` 底下的程式碼，條件不成立就**整段消失**，連編譯都不編譯，所以三個同名函式不會衝突。常用的條件：

| 條件 | 意思 |
| --- | --- |
| `target_os = "windows"`、`"macos"`、`"linux"` | 替哪個作業系統編譯 |
| `test` | 正在 `cargo test` |
| `debug_assertions` | debug 版（`cargo build --release` 時不成立） |
| `not(...)`、`any(...)`、`all(...)` | 「不是」、「其中一個」、「全部」 |

另外兩種寫法：

- `cfg!(條件)`：巨集版，編譯時變成 `true` 或 `false`，可以放在一般的 `if` 裡。兩個分支都要能在目前平台編譯。
- `#[cfg_attr(條件, 屬性)]`：條件成立時才加上某個屬性。

### 6. `unsafe`：由你負責的區域

Rust 的編譯器很嚴格，但有些事情它天生檢查不了：呼叫 C 語言寫的函式庫、直接讀寫記憶體位址、和硬體打交道。`unsafe` 讓你做這幾件事：

1. 解參照「裸指標」（`*const T`、`*mut T`）。
2. 呼叫標記為 `unsafe` 的函式（包括外部的 C 函式）。
3. 讀寫可變的 `static`。
4. 實作標記為 `unsafe` 的 trait。
5. 存取 `union` 的欄位。

```rust
let x = 42;
let p: *const i32 = &x;   // 建立裸指標是安全的
// SAFETY: p 指向 x，x 還活著，而且沒有人在修改它
let y = unsafe { *p };    // 解參照需要 unsafe
```

重要觀念：

- `unsafe` **不會**關掉借用檢查，也不會關掉型別檢查。它只是多開放上面那幾件事，並把「保證這樣做是安全的」責任交給你。
- 好的 `unsafe` 範圍很小，旁邊用 `// SAFETY:` 註解寫清楚「為什麼這裡是安全的」，並用安全的函式把它包起來，讓其他程式碼不用碰 `unsafe`。
- 大部分 Rust 程式完全不需要 `unsafe`。這門課的 30 天裡，Yarncat 只有 macOS 的一小段用到它。

## 對照 Yarncat

**程序式巨集**：每個前端可以呼叫的函式上面都有 `#[tauri::command]`，`main` 裡的 `tauri::generate_handler![...]`（第 1019–1045 行）把它們全部登記起來：

```rust
.invoke_handler(tauri::generate_handler![
    set_passthrough,
    list_pictures,
    read_picture,
    // ……
])
```

**條件編譯**：`open_dir`（第 116–121 行）讓三個平台用各自的檔案總管：

```rust
#[cfg(target_os = "windows")]
let opener = "explorer";
#[cfg(target_os = "macos")]
let opener = "open";
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
let opener = "xdg-open";
```

`main.rs` 第 2 行的 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` 則是「不是 debug 版的時候，加上 `windows_subsystem = "windows"` 這個屬性」，讓正式版在 Windows 上不跳出黑色的主控台視窗（第 1 天看過）。

**unsafe**：`cursor_in_strip` 的 macOS 版和 `mod appkit`（第 326–404 行）只在 macOS 編譯：

```rust
#[cfg(target_os = "macos")]
mod appkit {
    #[repr(C)]
    struct CGPoint { x: f64, y: f64 }
    // ……

    /// 游標相對於視窗左上角的位置，單位是視窗所在螢幕的實體像素。
    /// view 是視窗的內容 view；只能在主執行緒呼叫。
    pub unsafe fn cursor_in_window(view: *mut AnyObject) -> Option<(f64, f64)> {
        let window: *mut AnyObject = msg_send![view, window];
        // ……
    }
}
```

前面的註解（第 334–338 行）完整交代了為什麼要這麼做：tao 的 `cursor_position` 在「長條放在縮放比例跟主螢幕不同的螢幕」時會算錯，紅點會差好幾百點，所以直接問 macOS 的 AppKit。`msg_send!` 呼叫的是 Objective-C 寫的程式，Rust 檢查不了，只能 `unsafe`。這就是負責任的 `unsafe`：範圍小（一個小模組）、理由寫清楚、安全前提寫在文件註解裡（「只能在主執行緒呼叫」），呼叫端（第 343–347 行）也真的用 `run_on_main_thread` 遵守了它。題 3 會請你仔細讀這一段。

## 常見錯誤

### 呼叫 `unsafe` 函式沒有包在 `unsafe` 裡

```text
error[E0133]: call to unsafe function `danger` is unsafe and requires unsafe block
 --> src/main.rs:6:13
  |
6 |     let x = danger();
  |             ^^^^^^^^ call to unsafe function
  |
  = note: consult the function's documentation for information on how to avoid undefined behavior
```

`note:` 提醒你：先去讀這個函式的文件，確認自己滿足它的安全前提，再寫 `unsafe { ... }`。

### 巨集的參數跟規則對不上

```text
error: no rules expected `,`
  --> src/main.rs:11:12
   |
 1 | macro_rules! meow {
   | ----------------- when calling this macro
...
11 |     meow!(3, 4);
   |            ^ no rules expected this token in macro call
   |
note: while trying to match meta-variable `$n:expr`
  --> src/main.rs:2:6
   |
 2 |     ($n:expr) => {
   |      ^^^^^^^
```

`meow!` 只有一條「接一個表達式」的規則，給兩個參數就找不到符合的規則。

### 在別的平台才存在的函式

```text
error[E0425]: cannot find function `finder_name` in this scope
 --> src/main.rs:7:20
  |
7 |     println!("{}", finder_name());
  |                    ^^^^^^^^^^^ not found in this scope
  |
note: found an item that was configured out
 --> src/main.rs:2:4
  |
1 | #[cfg(target_os = "macos")]
  |       ------------------- the item is gated behind the `macos` feature
2 | fn finder_name() -> &'static str {
  |    ^^^^^^^^^^^
```

`finder_name` 只在 macOS 編譯，在 Windows 上它根本不存在。每個平台都要提供一個版本，或呼叫的地方也加上同樣的 `#[cfg]`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：`meow!`

用 `macro_rules!` 寫 `meow!(n)`，印出 n 次「喵」。參考解答還多寫了兩條規則：`meow!()` 叫一聲、`meow!(n, 聲音)` 自訂叫聲。

參考解答的輸出：

```text
喵喵喵
喵喵
喵
呼嚕呼嚕
```

### 題 2：依平台回傳設定資料夾

寫一個函式，用 `#[cfg(target_os = "windows")]` 和 `#[cfg(not(target_os = "windows"))]` 在不同平台回傳不同的設定資料夾名稱。

參考解答在 Windows 上的輸出（macOS 會是 `~/.config/...` 和 `macOS`）：

```text
設定資料夾：%APPDATA%\com.yarncat.desktop
這個執行檔是替 Windows 編譯的
這是 debug 版嗎？true
```

用 `cargo run --release --example q2` 執行，最後一行會變成 `false`。

### 題 3（挑戰）：讀懂 `mod appkit`

讀 `mod appkit` 的註解與程式碼，用自己的話寫三句話說明：為什麼需要 `unsafe`、`#[repr(C)]` 防止了什麼問題、這段程式的安全前提是什麼（提示：看「只能在主執行緒呼叫」）。練習檔已經準備好三個字串讓你填。

參考解答的輸出（三段說明之後，附了兩個小實驗）：

```text
1. 為什麼需要 unsafe：
   msg_send! 是直接呼叫 Objective-C 寫的 AppKit，參數和回傳值的型別、指標是否有效，
   Rust 編譯器都看不到也檢查不了，所以這些呼叫必須包在 unsafe 裡，由寫程式的人保證正確。
   會走這條路，是因為 tao 的 cursor_position 在多螢幕、縮放比例不同時會算錯（第 334–337 行的註解）。
2. #[repr(C)] 防止的問題：
   Rust 預設可以重新排列 struct 的欄位。AppKit 回傳的 CGPoint、CGRect 是照 C 的規則排的，
   加上 #[repr(C)]，Rust 這邊的欄位順序和大小才會跟 AppKit 一模一樣，讀出來的 x、y 才不會錯位。
3. 安全前提：
   AppKit 的視窗只能在主執行緒操作，所以 cursor_in_window 只能在主執行緒呼叫（第 392 行的註解），
   而且傳進去的 view 必須是有效的視窗內容 view。呼叫端用 run_on_main_thread 確保了這兩件事（第 343–347 行）。

小實驗：同樣三個欄位（u8、u32、u8）
  Rust 預設排列：8 個位元組（Rust 把兩個 u8 擺在一起，省掉空隙）
  #[repr(C)]：  12 個位元組（照順序排，u32 前後都要補空隙對齊）
透過裸指標讀到：42
```

## 小結

- 巨集在編譯時展開成程式碼；`macro_rules!` 用「模式 => 程式碼」定義，能用函式就不要用巨集。
- 屬性 `#[...]` 告訴編譯器怎麼處理程式碼；`derive`、`#[tauri::command]` 是程序式巨集。
- `#[cfg(...)]` 讓不需要的程式碼整段消失；`cfg!(...)` 是編譯時決定的 `true`／`false`。
- `unsafe` 不關掉任何檢查，只是讓你做幾件編譯器驗證不了的事；範圍要小、理由要寫清楚、用安全的介面包起來。

## 延伸閱讀

- 《Rust 程式設計語言》[19.1 不安全的 Rust](https://rust-lang.tw/book-tw/ch19-01-unsafe-rust.html)、[19.5 巨集](https://rust-lang.tw/book-tw/ch19-05-macros.html)
- [Rust by Example：macro_rules!](https://doc.rust-lang.org/rust-by-example/macros.html)
- [The Rust Reference：Conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html)
