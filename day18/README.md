# Day 18｜trait 與 derive

[← Day 17](../day17/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 19 →](../day19/README.md)

> 第三週：寫出可靠又好讀的程式　·　預計 1 小時

## 今天的目標

- 用 trait 定義「一組行為」，並替自己的型別實作它。
- 認識最常用的標準 trait：`Display`、`Debug`、`Clone`、`Default`、`PartialEq`。
- 用 `#[derive(...)]` 自動產生實作，並用 serde 把 struct 存成 JSON 再讀回來。

## 生活小故事：寵物保母證照

小美在考寵物保母證照。考官跟她說明：證照不在乎你是誰、幾歲、住哪裡，只證明一件事：「你會照顧貓」。拿到證照的人，不管背景多不一樣，貓主人都可以放心把貓交給他。

證照考試有好幾項：餵食、梳毛、剪指甲。其中「緊急聯絡」有一套標準流程，課本上寫得清清楚楚，大部分保母照做就好；但如果有保母想出更好的做法，經過考官同意，也可以換成自己的版本。

有些證照不用考試，報名就自動發給你，例如「基本禮儀」和「身分登記」：每個人的做法都差不多，照標準格式產生就好。

小明好奇地問：「那我可以替便利商店的店員發一張『會照顧貓』的證照嗎？」考官搖頭：「證照是公會的，店員也不是你的員工。這兩樣東西至少要有一樣是你自己的，你才有權利發。不然大家都亂發證照，就不知道該相信誰了。」

| 故事裡 | Rust 裡 |
| --- | --- |
| 證照只證明「會照顧貓」 | trait：定義一組行為（方法簽名） |
| 拿到證照 | `impl Trait for Type` |
| 課本上的標準流程，也可以換成自己的 | trait 的預設方法，可以覆寫 |
| 報名就自動發的證照 | `#[derive(...)]`：自動產生實作 |
| 證照或人，至少一樣是你的 | 孤兒規則：trait 和型別至少有一個是自己定義的 |

## 原理

### 1. 定義與實作 trait

```rust
trait Toy {
    fn name(&self) -> String;              // 只有簽名：每個型別要自己寫

    fn follows_everywhere(&self) -> bool { // 有內容：預設方法
        false
    }
}

struct Yarn;
struct Laser;

impl Toy for Yarn {
    fn name(&self) -> String { String::from("毛線球") }
    // 沒寫 follows_everywhere：用預設的 false
}

impl Toy for Laser {
    fn name(&self) -> String { String::from("雷射光") }
    fn follows_everywhere(&self) -> bool { true }   // 覆寫預設方法
}
```

trait 是一份「會做哪些事」的清單。型別用 `impl Trait for Type` 取得這張證照，就必須提供清單上所有沒有預設內容的方法。

### 2. 用 trait 當條件

昨天的泛型 bound 就是在用 trait：

```rust
fn report(t: &impl Toy) {   // 任何有 Toy 證照的型別都可以傳進來
    println!("{}", t.name());
}
```

函式只認證照、不認型別。以後新增一種玩具，只要實作 `Toy`，`report` 不用改一個字就能用。

### 3. 常用的標準 trait

| trait | 有了它可以 | 能不能 derive |
| --- | --- | --- |
| `Debug` | 用 `{:?}` 印出來（給工程師看） | 可以 |
| `Display` | 用 `{}` 印出來（給使用者看），順便得到 `.to_string()` | 不行，要自己寫 |
| `Clone` | `.clone()` 複製一份 | 可以 |
| `Copy` | 賦值時自動複製（第 7 天） | 可以（所有欄位都要是 `Copy`） |
| `PartialEq` | 用 `==` 比較 | 可以 |
| `PartialOrd` | 用 `<`、`>` 比較 | 可以 |
| `Default` | `Type::default()` 產生預設值 | 可以 |
| `Hash` | 當 `HashMap` 的 key | 可以 |

### 4. `#[derive(...)]`：自動產生

```rust
#[derive(Debug, Clone, PartialEq, Default)]
struct Cat {
    name: String,
    age: u8,
}
```

這些 trait 的實作方式幾乎都一樣（例如 `PartialEq` 就是「每個欄位都相等」），所以編譯器可以幫你寫。derive 出來的 `Default` 會把每個欄位設成它自己的預設值：數字是 0、`bool` 是 `false`、`String` 是空字串、`Option` 是 `None`。

### 5. 自己寫 `Display`

```rust
use std::fmt;

impl fmt::Display for Cat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}（{} 歲）", self.name, self.age)
    }
}

println!("{cat}");   // 毛球（2 歲）
```

`write!` 跟 `format!` 用法一樣，只是把文字寫進 `f`。使用者該看到什麼樣子，只有你知道，所以 `Display` 不能 derive。

### 6. 孤兒規則

你可以替自己的型別實作任何 trait，也可以替任何型別實作自己的 trait，但**不能**替別人的型別實作別人的 trait（例如替 `Vec<String>` 實作 `Display`）。否則兩個套件各自實作一次，編譯器就不知道該用哪一個了。

### 7. 第一次用外部套件：serde

serde 是 Rust 最常用的套件之一，負責「把資料結構轉成某種格式，再轉回來」。在 `Cargo.toml` 加上：

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

（也可以在專案資料夾執行 `cargo add serde --features derive` 和 `cargo add serde_json`，效果一樣。）下次編譯時，cargo 會自動從 crates.io 下載。然後：

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Settings { coat: Option<String>, diary: bool }

let text = serde_json::to_string(&s)?;               // struct → JSON 文字
let s: Settings = serde_json::from_str(&text)?;      // JSON 文字 → struct
```

`Serialize`、`Deserialize` 是 serde 定義的 trait，`derive` 會替你的 struct 產生「怎麼一個欄位一個欄位轉換」的程式碼。

## 對照 Yarncat

`Settings`（`main.rs` 第 412–431 行）：

```rust
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    coat: Option<String>,
    wear: Option<String>,
    furniture: Furniture,
    screen: Option<String>,
    link: LinkSettings,
    diary: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { coat: None, wear: None, furniture: Furniture::default(), screen: None, link: LinkSettings::default(), diary: true }
    }
}
```

- `derive` 拿到三張證照：能複製（`Clone`，第 23 天的「複製一份快照再放鎖」會用到）、能存成 JSON（`Serialize`）、能從 JSON 讀回（`Deserialize`）。
- `Default` 卻是手寫的，因為貓咪日記預設要打開：`diary: true`。如果 derive，`bool` 的預設值是 `false`。
- `#[serde(default)]` 表示：JSON 裡缺的欄位，就用 `Default` 的值補上。所以新版本加了欄位（例如 V1.3 加了 `diary`），使用者電腦上的舊設定檔照樣讀得進來，新欄位自動拿到預設值。

對照旁邊的 `LinkSettings`（第 434–447 行）用的是 `#[derive(Clone, Default, Serialize, Deserialize)]`：它的每個欄位預設值剛好都是型別的預設值（`on: false`、空字串、空清單），直接 derive 就好。什麼時候手寫、什麼時候 derive，看的是「預設值合不合你的意思」。

## 常見錯誤

### 沒有實作 `Display` 卻用 `{}`

```text
error[E0277]: `Cat` doesn't implement `std::fmt::Display`
 --> src/main.rs:7:15
  |
7 |     println!("{c}");
  |               ^^^ `Cat` cannot be formatted with the default formatter
  |
help: the trait `std::fmt::Display` is not implemented for `Cat`
 --> src/main.rs:1:1
  |
1 | struct Cat {
  | ^^^^^^^^^^
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
```

### 少實作了 trait 要求的方法

```text
error[E0046]: not all trait items implemented, missing: `name`
  --> src/main.rs:10:1
   |
 2 |     fn name(&self) -> String;
   |     ------------------------- `name` from trait
...
10 | impl Toy for Yarn {}
   | ^^^^^^^^^^^^^^^^^ missing `name` in implementation
```

有預設內容的方法可以不寫，沒有的一定要寫。

### 孤兒規則

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> src/main.rs:3:1
  |
3 | impl fmt::Display for Vec<String> {
  | ^^^^^^^^^^^^^^^^^^^^^^-----------
  |                       |
  |                       `Vec` is not defined in the current crate
  |
  = note: define and implement a trait or new type instead
```

想替 `Vec<String>` 加上自己的印法，常見做法是包一層自己的 struct：`struct Names(Vec<String>);`，再替 `Names` 實作 `Display`。

### 忘了 `use serde::...`

```text
error: cannot find derive macro `Serialize` in this scope
 --> src\main.rs:1:10
  |
1 | #[derive(Serialize)]
  |          ^^^^^^^^^
```

`Cargo.toml` 加了套件還不夠，程式裡也要 `use serde::{Deserialize, Serialize};`。如果訊息說找不到 `serde` 這個 crate，則是 `Cargo.toml` 沒加，或忘了 `features = ["derive"]`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

第一次編譯這一天時，cargo 會下載 serde 和 serde_json，需要網路，大約一分鐘。

### 題 1：幫 `Cat` 實作 `Display`

讓 `println!("{cat}")` 印出「毛球（2 歲，橘色）」。

參考解答的輸出：

```text
毛球（2 歲，橘色）
Cat { name: "毛球", age: 2, coat: "橘色" }
轉成 String：毛球（2 歲，橘色），共 10 個字
```

### 題 2：自己的 trait

定義 `trait Toy { fn name(&self) -> String; fn follows_everywhere(&self) -> bool { false } }`，為 `Yarn` 與 `Laser` 實作，只有 `Laser` 覆寫預設方法。

參考解答的輸出：

```text
毛線球：只在長條裡
雷射光：跑遍全螢幕
```

### 題 3（挑戰）：讀寫 JSON 設定檔

這一天的 `Cargo.toml` 已經加好 `serde`（含 `derive`）和 `serde_json`。仿照 `Settings` 讀寫一個 JSON 設定檔，並驗證缺欄位時會用預設值補上。練習檔的註解列了三個步驟。

參考解答的輸出：

```text
存好了：{
  "coat": "orange",
  "furniture": {
    "tree": false
  },
  "diary": true
}
讀回來：Settings { coat: Some("orange"), furniture: {"tree": false}, diary: true }
缺欄位：Settings { coat: Some("gray"), furniture: {}, diary: true }
壞掉的：Settings { coat: None, furniture: {}, diary: true }
```

想一想：如果拿掉 `#[serde(default)]`，「缺欄位」那行會變成什麼？（提示：解析失敗，整份換成預設值，連 `coat` 的 `gray` 都不見了。）

## 小結

- trait 定義一組行為；`impl Trait for Type` 讓型別取得這張證照；預設方法可以覆寫。
- 函式用 trait 當條件，就不必在乎實際是哪個型別。
- `#[derive(...)]` 自動產生常見 trait 的實作；預設值不合意時，手寫 `impl Default`。
- serde 的 `Serialize`、`Deserialize` 讓 struct 和 JSON 互相轉換；`#[serde(default)]` 讓新版程式讀得懂舊的設定檔。

## 延伸閱讀

- 《Rust 程式設計語言》[10.2 特徵：定義共同行為](https://rust-lang.tw/book-tw/ch10-02-traits.html)、[附錄 C：可推導的特徵](https://rust-lang.tw/book-tw/appendix-03-derivable-traits.html)
- [serde 官方文件](https://serde.rs/)：`#[serde(...)]` 屬性的完整列表在 Attributes 那一頁。
