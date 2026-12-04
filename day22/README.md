# Day 22｜智慧指標：Box、Rc、Arc

[← Day 21](../day21/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 23 →](../day23/README.md)

> 第四週：並行、測試與真實世界　·　預計 1 小時

## 今天的目標

- 用 `Box<T>` 把值放到堆積，並用 `Box<dyn Trait>` 裝下「不同型別、相同行為」的東西。
- 用 `Rc<T>` 讓一個值有好幾個擁有者，並理解參照計數。
- 知道 `Arc<T>` 和 `Rc<T>` 的差別，以及錯誤訊息裡 `Send` 的意思。

## 生活小故事：合租公寓的 Wi‑Fi 分享器

小明後來搬進一間三房的合租公寓，室友是阿傑和小美。客廳有一台大家共用的 Wi‑Fi 分享器，門口貼著一塊小白板：「目前在家：3」。誰回家就加一，誰出門就減一。規則只有一條：最後一個出門的人，負責拔掉分享器的插頭省電。只要還有人在家，誰都不能拔。

這台分享器不屬於任何一個人，三個人「共同擁有」它。白板只記人數，不管誰在上網做什麼；但如果有人想改分享器的密碼，就得先跟大家說好、輪流來，不然兩個人同時改，密碼會亂掉。

後來隔壁兩戶也想共用這台分享器的訊號。人一多，大家擔心有人同時在白板上加減會算錯，管委會就把白板換成一台刷卡式的電子計數器，誰進誰出都記得清清楚楚，數字絕對不會亂。

至於小明那座大型貓跳台，房間實在放不下，他在社區租了一間小倉庫來放，鑰匙自己拿著。倉庫是他的，退租那天倉庫就收回。

| 故事裡 | Rust 裡 |
| --- | --- |
| 大家共同擁有的分享器 | 共享所有權 |
| 白板上的「目前在家」人數 | 參照計數（`Rc::strong_count`） |
| 回家加一、出門減一 | `clone` 加一、離開作用域減一 |
| 最後一個出門的人拔插頭 | 計數變成 0 時才釋放 |
| 改密碼要先說好、輪流來 | `Rc`／`Arc` 只給共享的讀；要改得搭配 `RefCell` 或 `Mutex` |
| 一間公寓用白板就夠 | `Rc`：只能在單一執行緒裡用 |
| 好幾戶共用就換電子計數器 | `Arc`：原子計數，可以跨執行緒 |
| 租倉庫放大型貓跳台 | `Box`：把值放到堆積，自己擁有 |

## 原理

### 1. 什麼是智慧指標？

指標就是「記著資料在哪裡」的東西，參照 `&T` 是最簡單的一種。**智慧指標**則是一個 struct，它除了指向資料，還**擁有**資料，並在被丟掉時負責收拾。你其實已經用過了：`String` 和 `Vec` 都是智慧指標。今天介紹三個最常用的。

### 2. `Box<T>`：放到堆積，自己擁有

```rust
let n = Box::new(5);                    // 5 放在堆積上，n 是指向它的指標
println!("{}", *n + 1);                 // 6：用 * 取出裡面的值
let big = Box::new([0u8; 4096]);        // 4096 個位元組放在堆積上
println!("{}", big.len());              // 呼叫方法時會自動解開，用起來跟一般的值一樣
```

`Box` 把值放到堆積上，變數本身只是一個小小的指標。它主要用在三種情況：

1. **大小在編譯時不確定的東西**，例如 `dyn Trait`（下一節）。
2. **遞迴的型別**：一個型別裡面包含自己（例如鏈結串列），不用 `Box` 的話大小會是無限大。
3. **很大的資料**：要搬來搬去時，只搬指標比搬整塊資料快。

### 3. `Box<dyn Trait>`：不同型別，相同行為

```rust
let steps: Vec<Box<dyn Fn(i32) -> i32>> = vec![
    Box::new(|x| x + 1),
    Box::new(|x| x * 2),
];
```

每個閉包的型別都不一樣，大小也可能不一樣，不能直接放進同一個 `Vec`。`dyn Fn(i32) -> i32` 的意思是「某個實作了這個 trait 的東西，具體是誰，執行時才知道」，這叫 **trait 物件**。因為大小不確定，所以要裝在 `Box` 裡。

跟第 17 天的泛型比較：泛型在編譯時就決定型別（每個型別一份程式碼，最快）；`dyn` 在執行時才查要呼叫誰（多一次查表，但可以把不同型別放在一起）。

### 4. `Rc<T>`：好幾個擁有者

```rust
use std::rc::Rc;

let a = Rc::new(String::from("毛球"));   // 計數 1
let b = Rc::clone(&a);                   // 計數 2：不是複製字串，只是多一個擁有者
println!("{}", Rc::strong_count(&a));    // 2
drop(b);                                 // 計數 1
// a 離開作用域：計數 0，字串被釋放
```

- `Rc` = Reference Counted（參照計數）。
- `Rc::clone(&a)` 只是把計數加一，非常便宜。習慣寫 `Rc::clone(&a)` 而不是 `a.clone()`，讓讀的人知道這不是昂貴的完整複製。
- 每個 `Rc` 被丟掉時計數減一，最後一個丟掉時才真正釋放資料。
- `Rc` 只給你**共享的讀**。大家都擁有同一份資料，如果誰都能改，就回到第 8 天的問題了。

### 5. 想改共享的資料？`RefCell<T>`

```rust
use std::cell::RefCell;

let list = Rc::new(RefCell::new(vec![String::from("毛球")]));
let other = Rc::clone(&list);
other.borrow_mut().push(String::from("橘子"));   // 借出可變參照
println!("{:?}", list.borrow());                // ["毛球", "橘子"]
```

`RefCell` 把第 8 天的借用規則（很多個 `&` 或一個 `&mut`）從**編譯時**改到**執行時**檢查：違反規則不會編譯失敗，而是程式直接 panic。`Rc<RefCell<T>>` 是單執行緒裡「共享又可修改」的標準寫法。多執行緒的版本是明天的 `Arc<Mutex<T>>`。

### 6. `Arc<T>`：可以跨執行緒的 `Rc`

```rust
use std::sync::Arc;
use std::thread;

let name = Arc::new(String::from("毛球"));
let mine = Arc::clone(&name);
thread::spawn(move || println!("{mine}")).join().unwrap();
```

`Arc` = Atomically Reference Counted。用法和 `Rc` 一模一樣，差別在計數用「原子操作」加減：好幾個執行緒同時加減也不會算錯（第 24 天會講原子操作）。代價是每次加減都稍微慢一點，所以單執行緒時用 `Rc`，要跨執行緒才用 `Arc`。

### 7. `Send`：能不能交給別的執行緒

`Send` 是一個標記 trait，意思是「這個型別的值可以安全地搬到另一個執行緒」。編譯器會自動判斷每個型別是不是 `Send`：大部分型別都是，`Rc` 不是，因為它的計數不是原子操作。`thread::spawn` 要求閉包是 `Send`，所以把 `Rc` 搬進去就會編譯失敗。

## 對照 Yarncat

`link.rs` 第 92–148 行：

```rust
pub struct Link {
    me: String,
    name: String,
    ports: (u16, u16),
    sink: Box<dyn Fn(Event) + Send + Sync>,
    inner: Mutex<Inner>,
}

impl Link {
    pub fn new(me: String, name: String, ports: (u16, u16),
               sink: impl Fn(Event) + Send + Sync + 'static) -> Arc<Link> {
        Arc::new(Link { me, name, ports, sink: Box::new(sink), inner: Mutex::default() })
    }
}
```

- `sink` 是主程式傳進來的回呼函式。每個閉包的型別都不同，要存成 struct 的欄位，就得統一成 `Box<dyn Fn(Event) + Send + Sync>`。
- `Link::new` 一建立就包成 `Arc<Link>` 回傳，因為很多地方都要同時擁有它：主程式要用它（`main.rs` 第 1068 行用 `app.manage(link.clone())` 交給 Tauri 保管），廣播迴圈的執行緒要用它，每一條 TCP 連線的執行緒也要用它。

`set_on`（第 174–175 行）開執行緒的寫法：

```rust
let link = self.clone();
thread::spawn(move || link.run_loop(run));
```

`self` 的型別是 `&Arc<Self>`，`self.clone()` 只是把計數加一，不是複製整個連線狀態。新執行緒拿著自己那份 `Arc`，主程式就算先結束這段函式，連線狀態也不會被釋放；等到所有執行緒都結束、最後一份 `Arc` 被丟掉，`Link` 才會被收拾。

## 常見錯誤

### 把 `Rc` 交給另一個執行緒

```text
error[E0277]: `Rc<String>` cannot be sent between threads safely
 --> src/main.rs:7:27
  |
7 |       let h = thread::spawn(move || {
  |               ------------- ^------
  |               |             |
  |  _____________|_____________within this `{closure@src/main.rs:7:27: 7:34}`
  | |             |
  | |             required by a bound introduced by this call
8 | |         println!("{b}");
9 | |     });
  | |_____^ `Rc<String>` cannot be sent between threads safely
  |
  = help: within `{closure@src/main.rs:7:27: 7:34}`, the trait `Send` is not implemented for `Rc<String>`
```

把 `Rc` 換成 `Arc`。

### 透過 `Rc` 修改資料

```text
error[E0596]: cannot borrow data in an `Rc` as mutable
 --> src/main.rs:5:5
  |
5 |     a.push_str("貓");
  |     ^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<String>`
```

`Rc` 只給共享的讀。需要修改，就用 `Rc<RefCell<T>>`（單執行緒）或 `Arc<Mutex<T>>`（多執行緒）。

### `RefCell` 同時借出兩個可變參照

```text
thread 'main' (10504) panicked at src/main.rs:9:21:
RefCell already borrowed
```

`RefCell` 在執行時檢查借用規則，違反就 panic。所以 `borrow_mut()` 拿到的東西要盡快用完、盡快放掉。

### 遞迴型別沒有 `Box`

```text
error[E0072]: recursive type `Toys` has infinite size
 --> src/main.rs:1:1
  |
1 | enum Toys {
  | ^^^^^^^^^
2 |     Empty,
3 |     More(String, Toys),
  |                  ---- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
3 |     More(String, Box<Toys>),
  |                  ++++    +
```

`Toys` 裡面又有一個 `Toys`，大小算不完。用 `Box<Toys>` 的話，裡面只放一個固定大小的指標。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：觀察計數

建立 `let a = Rc::new(String::from("毛球"));`，clone 兩次後印出 `Rc::strong_count(&a)`，再讓其中一個離開作用域後印一次。

參考解答的輸出：

```text
建立之後：1
clone 一次：2
clone 兩次：3（c 也看得到 毛球）
c 離開之後：2
a 和 b 指著同一份資料嗎？true
丟掉 b 之後：1
```

### 題 2：閉包清單

建立 `Vec<Box<dyn Fn(i32) -> i32>>`，放入三個不同的閉包，依序套用在數字 10 上。

參考解答的輸出：

```text
一開始：10
加 1 → 11
乘 2 → 22
減 3 → 19
```

### 題 3（挑戰）：從 `Rc` 換成 `Arc`

把題 1 的 `Rc` 傳進 `thread::spawn` 看編譯錯誤，換成 `Arc` 修好，並說明錯誤訊息裡 `Send` 的意思。

參考解答的輸出（三個執行緒印出的順序，每次執行都可能不同）：

```text
執行緒 2 看到：毛球（目前共有 4 份 Arc）
執行緒 3 看到：毛球（目前共有 4 份 Arc）
執行緒 1 看到：毛球（目前共有 4 份 Arc）
全部結束後，計數回到 1
```

想一想：為什麼執行緒裡印出的計數可能是 4，也可能是 3 或 2？

## 小結

- 智慧指標擁有資料並負責收拾；`String`、`Vec` 也是智慧指標。
- `Box<T>`：放到堆積；`Box<dyn Trait>` 把不同型別、相同行為的東西放在一起。
- `Rc<T>`：單執行緒的共享所有權，`clone` 只是計數加一，計數歸零才釋放；要修改就配 `RefCell`。
- `Arc<T>`：跨執行緒版的 `Rc`，計數是原子操作；`Rc` 不是 `Send`，所以不能交給別的執行緒。

## 延伸閱讀

- 《Rust 程式設計語言》[第 15 章 智慧指標](https://rust-lang.tw/book-tw/ch15-00-smart-pointers.html)、[17.2 允許不同型別數值的特徵物件](https://rust-lang.tw/book-tw/ch17-02-trait-objects.html)
- [Rust by Example：Box, stack and heap](https://doc.rust-lang.org/rust-by-example/std/box.html)、[Arc](https://doc.rust-lang.org/rust-by-example/std/arc.html)
