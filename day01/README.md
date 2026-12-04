# Day 1｜安裝、Cargo 與第一支程式

[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 2 →](../day02/README.md)

> 第一週：打地基　·　預計 1 小時

## 今天的目標

- 裝好 Rust，知道 `rustc` 和 `cargo` 各自負責什麼。
- 看懂 `Cargo.toml` 每一段在寫什麼。
- 用 `cargo run` 跑出第一支程式，並分清楚 debug 版和 release 版。

## 生活小故事：搬新家，先看平面圖

小明是剛轉職的新手工程師，這個週末搬進新租的套房，跟著一起搬進來的還有他的貓「毛球」。搬家公司的貨車停在樓下，紙箱一箱一箱往上扛，毛球一進門就鑽進最大的那個紙箱，怎麼叫都不出來。

小明本來想先把冰箱推到牆角，房東卻先遞給他一張平面圖：「大門在這裡，插座在這幾個位置，冷氣用的是 220V 專用插座。」小明看了一眼才發現，他想放冰箱的那面牆根本沒有插座。要是沒先看圖，冰箱推過去才發現插不了電，又得整台搬回來。

平面圖下面還附了一張「家電清單」：冷氣、熱水器、洗衣機。小明把自己要搬進來的東西也寫上去：電腦桌、貓跳台、貓砂盆。搬家公司照著清單出貨，該組裝的組裝、該接線的接線，小明只要說一聲「開始搬」，剩下的都由他們包辦。

交屋前，房東帶他走一圈驗屋：瓦斯有沒有漏、水管有沒有接好，有問題當場修，住進去之後才不會半夜水管爆掉。小明在冰箱上貼了第一張便條紙：「Hello, 新家！」毛球這時才從紙箱裡探出頭來。

| 故事裡 | Rust 裡 |
| --- | --- |
| 平面圖：門在哪、插座在哪 | `Cargo.toml`：專案叫什麼、版本多少、怎麼編譯 |
| 家電清單 | `[dependencies]`：要用到哪些套件 |
| 搬家公司：照清單出貨、組裝 | `cargo`：建立專案、下載套件、編譯、執行、測試 |
| 實際動手組裝的師傅 | `rustc`：真正把程式碼翻成執行檔的編譯器 |
| 交屋前先驗屋 | 編譯期檢查：錯誤在程式執行前就被擋下來 |
| 大門 | `fn main()`：程式從這裡開始執行 |

## 原理

### 1. 安裝並確認版本

到 [rustup.rs](https://rustup.rs) 照指示安裝。Windows 版的安裝程式會提醒你一起安裝「Visual Studio C++ Build Tools」，請照著裝，否則之後會編譯失敗（見下面的「常見錯誤」）。

裝好後**重新開一個終端機**，輸入：

```text
rustc --version
cargo --version
```

兩行都印出版本號就成功了，例如 `rustc 1.100.1 (20ddd0171 2026-11-25)`。之後想更新到最新版，執行 `rustup update`。

### 2. 兩個主角：`rustc` 和 `cargo`

- `rustc` 是**編譯器**：把 `.rs` 原始碼翻成電腦能直接執行的機器碼。
- `cargo` 是**專案管家**：建立專案、下載套件、叫 `rustc` 編譯、執行、跑測試，全部都靠它。

平常你幾乎只會打 `cargo` 開頭的指令，`cargo` 會替你呼叫 `rustc`。

### 3. 建立第一個專案

```text
cargo new hello
cd hello
cargo run
```

`cargo new` 會建立這樣的資料夾：

```text
hello/
├─ Cargo.toml      ← 專案的「平面圖」
├─ .gitignore      ← 叫 git 不要記錄 target/
└─ src/
   └─ main.rs      ← 你的程式碼
```

`cargo run` 會先編譯、再執行，最後印出：

```text
   Compiling hello v0.1.0 (C:\Users\你\hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.35s
     Running `target\debug\hello.exe`
Hello, world!
```

前三行是 cargo 在報告進度，最後一行才是你的程式印的。

### 4. 讀懂 `Cargo.toml`

```toml
[package]
name = "hello"        # 專案名稱，也是執行檔的名字
version = "0.1.0"     # 版本號
edition = "2024"      # 用哪一版的 Rust 語法規則

[dependencies]        # 要用的套件寫在這裡，現在是空的
```

- `[package]`、`[dependencies]` 這種方括號是「段落標題」，底下是 `名稱 = 值`。
- `edition` 是語法版本，目前有 2015、2018、2021、2024 四版。新專案預設用 2024；Yarncat 用的是 2021，兩者在這門課用到的範圍內幾乎沒有差別。
- 以後要用別人寫好的套件，就在 `[dependencies]` 底下加一行，`cargo` 會自動下載（第 18 天會用到）。

### 5. 讀懂 `main.rs`

```rust
fn main() {
    println!("Hello, world!");
}
```

- `fn` 是「定義一個函式」。`main` 是特別的名字：程式從這裡開始跑。
- `{ }` 包住函式的內容。
- `println!` 會印出一行字。名字後面的 `!` 表示它是**巨集**（第 28 天會講），現在只要記得「印東西要加驚嘆號」。
- 每一句敘述用分號 `;` 結尾。
- `{}` 可以當「佔位子」：`println!("{} 歲", 3)` 會印出 `3 歲`。

### 6. 編譯式語言：先檢查，再執行

Rust 是編譯式語言：`cargo` 會先把整份程式檢查一遍、翻成機器碼，全部通過才產生執行檔。型別不對、拼錯字、用錯變數，在**執行之前**就會被擋下來。這就是 Rust「難上手、但上線後少出事」的原因：編譯器很囉唆，但它是在替你驗屋。

常用的 cargo 指令：

| 指令 | 做什麼 |
| --- | --- |
| `cargo new 名字` | 建立新專案 |
| `cargo check` | 只檢查能不能編譯，不產生執行檔，最快 |
| `cargo build` | 編譯 debug 版，放在 `target/debug/` |
| `cargo run` | 編譯 debug 版並馬上執行 |
| `cargo build --release` | 編譯最佳化過的正式版，放在 `target/release/` |

**debug 版和 release 版差在哪？** debug 版編譯快、保留除錯資訊、會檢查整數溢位（第 3 天）；release 版花比較多時間最佳化，跑得快、檔案通常比較小，是要給別人用的版本。

## 對照 Yarncat

打開 Yarncat 的 [`src-tauri/Cargo.toml`](https://github.com/chyhhwen/Yarncat/blob/main/src-tauri/Cargo.toml)，它比 `hello` 多了幾段：

```toml
[package]
name = "yarncat"
version = "1.7.0"
description = "毛球貓：在螢幕底部玩毛球的桌寵"
edition = "2021"

[dependencies]
tauri = { version = "2", features = ["tray-icon", "macos-private-api"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
if-addrs = "0.15"

[profile.release]
strip = true
lto = true
opt-level = "s"
```

- `[dependencies]` 列出它用到的四個套件：`tauri`（桌面程式框架）、`serde` 和 `serde_json`（存讀 JSON 設定檔）、`if-addrs`（列出網卡位址）。`{ version = "2", features = [...] }` 是「要第 2 版，並打開某些額外功能」的寫法。
- `[profile.release]` 調整 release 版怎麼編：`opt-level = "s"` 表示以「檔案小」為優先，`strip = true` 拿掉除錯符號，`lto = true` 讓編譯器跨套件做最佳化。桌寵不需要極致速度，安裝檔小一點比較重要。

再打開 `src-tauri/src/main.rs`：

- 第 1017 行的 `fn main()` 就是毛球貓的起點，它把所有功能交給 `tauri::Builder` 組裝起來，跟你的 `hello` 一樣，程式從這裡開始跑。
- 第 2 行 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` 的意思是「不是 debug 版的時候，在 Windows 上當成視窗程式」，所以正式版打開時不會跳出黑色的主控台視窗。debug 版會保留主控台，方便看到錯誤訊息。

## 常見錯誤

### 忘了 `println` 後面的 `!`

```text
error[E0423]: cannot find function `println` in this scope
 --> src/main.rs:2:5
  |
2 |     println("Hello, world!");
  |     ^^^^^^^ not found in this scope
  |
  = note: a macro named `println` exists in another namespace
help: use `!` to invoke the macro
  |
2 |     println!("Hello, world!");
  |            +
```

Rust 的錯誤訊息通常會直接告訴你怎麼修：`help:` 那段用 `+` 標出要補上的 `!`。養成習慣**從第一個錯誤開始讀**，修好再編譯一次。最後一行的 `rustc --explain E0423` 可以看這個錯誤的完整說明。

### 不在專案資料夾裡執行 cargo

```text
error: could not find `Cargo.toml` in `C:\Users\你\Desktop` or any parent directory
```

`cargo` 要在有 `Cargo.toml` 的資料夾（或它的子資料夾）裡才知道要編哪個專案。先 `cd` 進專案資料夾再執行。

### Windows：找不到 `link.exe`

如果看到 `linker 'link.exe' not found`，代表沒裝 Visual Studio C++ Build Tools。Rust 在 Windows 上要借用微軟的連結器把程式組成 `.exe`。重新執行 rustup 的安裝程式，或自行安裝「Build Tools for Visual Studio」並勾選「使用 C++ 的桌面開發」。

## 這個 repo 怎麼用

從今天開始，每一天的資料夾都長這樣：

```text
day01/
├─ README.md          ← 你正在讀的課程內容
├─ Cargo.toml
├─ src/bin/
│  ├─ q1.rs           ← 題 1 的練習檔：把 todo!() 換成你的程式碼
│  ├─ q2.rs
│  └─ q3.rs
└─ examples/
   ├─ q1.rs           ← 題 1 的參考解答
   ├─ q2.rs
   └─ q3.rs
```

先 `cd` 到那一天的資料夾，再用這兩個指令：

```text
cd day01
cargo run --bin q1        # 跑你自己寫的練習
cargo run --example q1    # 跑參考解答
```

還沒寫的練習檔執行時會停在 `todo!()`，並印出 `not yet implemented: 題 1：……`，這是正常的，表示「這裡等你來寫」。之後有些練習檔開頭會有一行 `#![allow(...)]`，它是為了讓還沒寫完的檔案不要冒出一堆「沒用到」的警告，寫完之後可以刪掉，讓編譯器幫你檢查。

建議先自己寫，卡住超過 15 分鐘再看解答，看完把解答關掉、自己重寫一次。

> 整個 repo 是一個 Cargo workspace，所有天數共用 repo 根目錄的 `target/` 資料夾。請不要在根目錄用 `cargo build` 一次編譯全部（每一天都有叫 `q1` 的執行檔，會互相覆蓋）。想一次檢查全部能不能編譯，在根目錄執行 `cargo check --workspace --all-targets`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：Hello, world!

1. 在 repo **以外**的地方（例如桌面）執行 `cargo new day01`、`cd day01`、`cargo run`，看到 `Hello, world!`。自己從零建立一次專案，比只看現成的資料夾更有感覺。
2. 回到這個 repo 的 `day01`，打開 `src/bin/q1.rs`，把 `todo!(...)` 換成 `println!("Hello, world!");`，執行 `cargo run --bin q1`。

預期輸出：

```text
Hello, world!
```

### 題 2：印出名字和日期，比較兩種執行檔

1. 在 `src/bin/q2.rs` 印出你的名字和今天的日期。
2. 分別用兩種模式編譯：

   ```text
   cargo build --bin q2
   cargo build --release --bin q2
   ```

3. 比較兩個執行檔的大小。這個 repo 是 workspace，執行檔在 **repo 根目錄**的 `target/` 裡：

   ```text
   # Windows（PowerShell）
   Get-Item ..\target\debug\q2.exe, ..\target\release\q2.exe | Select-Object FullName, Length

   # macOS／Linux
   ls -l ../target/debug/q2 ../target/release/q2
   ```

參考解答的輸出：

```text
我是小明，今天是 2026-12-04。
小明 正在學 Rust，今天是第 1 天。
```

提示：標準函式庫沒有「把今天轉成 2026-12-04 這種文字」的功能，直接把日期寫在字串裡就好。

想一想：在 Windows 上，你可能會發現兩個 `.exe` 幾乎一樣大（作者的電腦上是 133,120 和 130,560 bytes）。這是因為 Windows 把除錯資訊另外放在旁邊的 `.pdb` 檔，所以 debug 版的 `.exe` 本身不會變胖。在 macOS／Linux 上，除錯資訊直接包在執行檔裡，debug 版通常會大好幾倍。兩種模式真正的差別在**速度**：程式越大、計算越多，release 版快得越明顯。

### 題 3（挑戰）：哪個套件只在 macOS 才會編進去？

在 Yarncat 的 [`src-tauri/Cargo.toml`](https://github.com/chyhhwen/Yarncat/blob/main/src-tauri/Cargo.toml) 找出哪個套件只有在 macOS 上才會被編譯進去，並說明你是怎麼看出來的。把答案用 `println!` 印出來。

提示：上面「對照 Yarncat」只節錄了一部分，完整檔案裡還有一個長得不太一樣的 `[...dependencies]` 段落。

參考解答的輸出（最後一行會依你的作業系統不同）：

```text
答案：objc2
依據：它不在一般的 [dependencies]，而是寫在 [target.'cfg(target_os = "macos")'.dependencies] 底下，
      意思是「目標作業系統是 macOS 時才需要的套件」，Windows 和 Linux 編譯時會直接略過它。
你現在用的不是 macOS：編譯 Yarncat 時不會下載也不會編譯 objc2。
```

## 小結

- `cargo` 是專案管家，`rustc` 是編譯器；平常只要打 `cargo` 指令。
- `Cargo.toml` 是專案的平面圖：`[package]` 寫名字和版本，`[dependencies]` 寫要用的套件。
- 程式從 `fn main()` 開始，`println!` 印出一行字。
- 編譯器會在執行前擋下錯誤；錯誤訊息裡的 `help:` 通常就是解法。

## 延伸閱讀

- 《Rust 程式設計語言》[第 1 章 開始入門](https://rust-lang.tw/book-tw/ch01-00-getting-started.html)：安裝、Hello World、Hello Cargo。
- [Rust by Example：Hello World](https://doc.rust-lang.org/rust-by-example/hello.html)
- 小提醒：官方中文書的用詞跟這門課有些不同，例如 reference 譯為「參考」（本課程用「參照」）、iterator 譯為「疊代器」（本課程用「迭代器」）、trait 譯為「特徵」（本課程直接用 trait）。
