# Day 11｜enum 與 Option

[← Day 10](../day10/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 12 →](../day12/README.md)

> 第二週：用型別說話　·　預計 1 小時

## 今天的目標

- 用 `enum` 表示「只能是其中一種」的資料，而且每一種可以帶不同的資料。
- 認識 `Option<T>`：Rust 沒有 null，「可能沒有」要寫進型別裡。
- 看懂 Yarncat 為什麼用 `Option<String>` 而不是空字串來表示「沒選過」。

## 生活小故事：寵物攝影機的狀態欄

小明幫寵物攝影機裝了新的 App，首頁正中間是毛球的狀態：「睡覺中」「玩耍中：逗貓棒」「吃飯中：雞肉罐頭 80 克」。小明很快發現，狀態永遠只會顯示其中一種，從來不會同時寫「睡覺中」又寫「吃飯中」。而且每一種狀態附帶的資訊不一樣：睡覺不需要額外資料，玩耍要知道在玩哪個玩具，吃飯則要知道吃什麼、吃了幾克。

App 還有一欄「上次餵食時間」。剛裝好的第一天，那欄顯示「還沒餵過」，而不是「00:00」。小明想起以前用過的舊 App：沒餵過的時候也顯示 00:00，害他一直以為半夜有人偷偷餵了毛球。原來「沒有資料」和「資料剛好是零」是兩件完全不同的事，舊 App 把它們混在一起了。

新 App 還有個小細節：想看「上次吃了幾克」，畫面會先確認「有沒有餵過」。有，才秀出數字；沒有，就顯示「還沒餵過」。它不會讓你在什麼都沒有的時候，硬是讀出一個數字來。

| 故事裡 | Rust 裡 |
| --- | --- |
| 狀態只會是幾種之一 | `enum`：值只能是列出來的其中一個變體 |
| 玩耍要記玩具，吃飯要記食物和克數 | 每個變體可以帶不同的資料 |
| 「還沒餵過」不是「00:00」 | `Option<T>`：`None` 和 `Some(值)` 是兩種不同的狀態 |
| 舊 App 把沒資料當成零 | 其他語言用 null、0 或空字串「猜」有沒有值 |
| 先確認有沒有，才秀出數字 | 要取出 `Option` 裡的值，就得先處理 `None` |

## 原理

### 1. 最簡單的 enum

```rust
#[derive(Debug)]
enum Toy {
    Yarn,   // 毛線球
    Laser,  // 雷射光
    Wand,   // 逗貓棒
}

let t = Toy::Laser;      // 用 型別::變體 建立
println!("{t:?}");       // Laser
```

`Toy` 型別的值只可能是這三種之一，不會是別的。這比用字串 `"laser"` 安全得多：拼錯字串編譯器不會發現，拼錯 `Toy::Lazer` 則會直接編譯失敗。

### 2. 用 `match` 看是哪一種

```rust
fn follows_everywhere(t: &Toy) -> bool {
    match t {
        Toy::Yarn => false,
        Toy::Laser | Toy::Wand => true,   // | 是「或」
    }
}
```

`match` 會依照值是哪個變體，執行對應的那一格。明天會詳細介紹它，今天先知道：**`match` 必須處理每一種變體**，漏了就編譯失敗。

### 3. 每個變體可以帶不同的資料

```rust
#[derive(Debug)]
enum Mood {
    Sleep,                             // 不帶資料
    Play(Toy),                         // 帶一個值，像 tuple
    Eat { food: String, grams: u32 },  // 帶有名字的欄位，像 struct
}

let m = Mood::Eat { food: String::from("雞肉罐頭"), grams: 80 };

match m {
    Mood::Sleep => println!("在睡覺"),
    Mood::Play(toy) => println!("在玩 {toy:?}"),
    Mood::Eat { food, grams } => println!("在吃{food}，{grams} 克"),
}
```

`Mood::Sleep`、`Mood::Play(...)`、`Mood::Eat { .. }` 的型別都是 `Mood`，可以放進同一個陣列、當成同一種參數。`match` 的時候，可以順便把變體帶的資料拆出來用。

如果用 struct 表示，你得寫一個有 `toy`、`food`、`grams` 全部欄位的大 struct，再靠一個「狀態」欄位決定哪些欄位有意義，很容易出現「狀態是睡覺，但 `grams` 卻是 80」這種不合理的資料。enum 讓不合理的組合根本寫不出來。

### 4. `Option<T>`：可能有，也可能沒有

很多語言用 `null` 表示「沒有值」，然後在某個地方忘了檢查，程式就當掉了。Rust 沒有 null，而是用標準函式庫裡的這個 enum：

```rust
enum Option<T> {
    None,      // 沒有值
    Some(T),   // 有一個 T 型別的值
}
```

`<T>` 是泛型（第 17 天），意思是「裡面裝什麼型別都可以」：`Option<u32>`、`Option<String>`……

```rust
let last_fed: Option<u32> = None;     // 還沒餵過
let grams: Option<u32> = Some(80);    // 餵過，80 克

match grams {
    Some(g) => println!("上次吃了 {g} 克"),
    None => println!("還沒餵過"),
}
```

關鍵在於：**`Option<u32>` 和 `u32` 是不同的型別**。你不能把 `Option<u32>` 直接拿來加減，一定要先把它拆開，而拆開的時候編譯器會逼你想清楚「`None` 的時候怎麼辦」。忘記處理「沒有值」的 bug，在 Rust 裡會變成編譯錯誤。

### 5. 常用的 `Option` 方法

```rust
let a: Option<u32> = Some(80);
let b: Option<u32> = None;

a.is_some();          // true
b.is_none();          // true
a.unwrap_or(0);       // 80：有就拿值
b.unwrap_or(0);       // 0：沒有就用備案
a.unwrap();           // 80；如果是 None 就 panic，只在「確定一定有」時用
```

很多標準函式庫的方法會回傳 `Option`：`v.get(i)`（索引可能超出範圍）、`s.find("毛")`（可能找不到）、`names.iter().position(...)`。第 16 天會學更多處理 `Option` 的方法。

## 對照 Yarncat

`link.rs` 第 60–67 行用 enum 表示「連線層要告訴主程式的事」：

```rust
pub enum Event {
    /// 隔壁送來一則訊息（已經確定是 JSON 物件）
    Msg(Value),
    /// 連上了、斷了
    Conn,
    /// 找到的電腦、勾選、錯誤訊息有變：狀態視窗要重畫
    Changed,
}
```

三種事件只有 `Msg` 需要帶資料（那則 JSON 訊息）。主程式收到 `Event` 時用 `match` 分別處理，不會漏掉任何一種。

`main.rs` 第 414 行的 `Settings` 大量使用 `Option`：

```rust
struct Settings {
    /// 毛色；None 是沒選過（藍灰，串門子撞色時可以自動換一隻）
    coat: Option<String>,
    /// 配件（DLC 加的帽子……）；None 是沒選過（戴第一件），"none" 是不戴
    wear: Option<String>,
    furniture: Furniture,
    /// 貓待在哪個螢幕（monitor_key）；None 是主螢幕
    screen: Option<String>,
    // ……
}
```

看 `wear` 的註解，它其實有三種狀態：

- `None`：使用者從來沒選過，預設戴第一件配件。
- `Some("none")`：使用者**選了**不戴。
- `Some("halloween")`：使用者選了萬聖節帽子。

「沒選過」和「選了不戴」是不同的意思，用 `Option` 就能清楚地寫進型別。如果改用空字串 `""` 表示沒選過，就得在程式各處記得「空字串是特殊值」，遲早會有人忘記。`coat` 也一樣：沒選過的貓，串門子時如果跟隔壁撞色，可以自動換一隻；選過的就要尊重使用者的選擇。

第 10 天的 `Placer` 裡也有 `want: Option<Rect>`：剛開機時還不知道該擺在哪，所以是 `None`。

## 常見錯誤

### 自己定義的 enum 不能直接用 `{:?}` 印

```text
error[E0277]: `Toy` doesn't implement `Debug`
 --> src/main.rs:8:15
  |
8 |     println!("{t:?}");
  |               ^^^^^ `Toy` cannot be formatted using `{:?}` because it doesn't implement `Debug`
  |
  = help: the trait `Debug` is not implemented for `Toy`
help: consider annotating `Toy` with `#[derive(Debug)]`
  |
1 + #[derive(Debug)]
2 | enum Toy {
  |
```

照 `help:` 在 enum 上面加 `#[derive(Debug)]`。

### 把 `Option` 當成裡面的值直接用

```text
error[E0308]: mismatched types
 --> src/main.rs:6:20
  |
6 |     let i: usize = find_cat(&["毛球", "橘子"], "橘子");
  |            -----   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `usize`, found `Option<usize>`
  |            |
  |            expected due to this
```

編譯器建議用 `.expect(...)` 取出值，但那會在找不到時 panic。比較好的做法是用 `match` 分別處理 `Some` 和 `None`，或用 `unwrap_or(備案)`。

### 對 `None` 呼叫 `unwrap()`

```text
thread 'main' (21864) panicked at src/main.rs:3:29:
called `Option::unwrap()` on a `None` value
```

`unwrap()` 等於說「我保證一定有值」，保證錯了程式就停下來。除非真的確定，否則用 `match`、`if let`（明天）或 `unwrap_or`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：哪些玩具會跑遍全螢幕？

定義 `enum Toy { Yarn, Laser, Wand }`，寫 `fn follows_everywhere(t: &Toy) -> bool`：雷射光和逗貓棒回傳 `true`。（Yarncat 裡，雷射光和逗貓棒會跟著游標跑遍全螢幕，毛線球只在長條裡玩。）

參考解答的輸出：

```text
Yarn → false
Laser → true
Wand → true
```

### 題 2：帶資料的 `Mood`

定義 `enum Mood { Sleep, Play(Toy), Eat { food: String, grams: u32 } }`，各建立一個並印出（提示：`#[derive(Debug)]`）。

參考解答的輸出：

```text
Sleep → 毛球在睡覺
Play(Laser) → 毛球在玩 Laser
Eat { food: "雞肉罐頭", grams: 80 } → 毛球在吃雞肉罐頭，80 克
毛線球和逗貓棒也是玩具：Yarn、Wand
```

### 題 3（挑戰）：找不到就回傳 `None`

寫 `fn find_cat(names: &[&str], name: &str) -> Option<usize>` 回傳位置，並在 `main` 分別處理找到與找不到。

提示：`for i in 0..names.len()` 走過每個位置，找到就 `return Some(i)`，迴圈結束都沒找到就回傳 `None`。參數 `&[&str]` 是「一段 `&str` 的 slice」，陣列和 `Vec` 都能傳進來。

參考解答的輸出：

```text
橘子 在第 2 個（索引 1）
找不到 小白
小白的位置（找不到就當 999）：999
用 position 找黑糖：Some(2)
```

## 小結

- `enum` 表示「只能是其中一種」，每個變體可以帶不同型別的資料，不合理的組合根本寫不出來。
- Rust 沒有 null；可能沒有的值用 `Option<T>`，`None` 和 `Some(值)` 是不同的狀態。
- `Option<T>` 和 `T` 是不同型別，要用值就得先處理 `None`，這讓「忘記檢查」變成編譯錯誤。

## 延伸閱讀

- 《Rust 程式設計語言》[6.1 定義列舉](https://rust-lang.tw/book-tw/ch06-01-defining-an-enum.html)
- [Rust by Example：Enums](https://doc.rust-lang.org/rust-by-example/custom_types/enum.html)、[Option](https://doc.rust-lang.org/rust-by-example/std/option.html)
