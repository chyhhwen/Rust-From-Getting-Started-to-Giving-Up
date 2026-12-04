# Day 3｜數字型別與轉型

[← Day 2](../day02/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 4 →](../day04/README.md)

> 第一週：打地基　·　預計 1 小時

## 今天的目標

- 認識整數、浮點數、`bool`、`char` 這幾種最基本的型別。
- 知道 Rust 為什麼不幫你自動換型別，以及 `as`、`try_from` 怎麼用。
- 會用 `wrapping_add`、`saturating_add`、`checked_add` 處理「數字超過上限」。

## 生活小故事：動物醫院的健康檢查表

週六早上，小明帶毛球去動物醫院打預防針。護理師遞來一張健康檢查表，每一欄都印得清清楚楚：「體重（公斤，到小數點後兩位）」「今天打幾劑疫苗（整數）」。毛球站上體重計，4.35 公斤；疫苗打了 2 劑。沒有人會在疫苗那欄寫 2.5，就像點人數時不會說「來了 3.7 個人」。

小明順手把體重寫進疫苗那欄，護理師立刻把表推回來：「這欄只收整數，4.35 要算成 4 還是 5，你得自己決定，我不會幫你猜。」小明這才發現，這間醫院的規矩是：不同種類的數字不能混著填，要換就得自己講清楚怎麼換。

候診區的叫號機只有兩位數，叫到 99 號之後，下一號就從 00 重新開始。飲水機設定了水杯容量，按再久也只會裝到滿，不會溢出來。預約系統更謹慎：時段滿了，它不會硬塞，而是直接回你「這個時段沒辦法」。

輪到毛球時，醫生看著表格笑說：「上次有人在『體重變化』欄填了 -1，偏偏那欄只收正數，系統直接顯示成四十多億公斤。」所以現在他們會先檢查數字合不合理，再填進表格。

| 故事裡 | Rust 裡 |
| --- | --- |
| 體重欄（有小數） | 浮點數 `f64`、`f32` |
| 疫苗劑數欄（只收整數） | 整數 `i32`、`u32`、`u8`… |
| 護理師不幫你換，要你自己決定 | Rust 不做隱性轉型，要用 `as` 或 `try_from` 明講 |
| 叫號機 99 之後回到 00 | `wrapping_add`：超過上限就繞回 |
| 水杯裝到滿就停 | `saturating_add`：卡在上限 |
| 時段滿了直接說不行 | `checked_add`：超過就回傳 `None` |
| 填 -1 變成四十多億 | `-1i32 as u32` 會變成 4294967295 |
| 先檢查再填 | `u16::try_from(x)`：放不下就回傳錯誤 |

## 原理

### 1. 整數：有沒有負號、佔幾個位元

| 型別 | 範圍 | 什麼時候用 |
| --- | --- | --- |
| `i8`、`i16`、`i32`、`i64`、`i128` | 可以是負數 | 座標、溫度、差值 |
| `u8`、`u16`、`u32`、`u64`、`u128` | 0 以上（u = unsigned） | 數量、大小、位元組 |
| `isize`、`usize` | 跟電腦的指標一樣寬（64 位元電腦就是 64 位元） | 陣列索引、長度 |

數字代表位元數，位元越多範圍越大：`u8` 是 0～255，`u16` 是 0～65535，`i32` 大約正負 21 億。沒有標型別的整數預設是 `i32`。

寫數字的小技巧：

```rust
let big = 1_000_000;   // 底線只是方便閱讀，等於 1000000
let mask = 0xff;       // 十六進位，255
let bits = 0b1010;     // 二進位，10
let small = 255u8;     // 直接在數字後面標型別
```

### 2. 浮點數：有小數點的數字

`f64`（預設）和 `f32`。浮點數用二進位近似小數，所以會有很小的誤差：

```rust
println!("{}", 0.1 + 0.2); // 0.30000000000000004
```

所以比較浮點數時不要用 `==` 判斷「剛好相等」；錢這種不能有誤差的東西，通常改用整數記「分」或「元」。

### 3. 四則運算

```rust
println!("{}", 7 / 2);     // 3：整數相除，小數部分直接丟掉
println!("{}", 7 % 2);     // 1：餘數
println!("{}", 7.0 / 2.0); // 3.5：浮點數相除
```

### 4. 不會偷偷幫你換型別

很多語言會自動把 `u32` 和 `i32` 換成同一種再相加，Rust 不會。兩邊型別不同就是編譯錯誤，你得自己決定怎麼換。這聽起來很麻煩，但「自動換」正是很多 bug 的來源：負數被當成超大的正數、小數被默默砍掉。

**用 `as` 轉型**：直接、不檢查。

```rust
let height: u32 = 188;
let bottom: i32 = 1080;
let top = bottom - height as i32;     // 892

println!("{}", 2.9_f64 as i32);       // 2：浮點數轉整數，小數點後面直接砍掉
println!("{}", (2.9_f64).round() as i32); // 3：想四捨五入要先 round()
println!("{}", -1i32 as u32);         // 4294967295：位元直接重新解讀，不檢查範圍
println!("{}", 70000u64 as u16);      // 4464：超出範圍的高位元被砍掉
```

**用 `try_from` 轉型**：會檢查範圍，放得下才成功。

```rust
println!("{:?}", u16::try_from(52525u64)); // Ok(52525)
println!("{:?}", u16::try_from(70000u64)); // Err(TryFromIntError(PosOverflow))
```

規則很簡單：你**確定**值一定放得下（例如 188 轉 i32）就用 `as`；值是**外面來的**（使用者輸入、網路、檔案），就用 `try_from`。

### 5. 溢位：超過上限會怎樣

`u8` 最大是 255，那 `255 + 1` 呢？

- **debug 版**：執行時直接 panic，印出 `attempt to add with overflow`，讓你在開發時就發現。
- **release 版**：為了速度不檢查，默默繞回 0。

兩種模式行為不同，所以如果你**本來就預期**會超過，就明確選一種方法：

| 方法 | `255u8` 加 1 的結果 | 適合 |
| --- | --- | --- |
| `wrapping_add(1)` | `0`（繞回） | 計數器、雜湊，繞回也沒關係的地方 |
| `saturating_add(1)` | `255`（卡在上限） | 累計次數，寧可卡住也不要變回 0 |
| `checked_add(1)` | `None`（告訴你超過了） | 需要知道有沒有超過、再決定怎麼辦 |

減法、乘法也有對應的 `wrapping_sub`、`saturating_mul`……

### 6. 另外兩個基本型別：`bool` 和 `char`

```rust
let hungry: bool = true;     // 只有 true 和 false
let c: char = '毛';          // 一個 Unicode 字元，用單引號
println!("{}", 'A' as u32);  // 65：字元的編號
println!("{}", 65u8 as char); // A
```

`char` 用單引號、字串用雙引號，這兩個是不同的型別。`char` 永遠是 4 個位元組，可以裝下任何語言的一個字，包括中文和 emoji。

## 對照 Yarncat

`main.rs` 的 `strip_rect`（第 224–226 行）負責算出長條該擺在哪裡：

```rust
let height = (STRIP_HEIGHT * monitor.scale_factor()).round() as u32;
let bottom = area.position.y + area.size.height as i32;
Ok(Some((area.position.x, bottom - height as i32, area.size.width, height)))
```

- 螢幕縮放比例是浮點數（例如 1.25），「邏輯像素 × 縮放」的結果要先 `round()` 四捨五入，再 `as u32` 變成像素整數。
- 螢幕座標可以是負的（主螢幕左邊或上面還有別的螢幕），所以 `y` 是 `i32`；寬高不會是負的，所以是 `u32`。兩者相加減之前，都要先把 `u32` 轉成 `i32`。這裡用 `as` 很安全，因為螢幕高度不可能超過 21 億。

另外兩個「明確選擇溢位行為」的例子：

- `watch_cursor` 的 `tick = tick.wrapping_add(1)`（第 296 行）：這個計數器每 16 毫秒加一，跑兩年多就會超過 `u32` 上限。它只用來算「每 60 格做一次事」，繞回 0 完全沒關係，用 `wrapping_add` 保證永遠不會 panic。
- 貓咪日記的 `*n = n.saturating_add(v)`（第 681 行）：累計次數寧可卡在最大值，也不能繞回 0，不然毛球被摸了一整天的紀錄會突然歸零。

最後看 `link.rs` 第 605 行，處理「另一台電腦從網路送來的 port」：

```rust
port: v["port"].as_u64().and_then(|p| u16::try_from(p).ok()).filter(|&p| p > 0)?,
```

port 一定是 `u16`（0～65535），但網路送來的 JSON 數字可能是任何值。這裡用 `try_from` 而不是 `as`，超出範圍就直接拒絕這則訊息（題 3 會仔細看）。

## 常見錯誤

### 不同型別的數字直接相加

```text
error[E0308]: mismatched types
 --> src/main.rs:4:21
  |
4 |     let right = x + width;
  |                     ^^^^^ expected `i32`, found `u32`

error[E0277]: cannot add `u32` to `i32`
 --> src/main.rs:4:19
  |
4 |     let right = x + width;
  |                   ^ no implementation for `i32 + u32`
```

修法：決定要用哪一種型別，把另一個轉過去，例如 `x + width as i32`。（第二個錯誤後面還會列出一長串「哪些型別可以相加」，先看前幾行就好。）

### 數字寫超過型別範圍

```text
error: literal out of range for `u8`
 --> src/main.rs:2:17
  |
2 |     let a: u8 = 256;
  |                 ^^^
  |
  = note: the literal `256` does not fit into the type `u8` whose range is `0..=255`
```

### 執行時溢位（debug 版）

```text
thread 'main' (21440) panicked at src/main.rs:3:13:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

這不是編譯錯誤，而是程式跑到一半停下來（panic）。`src/main.rs:3:13` 是出事的位置（第 3 行第 13 個字），`(21440)` 是執行緒編號，每次都不一樣。如果加法本來就可能超過上限，改用 `wrapping_add`、`saturating_add` 或 `checked_add`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：255 再加 1

宣告 `let a: u8 = 255;`，分別試 `a.wrapping_add(1)`、`a.saturating_add(1)`、`a.checked_add(1)`，印出結果。

提示：`checked_add` 回傳 `Option`，要用 `{:?}` 才印得出來（第 11 天會正式介紹 `Option`）。

參考解答的輸出：

```text
wrapping_add(1)   = 0
saturating_add(1) = 255
checked_add(1)    = None
checked_add(0)    = Some(255)
```

### 題 2：長條有多高？

螢幕高度 1080、縮放比例 1.25，算出長條實際高度（`150.0 * 1.25` 四捨五入成 `u32`），以及長條頂端的 `y`（假設沒有工作列，長條貼著螢幕底部）。練習檔已經寫好兩個函式的外框，你只要填內容。

提示：先 `round()` 再 `as u32`；`i32` 減 `u32` 之前要先轉型。

參考解答的輸出：

```text
長條高度：188 像素
長條頂端：y = 892
沒有四捨五入：187 像素
```

### 題 3（挑戰）：-1 變成什麼？port 為什麼要用 `try_from`？

`let x: i32 = -1; let y = x as u32;` 會得到什麼？為什麼 Yarncat 的 `link.rs` 第 605 行用 `u16::try_from(p).ok()`，而不是 `p as u16` 來處理別人送來的 port？

參考解答的輸出：

```text
-1i32 as u32 = 4294967295
70000u64 as u16 = 4464
u16::try_from(70000u64) = Err(TryFromIntError(PosOverflow))
u16::try_from(52525u64) = Ok(52525)

說明：port 是別人從網路送來的，可能是任何數字。
用 as 的話，70000 會悄悄變成 4464，程式就會去連一個錯的 port；
用 try_from 的話，超出範圍會得到錯誤，可以直接拒絕這則訊息。
```

## 小結

- 整數分有號（`i`）和無號（`u`），數字是位元數；浮點數有誤差，不要用 `==` 比較。
- Rust 不會自動換型別：確定放得下用 `as`，外面來的值用 `try_from`。
- 溢位在 debug 版會 panic、在 release 版會繞回；預期會超過就明確選 `wrapping_`、`saturating_` 或 `checked_`。

## 延伸閱讀

- 《Rust 程式設計語言》[3.2 資料型別](https://rust-lang.tw/book-tw/ch03-02-data-types.html)
- [Rust by Example：型別轉換（Casting）](https://doc.rust-lang.org/rust-by-example/types/cast.html)
