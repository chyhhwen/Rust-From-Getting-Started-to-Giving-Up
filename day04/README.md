# Day 4｜tuple、陣列與型別別名

[← Day 3](../day03/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 5 →](../day05/README.md)

> 第一週：打地基　·　預計 1 小時

## 今天的目標

- 用 tuple 把幾個不同型別的值綁在一起，會用 `.0` 和解構把它拆開。
- 用陣列 `[T; N]` 存一排固定數量、同型別的值。
- 用 `type` 幫長長的型別取一個好讀的名字。

## 生活小故事：外送單和置物櫃

小明加班到很晚，用外送 App 幫自己點了晚餐，也順便幫毛球訂了一袋貓砂。外送員手上的單子只寫三件事：（貓咪路 12 號 5 樓, 0912-345-678, 520 元）。地址是一串字，電話是一組號碼，金額是一個數字，三種完全不同的資料綁成一張單子一起出門。外送員從來不會問「第四欄是什麼」，因為這種單子永遠就是這三欄，順序也固定：第一欄地址、第二欄電話、第三欄金額。

到了樓下，外送員把單子「拆開來用」：照第一欄找門牌，打第二欄的電話，跟小明收第三欄的錢。

小明公司一樓有一排置物櫃，剛好 6 格，每一格都一樣大。設計這棟樓的工程師很有個性，把櫃子編號從 0 號開始。管理員說得很清楚：這排就是 6 格，不能臨時加第 7 格；你要是去開 6 號櫃，那一格根本不存在，警衛會直接把你攔下來。

外送員之間不會說「地址電話金額三件組」，太長了，大家都叫它「外送單」。名字變短了，東西還是那三欄，只是換個叫法。

| 故事裡 | Rust 裡 |
| --- | --- |
| 外送單（地址, 電話, 金額） | tuple：不同型別綁在一起，長度固定 |
| 第一欄、第二欄 | `.0`、`.1`：依位置取值 |
| 外送員把單子拆開來用 | 解構：`let (addr, phone, price) = order;` |
| 一排固定 6 格的置物櫃 | 陣列 `[T; 6]`：同型別、長度固定 |
| 編號從 0 開始，沒有 6 號櫃 | 索引從 0 開始，超出範圍會被擋下 |
| 「外送單」這個簡稱 | `type`：型別別名 |

## 原理

### 1. tuple：把不同型別綁在一起

```rust
let order: (&str, &str, u32) = ("貓咪路 12 號 5 樓", "0912-345-678", 520);

println!("{}", order.0);   // 貓咪路 12 號 5 樓
println!("{}", order.2);   // 520
println!("{order:?}");     // ("貓咪路 12 號 5 樓", "0912-345-678", 520)
```

- 用小括號包起來，元素之間用逗號隔開，每個位置可以是不同型別。
- 長度和每個位置的型別都是固定的，`(&str, &str, u32)` 就是這個 tuple 的完整型別。
- 用 `.0`、`.1`、`.2` 依位置取值，從 0 開始數。
- 要印出整個 tuple，用 `{:?}`（除錯格式）。

### 2. 解構：一次拆成好幾個變數

```rust
let (addr, phone, price) = order;
println!("送到 {addr}，收 {price} 元");

let (_, _, price_only) = order;  // 不要的位置寫 _
```

左邊寫一個「長得跟 tuple 一樣」的模式，值就依序放進變數裡。比起 `order.2`，`price` 這個名字好讀得多。這種「用模式拆開資料」的寫法，第 12 天會大量使用。

### 3. 空 tuple `()`

沒有任何元素的 tuple 寫成 `()`，唸作 unit，意思是「沒有值」。沒有回傳值的函式，其實就是回傳 `()`。明天講函式時會再遇到它。

### 4. 陣列：一排固定數量、同型別的值

```rust
let lockers: [u32; 6] = [10, 20, 30, 40, 50, 60];
let empty = [0; 6];               // 6 個 0，寫法是 [值; 數量]

println!("{}", lockers[0]);       // 10：索引從 0 開始
println!("{}", lockers.len());    // 6
println!("{}", lockers.contains(&30)); // true
println!("{empty:?}");            // [0, 0, 0, 0, 0, 0]
```

- 型別寫成 `[元素型別; 長度]`，**長度是型別的一部分**：`[u32; 6]` 和 `[u32; 7]` 是不同的型別。
- 所有元素必須是同一種型別。
- 大小在編譯時就確定，所以陣列通常直接放在堆疊上，建立和存取都很快。
- 需要「可以變長變短」的清單時，用第 14 天的 `Vec`。

### 5. 索引超出範圍

```rust
let i = 6;
println!("{}", lockers[i]); // 執行時 panic：index out of bounds
```

Rust 每次用索引取值都會檢查範圍，超出就立刻停下來，絕不會讀到陣列外面的記憶體。如果索引是寫死的常數（例如 `lockers[6]`），編譯器甚至在編譯時就會擋下來。

### 6. `type`：幫型別取別名

```rust
type Rect = (i32, i32, u32, u32);   // (x, y, 寬, 高)

fn area(r: Rect) -> u32 { r.2 * r.3 }
```

`type` 只是「另一個名字」，不會產生新型別：`Rect` 和 `(i32, i32, u32, u32)` 完全一樣，可以混著用。它的價值是讓程式「說人話」：看到 `Rect` 就知道這是一個矩形，而不是隨便四個數字。

如果你希望欄位有名字（`r.width` 而不是 `r.2`），或希望編譯器擋住「把別的四個數字誤當成矩形」，就要用第 10 天的 struct。

## 對照 Yarncat

`main.rs` 裡有三個用到今天觀念的定義：

```rust
type Rect = (i32, i32, u32, u32);   // 第 189 行：(x, y, 寬, 高)
const PICTURE_EXTS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];   // 第 59 行
const STATUS_SIZE: (f64, f64) = (360.0, 500.0);   // 第 894 行：狀態視窗的寬高
```

- `Rect` 是長條視窗的位置和大小。`apply_rect`（第 232–236 行）用 `r.0`、`r.1` 取座標、`r.2`、`r.3` 取寬高，把視窗搬到該去的地方。
- `PICTURE_EXTS` 是長度 6 的陣列，`is_picture` 用 `.contains()` 判斷副檔名在不在裡面。圖片格式不會在執行時改變，所以用固定長度的陣列就夠了。
- `STATUS_SIZE` 是 `(寬, 高)` 兩個浮點數組成的 tuple。

`watch_cursor` 第 303 行一次把 tuple 拆成四個變數：

```rust
let Some((left, top, w, h)) = strip else {
    continue;
};
```

`strip` 的型別是「可能有、也可能沒有的 `Rect`」（第 11 天的 `Option`），這行的意思是「有的話就拆成 `left, top, w, h` 四個變數，沒有就跳過這一輪」。

最後看第 952 行的註解：

```rust
/// 圖示的位置用 tauri::Rect 寫全名：上面長條用的 Rect 是另一個同名的 (x, y, 寬, 高)
```

Tauri 自己也有一個叫 `Rect` 的型別，跟 Yarncat 的別名撞名了，所以這裡要寫全名 `tauri::Rect` 區分。這就是取別名的小代價：名字取得太通用，就可能跟別人撞名。

## 常見錯誤

### tuple 沒有那一格

```text
error[E0609]: no field `4` on type `(i32, i32, u32, u32)`
 --> src/main.rs:3:22
  |
3 |     println!("{}", r.4);
  |                      ^ unknown field
  |
  = note: available fields are: `0`, `1`, `2`, `3`
```

四個元素的 tuple 只有 `.0` 到 `.3`，從 0 開始數。

### 陣列長度跟型別寫的不一樣

```text
error[E0308]: mismatched types
 --> src/main.rs:2:27
  |
2 |     let exts: [&str; 3] = ["png", "jpg"];
  |               ---------   ^^^^^^^^^^^^^^ expected an array with a size of 3, found one with a size of 2
  |               |
  |               expected due to this
```

長度是型別的一部分，說好 3 個就要剛好 3 個。

### 索引超出範圍

索引是寫死的常數時，編譯就會失敗：

```text
error: this operation will panic at runtime
 --> src/main.rs:3:20
  |
3 |     println!("{}", lockers[6]);
  |                    ^^^^^^^^^^ index out of bounds: the length is 6 but the index is 6
```

索引是執行時才知道的值時，會在執行時 panic：

```text
thread 'main' (9360) panicked at src/main.rs:4:20:
index out of bounds: the len is 6 but the index is 6
```

長度 6 的陣列，合法的索引是 0 到 5。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：拆開長條的位置

宣告 `let r: (i32, i32, u32, u32) = (0, 930, 1920, 150);`，用解構印出「長條在 (0, 930)，大小 1920×150」。

參考解答的輸出：

```text
長條在 (0, 930)，大小 1920×150
用位置取值：x = 0，寬 = 1920
面積：288000 平方像素
r 還在：(0, 930, 1920, 150)
```

### 題 2：副檔名在不在清單裡

寫 `fn is_ext_ok(ext: &str) -> bool`，判斷副檔名在不在 `PICTURE_EXTS` 裡。

提示：陣列有 `.contains(&值)`。`PICTURE_EXTS` 的元素型別是 `&str`，所以要傳 `&ext`。

參考解答的輸出：

```text
 png → true
 gif → true
 txt → false
 PNG → false
不分大小寫：PNG → true
清單裡有 6 種副檔名，第一種是 png
```

想一想：`PNG` 為什麼是 `false`？Yarncat 的 `is_picture` 怎麼處理大小寫？（答案在參考解答的 `is_ext_ok_ignore_case`。）

### 題 3（挑戰）：矩形的中心點

寫 `fn center(r: Rect) -> (f64, f64)` 回傳矩形中心點，並用它算出 `(100, 200, 360, 500)` 的中心。

提示：中心 x = 左邊 x + 寬 / 2。先把整數轉成 `f64` 再算，寬是奇數時才不會算錯。

參考解答的輸出：

```text
中心點：(280.0, 450.0)
寬是奇數時：(180.5, 75.0)
```

## 小結

- tuple 把不同型別綁在一起，用 `.0` 或解構取值；解構時用 `_` 略過不要的位置。
- 陣列 `[T; N]` 是 N 個同型別的值，長度是型別的一部分，索引從 0 開始、超出範圍一定會被擋下。
- `type` 只是別名，讓程式好讀；想要有名字的欄位，等第 10 天的 struct。

## 延伸閱讀

- 《Rust 程式設計語言》[3.2 資料型別（複合型別）](https://rust-lang.tw/book-tw/ch03-02-data-types.html)
- [Rust by Example：Tuples](https://doc.rust-lang.org/rust-by-example/primitives/tuples.html)、[Arrays and Slices](https://doc.rust-lang.org/rust-by-example/primitives/array.html)
