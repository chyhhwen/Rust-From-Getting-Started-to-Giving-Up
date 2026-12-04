# Day 13｜模組與可見性

[← Day 12](../day12/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 14 →](../day14/README.md)

> 第二週：用型別說話　·　預計 1 小時

## 今天的目標

- 用 `mod` 把程式拆成好幾個檔案。
- 用 `pub` 決定哪些東西對外公開，知道「預設私有」帶來的好處。
- 會用 `use`、`super`、`crate` 寫路徑。

## 生活小故事：公司的部門與對外窗口

小明的公司有三個部門：研發部、業務部、行政部。外面的廠商要辦事，只能透過各部門的對外窗口：業務部有「報價窗口」，行政部有「收發室」。至於研發部內部怎麼排班、哪位工程師負責哪一段，廠商看不到，也不需要知道。

有一次廠商想跳過窗口，直接打給研發部的工程師改規格，被總機擋了下來：「這位同仁不對外，請透過窗口。」小明一開始覺得麻煩，後來才懂：規格只從窗口進來，研發部內部就能放心地調整分工，不怕有人從後門亂改。

研發部底下有一個小組叫「貓咪日記組」。這個小組是研發部的下層單位，看得到研發部所有的內部文件，包括不對外公開的會議紀錄；但它自己的內部文件，研發部的其他人看不到，除非它也開一個窗口。

小明在手機裡把常用的分機存成捷徑，按「報價」就直接撥到業務部的報價窗口，不用每次都從總機轉接。公司的公文裡，大家習慣寫「上級單位」代表直屬的部門，寫「總公司」代表最上層。

| 故事裡 | Rust 裡 |
| --- | --- |
| 一個一個部門 | 模組 `mod` |
| 對外窗口 | `pub`：公開給模組外面使用 |
| 不對外的同仁 | 預設私有：模組外面看不到 |
| 規格只能從窗口進來 | 私有欄位只能透過 `pub` 方法修改 |
| 下層小組看得到上層的內部文件 | 子模組可以使用父模組的私有項目 |
| 手機裡的分機捷徑 | `use`：把長長的路徑帶進來 |
| 「上級單位」「總公司」 | `super`、`crate` |

## 原理

### 1. 模組：把程式分區

```rust
mod cat {
    pub fn meow() {
        println!("喵");
    }
    fn secret() {}            // 沒有 pub：只有 cat 裡面用得到
}

fn main() {
    cat::meow();              // 用 模組::名字 呼叫
    // cat::secret();         // ← 編譯錯誤：私有
}
```

模組像一個資料夾，把相關的函式、struct、enum 放在一起。模組裡的東西**預設私有**，加上 `pub` 才能從外面使用。

### 2. 把模組放到另一個檔案

程式變長時，把模組搬到自己的檔案：

```text
src/
├─ main.rs        ← 寫 mod cat;
├─ cat.rs         ← cat 模組的內容
└─ cat/
   └─ diary.rs    ← cat.rs 裡寫 mod diary; 就會讀這個檔案
```

- `mod cat;`（結尾是分號，不是大括號）告訴編譯器：「去讀 `cat.rs`，它就是 `cat` 模組」。
- **每個檔案都要有人用 `mod` 宣告**，編譯器才會去讀它。只建立 `cat.rs` 卻沒寫 `mod cat;`，那個檔案會被當成不存在。
- 子模組 `diary` 放在 `cat/diary.rs`。舊式寫法 `cat/mod.rs` 也可以，新程式建議用 `cat.rs` 加 `cat/` 資料夾。

> 這個 repo 每一題都是獨立的執行檔，所以今天的檔案放在 `src/bin/q1/main.rs`、`src/bin/q1/cat.rs`。規則完全一樣：`main.rs` 旁邊的 `cat.rs` 就是 `cat` 模組。

### 3. `pub` 要加在哪裡？

```rust
pub struct Cat {
    pub name: String,   // 公開欄位：外面可以直接讀寫
    age: u8,            // 私有欄位：只有模組裡面能碰
}

pub enum Toy { Yarn, Laser, Wand }   // enum 公開，所有變體就跟著公開
```

- 函式、struct、enum、常數、模組，各自都要加 `pub` 才會公開。
- struct 的**欄位要一個一個加 `pub`**。struct 公開、欄位私有，是很常見的設計：外面看得到這個型別，卻只能透過方法操作它。
- enum 公開之後，它的變體全部跟著公開。

### 4. 私有欄位 + 公開方法 = 規則一定會被遵守

```rust
impl Cat {
    pub fn age(&self) -> u8 { self.age }       // 只能讀
    pub fn birthday(&mut self) { self.age += 1; } // 只能一年一年加
}
```

`age` 是私有的，外面的人就不可能寫出 `c.age = 200`。所有修改都得經過 `birthday`，規則寫在一個地方，整個程式就都會遵守。

### 5. 路徑和 `use`

```rust
crate::cat::Cat          // 從最上層（crate 根，也就是 main.rs）開始的絕對路徑
super::mood_score        // 上一層模組裡的 mood_score
self::helper             // 目前這個模組裡的 helper

use crate::cat::{Cat, Toy};   // 一次帶進好幾個
use crate::cat::Mood as M;    // 換個名字
use std::collections::HashMap; // 標準函式庫也是用 use 帶進來
```

`use` 就是分機捷徑：之後直接寫 `Cat`，不用每次都寫 `crate::cat::Cat`。

### 6. 誰看得到誰？

- 父模組**看不到**子模組的私有項目。
- 子模組**看得到**所有祖先模組的項目，包括私有的。

所以 `cat::diary` 可以呼叫 `cat` 裡沒有 `pub` 的函式，`main` 卻不行。測試模組（第 26 天）就是靠這一點，才能測試私有函式。

### 7. 套件、crate、模組

- **模組**：程式裡的一個區塊（今天的主題）。
- **crate**：編譯器一次編譯的單位。`src/main.rs` 是執行檔 crate 的根，`src/lib.rs` 是函式庫 crate 的根（第 29 天會用到）。
- **套件（package）**：一個有 `Cargo.toml` 的專案，可以包含一個函式庫 crate 和好幾個執行檔 crate。

## 對照 Yarncat

Yarncat 的 Rust 程式碼只有兩個檔案。`main.rs` 第 4 行宣告模組、第 20 行把 `Link` 帶進來：

```rust
mod link;           // 讀進 link.rs
// ……
use link::Link;     // 之後直接寫 Link
```

`link.rs` 只公開主程式需要的東西：

| 公開（`pub`） | 私有 |
| --- | --- |
| `pub const PORT` | `struct Inner`（連線狀態） |
| `pub enum Event` | `struct Found`、`struct Conn` |
| `pub struct Status`、`pub struct PeerView`（給狀態視窗顯示的資料，欄位也都是 `pub`） | `fn read_line`、`fn parse_beacon`、`fn clean_name` |
| `pub struct Link`（但欄位全部私有） | `MAX_LINE`、`BEACON_EVERY` 等常數 |
| `pub fn valid_id`、`pub fn new_id` | |

注意 `Link` 本身是公開的，它的欄位 `me`、`name`、`ports`、`sink`、`inner` 卻全都是私有的。`inner` 是一把鎖住連線狀態的 `Mutex`（第 23 天），`main.rs` 碰不到它，只能呼叫 `link.set_on(...)`、`link.set_peer(...)` 這些公開方法，而這些方法都會正確地上鎖、放鎖。換句話說，`main.rs` **不可能**繞過鎖去改連線狀態，因為編譯器不允許。

主程式用 `link::valid_id(...)`、`link::new_id()`、`link::PORT`（第 1057–1065 行）這種「模組::名字」的寫法使用其他公開項目。

`link.rs` 第 670 行的測試模組：

```rust
#[cfg(test)]
mod tests {
    use super::*;
    // ……
}
```

`tests` 是 `link` 的子模組，`use super::*;` 把父模組的**所有**東西帶進來，包括私有的 `read_line`、`parse_beacon`，所以可以直接測試它們。

## 常見錯誤

### 呼叫私有函式

```text
error[E0603]: function `secret` is private
 --> src/main.rs:8:25
  |
8 |     println!("{}", cat::secret());
  |                         ^^^^^^ private function
  |
note: the function `secret` is defined here
 --> src/main.rs:2:5
  |
2 |     fn secret() -> u8 {
  |     ^^^^^^^^^^^^^^^^^
```

### 直接改私有欄位

```text
error[E0616]: field `age` of struct `Cat` is private
  --> src/main.rs:16:7
   |
16 |     c.age = 5;
   |       ^^^ private field
```

這不是要你加 `pub` 了事，先想想：外面真的需要直接改它嗎？通常提供一個方法比較好。

### 找不到模組的檔案

```text
error[E0583]: file not found for module `cat`
 --> src/main.rs:1:1
  |
1 | mod cat;
  | ^^^^^^^^
  |
  = help: to create the module `cat`, create file "src\cat.rs" or "src\cat\mod.rs"
```

檔名要跟模組名稱一樣，而且放在正確的資料夾。

### 忘了寫 `mod`

```text
error[E0433]: cannot find module or crate `cat` in this scope
 --> src/main.rs:2:13
  |
2 |     let c = cat::Cat::new("毛球");
  |             ^^^ use of unresolved module or unlinked crate `cat`
```

`cat.rs` 明明在，卻說找不到？因為 `main.rs` 沒有寫 `mod cat;`，編譯器根本沒去讀它。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

今天每一題都有好幾個檔案，放在資料夾裡：練習在 `src/bin/q1/`，解答在 `examples/q1/`，以此類推。

### 題 1：搬家到 `cat.rs`

把昨天的 `Mood`、`Toy` 搬到 `cat.rs`，在 `main.rs` 用 `mod cat;` 使用它們。練習檔現在把所有東西都寫在 `main.rs`，可以正常執行；搬完之後，輸出要一模一樣。

參考解答的輸出：

```text
😴 在睡覺
🧶 在玩 Laser
🍗 在吃雞肉罐頭，80 克
其他玩具：Yarn、Wand
```

### 題 2：私有的 `age`

讓 `Cat` 的 `age` 欄位保持私有，只透過 `pub fn age(&self) -> u8` 讀取，再試著從 `main` 直接改 `age` 看錯誤。

參考解答的輸出：

```text
毛球 現在 1 歲
過完生日：2 歲
改名：毛球（大胃王）
```

### 題 3（挑戰）：子模組叫父模組的私有函式

`cat.rs` 裡有一個沒有 `pub` 的 `mood_score`。在子模組 `cat/diary.rs` 寫 `summary`，用 `super::mood_score` 算出一天的開心分數；再試試從 `main` 呼叫 `cat::mood_score`，看看錯誤。

參考解答的輸出：

```text
今天 5 筆紀錄，開心分數 10
```

## 小結

- `mod 名字;` 讀進同名的檔案；每個檔案都要被某個 `mod` 宣告才會被編譯。
- 預設私有，加 `pub` 才公開；struct 的欄位要各自加 `pub`。
- 「公開型別 + 私有欄位 + 公開方法」讓規則一定會被遵守，Yarncat 的 `Link` 就是這樣保護它的鎖。
- 子模組看得到父模組的私有項目，反過來不行；測試模組靠這點測試私有函式。

## 延伸閱讀

- 《Rust 程式設計語言》[第 7 章 透過套件、Crate 與模組管理成長中的專案](https://rust-lang.tw/book-tw/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)，特別是 [7.5 將模組拆成不同檔案](https://rust-lang.tw/book-tw/ch07-05-separating-modules-into-different-files.html)
- [Rust by Example：Modules](https://doc.rust-lang.org/rust-by-example/mod.html)
