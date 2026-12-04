# Day 17｜泛型

[← Day 16](../day16/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 18 →](../day18/README.md)

> 第三週：寫出可靠又好讀的程式　·　預計 1 小時

## 今天的目標

- 用泛型 `<T>` 寫一份程式碼，適用很多種型別。
- 用 trait bound（`T: PartialOrd`）規定 `T` 必須會做什麼。
- 看懂 `impl BufRead` 這種參數，以及 `parse::<u32>()` 的 `::<>` 寫法。

## 生活小故事：萬用收納盒

小明的房間越來越亂：毛球的玩具、電池、襪子、充電線全混在一起。他去家居賣場買收納盒，看到一款「萬用收納盒」：盒子不在乎你裝什麼，玩具也好、電池也好，設計圖只有一份。

貨架旁邊還有一款「排序收納盒」，盒蓋上印著規定：「只能放可以比大小的東西」。小明想了想，電池有電量、襪子有尺寸，都能比；毛球的玩具……好像比不出誰大誰小，只好改放萬用的那款。

店員告訴他一個小祕密：「這些盒子雖然只有一份設計圖，但工廠出貨前，會依照你登記要裝的東西，替每一種東西做一個剛好尺寸的版本。所以裝電池的盒子就是專門裝電池的，拿到手不用再調整，用起來跟訂做的一樣順。」

小明買了三個回家，在盒子上貼標籤：「盒子<玩具>」「盒子<電池>」「盒子<襪子>」。同一款盒子，裝不同的東西。

| 故事裡 | Rust 裡 |
| --- | --- |
| 不在乎裝什麼的萬用收納盒 | 泛型 `<T>`：先不決定是哪個型別 |
| 「只能放可以比大小的東西」 | trait bound：`T: PartialOrd` |
| 比不出大小的玩具不能放 | 不符合 bound 的型別，編譯器會拒絕 |
| 工廠替每種東西做專屬版本 | 單態化：編譯時替每個實際型別產生一份程式碼 |
| 用起來跟訂做的一樣順 | 泛型沒有執行時的額外成本 |
| 盒子<電池> | `Vec<i32>`、`Option<String>` 這種寫法 |

## 原理

### 1. 為什麼需要泛型？

```rust
fn largest_i32(xs: &[i32]) -> i32 { /* …… */ }
fn largest_f64(xs: &[f64]) -> f64 { /* 一模一樣的程式碼，只是型別不同 */ }
```

兩個函式的邏輯完全一樣，只差在型別。泛型讓你只寫一份：

```rust
fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T {
    let mut m = xs[0];
    for &x in xs {
        if x > m {
            m = x;
        }
    }
    m
}

largest(&[3, 7, 2]);      // T 是 i32
largest(&[1.5, 0.3]);     // T 是 f64
```

- 函式名稱後面的 `<T>` 宣告「這裡有一個還沒決定的型別，叫它 `T`」。名字可以隨便取，習慣用一個大寫字母。
- 呼叫時，編譯器從參數推斷出 `T` 是什麼。

### 2. trait bound：規定 `T` 要會什麼

如果只寫 `<T>`，編譯器不知道 `T` 能不能用 `>` 比較，`x > m` 就會編譯失敗。`T: PartialOrd + Copy` 的意思是：

- `PartialOrd`：`T` 可以比大小。
- `Copy`：`T` 可以直接複製（才能把 `xs[0]` 拿出來）。
- `+` 表示兩個都要。

`PartialOrd`、`Copy` 這種「型別會做的事」叫 trait，明天會詳細介紹。條件很多時，可以改寫在 `where` 後面，比較好讀：

```rust
fn show_largest<T>(xs: &[T])
where
    T: PartialOrd + Copy + std::fmt::Display,
{
    println!("最大的是 {}", largest(xs));
}
```

### 3. `impl Trait`：參數的簡寫

```rust
fn count_lines(r: impl BufRead) -> usize { r.lines().count() }
// 等於
fn count_lines<R: BufRead>(r: R) -> usize { r.lines().count() }
```

參數只用一次時，`impl BufRead` 讀起來像一句話：「任何會一行一行讀的東西」。

### 4. 泛型 struct 和 enum

```rust
struct Pair<T> {
    a: T,
    b: T,
}

impl<T> Pair<T> {                          // 所有的 Pair<T> 都有 swap
    fn swap(self) -> Pair<T> {
        Pair { a: self.b, b: self.a }
    }
}

impl<T: PartialOrd> Pair<T> {              // 只有能比大小的 Pair<T> 才有 larger
    fn larger(&self) -> &T {
        if self.a >= self.b { &self.a } else { &self.b }
    }
}
```

其實你早就在用泛型了：`Vec<T>`、`Option<T>`、`Result<T, E>`、`HashMap<K, V>` 全都是。`Option<T>` 的定義就是 `enum Option<T> { None, Some(T) }`。

### 5. 明確指定型別：`::<>`

```rust
let n = "42".parse::<u32>().unwrap();   // parse 成 u32
let n: u32 = "42".parse().unwrap();     // 效果一樣：從左邊的型別推斷
```

編譯器推斷不出 `T` 時，用 `::<型別>` 明確告訴它。這個寫法因為長得像一條魚，被暱稱為 turbofish。

### 6. 單態化：泛型沒有執行成本

Rust 在編譯時，會替每個實際用到的型別各產生一份專屬的程式碼：`largest::<i32>`、`largest::<f64>`……執行的時候，跟你手寫兩個函式一模一樣快。代價是編譯稍微慢一點、執行檔稍微大一點。

## 對照 Yarncat

`link.rs` 的 `read_line`（第 620–631 行）從連線讀一行資料：

```rust
fn read_line(r: &mut impl BufRead) -> Option<String> {
    let mut buf = Vec::new();
    let n = r.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf).ok()?;
    // ……
}
```

它不在乎資料從哪裡來，只要求參數「會一行一行讀」（`BufRead`）：

- 正式執行時，傳進來的是包著 TCP 連線的 `BufReader<TcpStream>`。
- 測試時（第 688 行），傳的是 `BufReader::new(data.as_bytes())`，直接讀記憶體裡的字串。

同一份程式碼，不用真的開網路就能測試各種狀況：太長的行、沒有換行就斷線、Windows 的 `\r\n`……這就是泛型最實際的好處。第 26 天會回來看這個測試。

`::<>` 在 Yarncat 裡也到處都是：

```rust
let p = anchor.position.to_physical::<f64>(scale_guess);   // main.rs 第 995 行：換算成 f64 的實體座標
let state = app.state::<Mutex<Settings>>();                // main.rs 第 492 行：取出 Mutex<Settings> 型別的共用狀態
serde_json::from_str::<Value>(&line)                       // link.rs 第 516 行：解析成任意 JSON 值
```

`app.state::<T>()` 是 Tauri 的泛型方法：程式裡登記了好幾種共用狀態，用型別當鑰匙取出你要的那一種。

## 常見錯誤

### 沒寫 bound，就不能比大小

```text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:14
  |
4 |         if x > m {
  |            - ^ - &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(xs: &[T]) -> &T {
  |             ++++++++++++++++++++++
```

編譯器不會假設 `T` 會做任何事，你要用 bound 明講。`help:` 直接告訴你要補哪個 trait。

### 沒有 `Copy` 卻想把元素拿出來

```text
error[E0508]: cannot move out of type `[T]`, a non-copy slice
 --> src/main.rs:2:17
  |
2 |     let mut m = xs[0];
  |                 ^^^^^
  |                 |
  |                 cannot move out of here
  |                 move occurs because `xs[_]` has type `T`, which does not implement the `Copy` trait
  |
help: consider borrowing here
  |
2 |     let mut m = &xs[0];
  |                 +
```

`xs` 是借來的，不能把裡面的元素搬走。兩種修法：加上 `Copy` bound；或者改成回傳參照 `&T`（參考解答的 `largest_ref`），這樣連 `String` 也能用。

### 編譯器推斷不出型別

```text
error[E0284]: type annotations needed
 --> src/main.rs:2:9
  |
2 |     let n = "42".parse().unwrap();
  |         ^        ----- type must be known at this point
  |
help: consider giving `n` an explicit type
  |
2 |     let n: /* Type */ = "42".parse().unwrap();
  |          ++++++++++++
```

`parse` 可以轉成很多種型別，要嘛標 `let n: u32`，要嘛寫 `parse::<u32>()`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：通用的 `largest`

寫 `fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T`，用整數和浮點數陣列各測一次。

參考解答的輸出：

```text
最大的整數：7
最大的浮點數：2.25
最大的字元：貓
字典順序最後的名字：黑糖
```

字元和字串比大小，比的是 Unicode 編號，不是筆畫或注音順序。

### 題 2：`Pair<T>`

寫 `struct Pair<T> { a: T, b: T }`，並幫它加上 `fn swap(self) -> Pair<T>`。

參考解答的輸出：

```text
Pair { a: 1, b: 2 } → Pair { a: 2, b: 1 }
比較大的是 2
交換後：Pair { a: "橘子", b: "毛球" }
```

想一想：`swap` 為什麼收 `self` 而不是 `&self`？如果改成 `&self`，`String` 的 Pair 要怎麼辦？

### 題 3（挑戰）：檔案和字串都能數

寫 `fn count_lines(r: impl std::io::BufRead) -> usize`，分別傳入檔案（`BufReader<File>`）和字串（`"a\nb\nc".as_bytes()`）測試。

提示：`BufRead` 有 `.lines()`，`.count()` 可以數出有幾個。

參考解答的輸出：

```text
檔案有 4 行
字串有 3 行
```

## 小結

- 泛型 `<T>` 讓一份程式碼適用很多型別；`Vec<T>`、`Option<T>`、`Result<T, E>` 都是泛型。
- trait bound（`T: PartialOrd + Copy`）規定 `T` 必須會做什麼；參數只用一次時可以寫 `impl Trait`。
- 推斷不出型別時用 `::<型別>` 明講。
- 編譯器替每個型別產生專屬版本，泛型沒有執行時成本。

## 延伸閱讀

- 《Rust 程式設計語言》[10.1 泛型資料型別](https://rust-lang.tw/book-tw/ch10-01-syntax.html)
- [Rust by Example：Generics](https://doc.rust-lang.org/rust-by-example/generics.html)
