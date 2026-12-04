# Day 19｜生命週期

[← Day 18](../day18/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 20 →](../day20/README.md)

> 第三週：寫出可靠又好讀的程式　·　預計 1 小時

## 今天的目標

- 理解生命週期在描述什麼：「借來的東西不能比主人活得更久」。
- 知道什麼時候要自己標 `'a`，什麼時候編譯器會自動推斷。
- 看懂 `'static`、`'_`，以及 Yarncat 為什麼要求回呼函式是 `'static`。

## 生活小故事：便利商店的愛心傘

午後突然下起大雨，小明衝進公司樓下的便利商店。店門口有一桶「愛心傘」，店員只交代一件事：「借傘可以，但我們晚上十一點關門，關門前一定要還。」借傘的時間不能比商店營業的時間長；店都關了，傘要還給誰？

隔天小明又想借，這次有兩家店可以選：公司樓下這家十一點關，捷運站旁那家十點就關。他問店員：「如果我不確定會向哪一家借，要幾點前還？」店員想了想：「保險起見，以比較早關門的那家為準。」

捷運站出口還有一座公共傘架，由市政府管理，二十四小時都在，從來不關門。從那裡借的傘，什麼時候還都可以。

同事阿傑則犯了一個錯：他拿著便利商店的傘，跟別的部門約好「這把傘下週借你」。但店今晚就關了，那把傘根本撐不到下週。店員在借出時就把他攔下來：「你答應別人的期限，比我們營業的時間還長，這樣不行。」

| 故事裡 | Rust 裡 |
| --- | --- |
| 借傘的期間不能超過營業時間 | 參照不能活得比它指向的值更久 |
| 店員在借出時就幫你確認 | 編譯器的借用檢查 |
| 兩家店，以比較早關的為準 | `'a`：回傳值能用多久，以兩個參數中比較短的為準 |
| 24 小時的公共傘架 | `'static`：一直活到程式結束 |
| 答應別人的期限比營業時間長 | 把短命的參照存到需要長命的地方 → 編譯錯誤 |

## 原理

### 1. 每個參照都有生命週期

「生命週期」就是一個參照**有效的範圍**。編譯器會檢查：參照被使用的時候，它指向的值一定還活著。

```rust
let r;
{
    let x = 5;
    r = &x;
}              // ← x 在這裡被釋放
println!("{r}"); // r 指著已經不存在的 x：編譯錯誤 E0597
```

絕大多數時候，生命週期都由編譯器自動推斷，你不用寫任何東西。只有編譯器**無法從簽名判斷**的時候，才需要你標註。

### 2. 什麼時候要自己標？

```rust
fn longer(a: &str, b: &str) -> &str {   // ← 編譯錯誤 E0106
    if a.len() >= b.len() { a } else { b }
}
```

回傳的參照是借自 `a` 還是 `b`？要看執行時哪個比較長，編譯器在編譯時不知道。而呼叫的人需要知道「回傳值能用多久」，所以要你在簽名上講清楚：

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

- `<'a>` 宣告一個生命週期參數，名字慣例用 `'a`、`'b`。
- 三個 `&'a` 的意思是：「回傳值至少在 `a` 和 `b` 都還有效的期間內是有效的。」實際上就是取兩者裡比較短的那段。
- **標註不會改變任何值活多久**，它只是把參數和回傳值之間的關係寫下來，讓編譯器能在呼叫的地方檢查。

### 3. 省略規則：大部分時候不用寫

編譯器有幾條規則，讓常見的情況不必標註：

1. 每個參照參數各自有一個生命週期。
2. 只有**一個**參照參數時，回傳的參照就跟它一樣長。
3. 方法有 `&self` 或 `&mut self` 時，回傳的參照跟 `self` 一樣長。

```rust
fn first_word(s: &str) -> &str { /* …… */ }   // 規則 2：不用寫
impl Cat {
    fn name(&self) -> &str { &self.name }       // 規則 3：不用寫
}
```

所以只有「兩個以上的參照參數，又回傳參照」的時候，才常需要自己標。

### 4. struct 裡放參照

```rust
struct Highlight<'a> {
    text: &'a str,
}
```

struct 裡的欄位是參照時，struct 也要宣告生命週期：「一個 `Highlight` 不能比它的 `text` 指向的文字活得更久」。實務上，如果 struct 要存很久、到處傳，通常乾脆讓它擁有資料（`text: String`），省掉生命週期的麻煩。

### 5. `'static`：活到程式結束

```rust
let poster: &'static str = "毛球，歡迎回家！";
```

字串字面值寫死在程式裡，程式跑多久它就在多久，所以是 `&'static str`。

`'static` 也常出現在泛型的條件裡：`T: 'static` 的意思是「`T` 裡面沒有借來的、會先消失的參照」。擁有自己所有資料的型別（`String`、`Vec<String>`、整數……）都符合；借用了區域變數的閉包則不符合。開執行緒、把回呼函式存起來的時候，常常需要這個條件。

### 6. `'_`：請編譯器推斷

```rust
fn first_sentence(diary: &str) -> Highlight<'_> { /* …… */ }
```

`'_` 的意思是「這裡有一個生命週期，請照省略規則推斷」。效果跟不寫一樣，但讀程式的人一看就知道：回傳的 `Highlight` 是借來的。

## 對照 Yarncat

`link.rs` 第 151–153 行：

```rust
fn lock(&self) -> MutexGuard<'_, Inner> {
    self.inner.lock().unwrap_or_else(|e| e.into_inner())
}
```

`MutexGuard` 是「鎖的鑰匙」（第 23 天），它借用了 `self.inner`。`'_` 照省略規則 3 推斷：鑰匙不能比 `Link` 本身活得更久。如果 `Link` 都不在了，手上那把鑰匙開的就是一把不存在的鎖。

`Link::new`（第 141–148 行）的參數：

```rust
sink: impl Fn(Event) + Send + Sync + 'static,
```

`sink` 是主程式交給連線層的回呼函式：「有事情發生時就呼叫我」。它會被存在 `Link` 裡，在別的執行緒被呼叫好幾個小時。所以要求 `'static`：這個閉包不能借用某個函式裡的區域變數，那些變數早就不在了。`Send + Sync` 是「可以跨執行緒」的條件，第 24 天會講。

因此 `main.rs` 第 1064–1067 行先複製一份 handle，再 `move` 進閉包：

```rust
let handle = app.handle().clone();
let link = Link::new(link_settings.id, computer_name(), (link::PORT, link::PORT), move |e| {
    on_link_event(&handle, e)
});
```

`handle` 被搬進閉包，由閉包自己擁有，閉包就符合 `'static` 了。這就是題 3 要練習的事。

## 常見錯誤

### 回傳參照卻沒說借自誰

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:32
  |
1 | fn longer(a: &str, b: &str) -> &str {
  |              ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
  |          ++++     ++          ++          ++
```

`help:` 直接把該加的四個地方標出來了。

### 參照比值活得更久

```text
error[E0597]: `nickname` does not live long enough
  --> src/main.rs:9:27
   |
 8 |         let nickname = String::from("黑糖小姐");
   |             -------- binding `nickname` declared here
 9 |         l = longer(&name, &nickname);
   |                           ^^^^^^^^^ borrowed value does not live long enough
10 |     }
   |     - `nickname` dropped here while still borrowed
11 |     println!("{l}");
   |                - borrow later used here
```

三個標記把時間線講得很清楚：第 9 行借用、第 10 行 `nickname` 被釋放、第 11 行還在用。修法：讓 `nickname` 活得更久（移到外層），或在它還活著的時候用完 `l`，或者改用擁有資料的 `String`。

### 需要 `'static` 的地方借用了區域變數

```text
error[E0373]: closure may outlive the current function, but it borrows `name`, which is owned by the current function
 --> src/main.rs:7:19
  |
7 |     let f = store(|| println!("{name}"));
  |                   ^^            ---- `name` is borrowed here
  |                   |
  |                   may outlive borrowed value `name`
  |
note: function requires argument type to outlive `'static`
 --> src/main.rs:7:13
  |
7 |     let f = store(|| println!("{name}"));
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: to force the closure to take ownership of `name` (and any other referenced variables), use the `move` keyword
  |
7 |     let f = store(move || println!("{name}"));
  |                   ++++
```

`note:` 說明了原因：`store` 要求閉包活到 `'static`。加上 `move`，閉包就擁有 `name`，不再是借用。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：`longer`

寫 `fn longer<'a>(a: &'a str, b: &'a str) -> &'a str`，再試著拿掉 `'a` 看錯誤。參考解答的註解裡還有一段「用得太晚」的例子，打開註解看看編譯器怎麼說。

參考解答的輸出：

```text
橘子貓
黑糖小姐
```

### 題 2：放參照的 struct

寫 `struct Highlight<'a> { text: &'a str }`，並示範一個讓它比原字串活得更久而編譯失敗的例子。

提示：`diary.split('。').next()` 取出第一句；示範失敗時，把原字串宣告在內層大括號裡，`Highlight` 宣告在外層。

參考解答的輸出：

```text
Highlight { text: "今天摸了 12 次" }
重點：今天摸了 12 次
```

### 題 3（挑戰）：存起來的閉包

寫 `fn store<F: Fn() + 'static>(f: F) -> Box<dyn Fn()>`，試著傳入一個借用區域 `String` 的閉包，讀錯誤訊息，再用 `move` 修好。（`Box<dyn Fn()>` 第 22 天會講，現在把它想成「一個可以存起來、之後再呼叫的函式」。）

參考解答的輸出：

```text
毛球 喵了一聲
毛球，歡迎回家！
```

## 小結

- 生命週期描述參照的有效範圍；編譯器保證參照不會比它指向的值活得更久。
- 大多數時候靠省略規則自動推斷；「兩個以上參照參數又回傳參照」時，用 `'a` 寫清楚關係。
- 標註不改變值活多久，只是讓編譯器在呼叫的地方幫你檢查。
- `'static` 是「活到程式結束」；`T: 'static` 表示裡面沒有短命的借用，要存起來或交給執行緒的閉包常需要它，用 `move` 讓閉包擁有資料。

## 延伸閱讀

- 《Rust 程式設計語言》[10.3 透過生命週期驗證參考](https://rust-lang.tw/book-tw/ch10-03-lifetime-syntax.html)
- [Rust by Example：Lifetimes](https://doc.rust-lang.org/rust-by-example/scope/lifetime.html)
