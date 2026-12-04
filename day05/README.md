# Day 5｜函式與表達式

[← Day 4](../day04/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 6 →](../day06/README.md)

> 第一週：打地基　·　預計 1 小時

## 今天的目標

- 會寫有參數、有回傳值的函式。
- 分清楚「表達式」和「敘述」，知道為什麼最後一行不用寫 `return`。
- 看懂「多一個分號就編譯失敗」的錯誤訊息，這是新手最常遇到的錯誤。

## 生活小故事：公司樓下的自動販賣機

小明公司樓下有一台自動販賣機，機身上貼著一張說明：「投入：硬幣。按下：飲料編號。掉出：一瓶飲料。」小明第一天上班就喜歡上它：不用跟任何人打交道，照著說明投錢、按按鈕，就一定拿得到東西。

有一次，同事阿傑想把紙鈔塞進投幣口，怎麼塞都塞不進去。機器在設計時就說好只收硬幣，形狀不對的東西連縫都進不去，根本輪不到「投進去才發現不能用」。

小明好奇機器裡面怎麼運作，剛好遇到維修人員來補貨。對方打開機器給他看：收錢、找零、轉動彈簧，一連串步驟做完，最後一個動作是讓飲料掉進取物口。「機器不用特別喊『我要交貨了』，」維修人員說，「最後落進取物口的那一瓶，就是你拿到的東西。」

上個月有個新來的技師，在取物口內側裝了一片蓋板，想說可以擋灰塵。結果飲料全卡在蓋板上面，客人投了錢，打開取物口只看到一個空空的托盤。後來那片蓋板被拆掉了。

小明拿著綠茶回到座位，看著螢幕上自己寫的函式想：如果每個函式都像這台機器一樣，說明寫清楚、只收對的東西、最後一定交出結果，那該多好。

| 故事裡 | Rust 裡 |
| --- | --- |
| 機身上的說明：投入什麼、掉出什麼 | 函式簽名：`fn 名字(參數: 型別) -> 回傳型別` |
| 投幣口只收硬幣，紙鈔塞不進去 | 參數一定要標型別，型別不對就編譯失敗 |
| 一連串內部步驟 | 函式本體裡的敘述 |
| 最後落進取物口的那瓶就是你拿到的 | 區塊最後一個沒有分號的表達式，就是回傳值 |
| 取物口多了蓋板，只拿到空托盤 | 多一個分號，值就變成 `()` |

## 原理

### 1. 定義函式

```rust
fn area(w: u32, h: u32) -> u32 {
    w * h
}

fn main() {
    let a = area(3, 4);
    println!("{a}"); // 12
}
```

- `fn` 開頭，名字用小寫加底線（`snake_case`）。
- 小括號裡是參數，**每個參數都要標型別**。Rust 不會從呼叫的地方猜參數型別，這讓函式的說明（簽名）永遠完整。
- `->` 後面是回傳型別。沒有寫 `->` 的函式回傳 `()`，意思是「沒有值」。
- 函式寫在檔案的哪裡都可以，`main` 寫在 `area` 前面或後面都能呼叫。

### 2. 表達式和敘述

這是今天最重要的觀念：

- **表達式**（expression）會算出一個值：`5`、`w * h`、`area(3, 4)`、`{ ... }` 區塊、`if`、`match`。
- **敘述**（statement）只做事、不產生值：`let x = 5;`，或任何後面加了分號的表達式。

Rust 幾乎什麼都是表達式，連大括號區塊都有值：**區塊的值，就是最後一個沒有分號的表達式**。

```rust
let y = {
    let x = 3;
    x + 1          // 沒有分號：整個區塊的值是 4
};
println!("{y}");   // 4
```

函式本體也是一個區塊，所以最後一行沒有分號的值，就是回傳值，不用寫 `return`。

### 3. 分號會把值「吃掉」

```rust
let z = {
    let x = 3;
    x + 1;         // 加了分號：算完就丟掉，區塊沒有值了
};
println!("{z:?}"); // ()
```

加了分號，`x + 1` 就從「交出結果」變成「算完就丟」，區塊的值變成 `()`。如果函式說好要回傳 `u32`，最後卻只剩 `()`，就會編譯失敗（見「常見錯誤」）。這是新手第一名的錯誤，記住口訣：**最後要交出去的那一行，不加分號**。

### 4. `return`：提早離開

```rust
fn safe_divide(a: u32, b: u32) -> u32 {
    if b == 0 {
        return 0;    // 提早離開，回傳 0
    }
    a / b            // 正常情況：最後一行就是回傳值
}
```

`return` 用在「還沒到最後一行就要回傳」的情況。習慣上，最後一行不寫 `return`。

### 5. 註解

```rust
// 一般註解：給讀程式的人看
/// 文件註解：寫在函式、常數上面，說明它是做什麼的
fn area(w: u32, h: u32) -> u32 { w * h }
```

`///` 寫的說明會出現在編輯器的提示裡，也可以用 `cargo doc` 產生網頁文件。Yarncat 幾乎每個函式上面都有一行 `///`。

## 對照 Yarncat

`main.rs` 的 `is_picture`（第 69–75 行）判斷一個檔案能不能當成大泡泡的圖片：

```rust
fn is_picture(path: &Path) -> bool {
    let ext_ok = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| PICTURE_EXTS.contains(&e.to_ascii_lowercase().as_str()));
    ext_ok && std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= PICTURE_MAX_BYTES)
}
```

裡面用到的 `and_then`、`is_some_and` 第 16 天才會講，今天先看形狀：

- 簽名說好「收一個路徑、交出一個 `bool`」。
- 第一句是 `let` 敘述，結尾有分號，先算出「副檔名對不對」存進 `ext_ok`。
- 最後一行沒有分號：「副檔名對 **而且** 是檔案 **而且** 不太大」的結果就是回傳值。

`monitor_key`（第 192–197 行）更短，整個函式只有一個 `match` 表達式：

```rust
fn monitor_key(m: &Monitor) -> String {
    match m.name() {
        Some(n) => n.clone(),
        None => format!("{},{}", m.position().x, m.position().y),
    }
}
```

`match`（第 12 天）會算出一個值，它就是函式的最後一個表達式，所以 `match` 的結果直接當成回傳值：螢幕有名字就用名字，沒有就用左上角座標當代號。

再看 `set_coat`（第 518–524 行）開頭的檢查，就是今天題 2 的規則：

```rust
if coat.is_empty() || coat.len() > 20 || !coat.chars().all(|c| c.is_ascii_lowercase()) {
    return Err(format!("毛色的名字不對：{coat}"));
}
```

名字不合格就用 `return` 提早離開，把錯誤訊息交回前端。

## 常見錯誤

### 最後一行多了分號

```text
error[E0308]: mismatched types
 --> src/main.rs:1:28
  |
1 | fn area(w: u32, h: u32) -> u32 {
  |    ----                    ^^^ expected `u32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     w * h;
  |          - help: remove this semicolon to return this value
```

讀法：函式說好回傳 `u32`，但本體「沒有最後的表達式（tail）」，所以實際回傳 `()`。`help:` 直接指出要拿掉哪個分號。

### 參數忘了標型別

```text
error: expected one of `:`, `@`, or `|`, found `,`
 --> src/main.rs:1:10
  |
1 | fn area(w, h) -> u32 {
  |          ^ expected one of `:`, `@`, or `|`
  |
help: if this is a parameter name, give it a type
  |
1 | fn area(w: TypeName, h) -> u32 {
  |          ++++++++++
```

參數名稱後面一定要接 `: 型別`。

### 參數數量不對

```text
error[E0061]: this function takes 2 arguments but 1 argument was supplied
 --> src/main.rs:6:20
  |
6 |     println!("{}", area(3));
  |                    ^^^^--- argument #2 of type `u32` is missing
```

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：不用 `return` 的 `area`

寫 `fn area(w: u32, h: u32) -> u32`，不使用 `return`。寫好之後，故意在最後一行加分號，執行一次讀編譯器的錯誤說明，再改回來。

參考解答的輸出：

```text
3 × 4 = 12
長條面積 = 288000
```

### 題 2：毛色名稱的規則

寫 `fn valid_name(s: &str) -> bool`：不能是空字串、長度不超過 20、全部是小寫英文字母。這就是 Yarncat 第 519 行 `set_coat` 的規則。

提示：`s.is_empty()`、`s.len()`、`s.chars().all(|c| c.is_ascii_lowercase())`。最後一個的意思是「每個字元都是小寫英文字母」，`|c| ...` 這種寫法叫閉包，第 20 天會講，現在照抄就好。

參考解答的輸出：

```text
"gray" → true
"orange" → true
"" → false
"Gray" → false
"blue gray" → false
"abcdefghijklmnopqrstu" → false
"橘色" → false
```

### 題 3（挑戰）：回傳 `Result`

把題 2 改成 `fn check_name(s: &str) -> Result<(), String>`，失敗時回傳 `Err(format!("毛色的名字不對：{s}"))`，成功時回傳 `Ok(())`。

`Result` 第 15 天才會正式介紹，現在只要知道：成功包在 `Ok(...)` 裡，失敗包在 `Err(...)` 裡，用 `{:?}` 可以把它印出來。

參考解答的輸出：

```text
"gray" → Ok(())
"Gray" → Err("毛色的名字不對：Gray")
"" → Err("毛色的名字不對：")
顯示給使用者看：毛色的名字不對：Blue
```

想一想：比起回傳 `bool`，回傳 `Result` 多了什麼好處？

## 小結

- 函式的參數一定要標型別，回傳型別寫在 `->` 後面。
- 區塊的值是最後一個沒有分號的表達式；函式本體也是區塊，所以最後一行就是回傳值。
- 多一個分號，值就變成 `()`；看到 `expected X, found ()` 先找多出來的分號。

## 延伸閱讀

- 《Rust 程式設計語言》[3.3 函式](https://rust-lang.tw/book-tw/ch03-03-how-functions-work.html)、[3.4 註解](https://rust-lang.tw/book-tw/ch03-04-comments.html)
- [Rust by Example：Functions](https://doc.rust-lang.org/rust-by-example/fn.html)
