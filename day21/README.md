# Day 21｜迭代器

[← Day 20](../day20/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 22 →](../day22/README.md)

> 第三週：寫出可靠又好讀的程式　·　預計 1 小時

## 今天的目標

- 知道迭代器是什麼：一個會「一次給一個」的東西，`for` 迴圈背後就是它。
- 會用 `map`、`filter`、`enumerate`、`take` 這些轉接器，以及 `collect`、`sum`、`count` 這些消費者。
- 理解「惰性」：沒有消費者，轉接器什麼都不做。

## 生活小故事：迴轉壽司的輸送帶

小明和同事們下班後去吃迴轉壽司。一盤一盤的壽司沿著輸送帶從面前經過，每來一盤，小明就決定拿或不拿：鮭魚拿，小黃瓜卷不拿。拿到之後，他會先淋一點醬油，再放到自己面前。吃完的盤子一個個疊起來，最後店員數盤子結帳。

小明發現這家店的輸送帶很聰明：店裡沒有客人的時候，師傅根本不捏壽司，輸送帶空轉；只有客人坐下來開始拿盤子，廚房才一盤一盤地送出來。

阿傑有個習慣：他拿的每一盤都會在心裡標上順序，「第 1 盤、第 2 盤……」，好記得哪一盤是什麼時候拿的。

小美最愛的玩法則是「只拿前三盤鮭魚就收手」：拿到第三盤之後，就算還有鮭魚經過，她也不再伸手。

結帳時，店員只看疊起來的盤子。從輸送帶到結帳，整個流程一氣呵成，沒有人需要拿紙筆一盤一盤地記。

| 故事裡 | Rust 裡 |
| --- | --- |
| 一盤一盤經過的輸送帶 | 迭代器：每次 `next()` 給下一個元素 |
| 決定拿或不拿 | `filter` |
| 淋醬油 | `map` |
| 盤子疊起來結帳 | `collect`、`sum`、`count` 這些消費者 |
| 沒有客人就不捏壽司 | 迭代器是惰性的：沒有消費者就什麼都不做 |
| 標上第幾盤 | `enumerate` |
| 只拿前三盤就收手 | `take(3)` |

## 原理

### 1. 迭代器是什麼？

任何實作了 `Iterator` trait 的東西，只要提供一個方法：

```rust
fn next(&mut self) -> Option<Self::Item>;
```

每呼叫一次 `next()`，就給你 `Some(下一個元素)`，沒有了就給 `None`。`for` 迴圈其實就是不斷呼叫 `next()`，直到 `None`：

```rust
let v = vec![10, 20, 30];
let mut it = v.iter();
println!("{:?}", it.next());   // Some(10)
println!("{:?}", it.next());   // Some(20)
println!("{:?}", it.next());   // Some(30)
println!("{:?}", it.next());   // None
```

### 2. 三種取得迭代器的方式

| 方法 | 給你什麼 | 原本的集合 |
| --- | --- | --- |
| `v.iter()` | `&T`（借來讀） | 還在，照樣能用 |
| `v.iter_mut()` | `&mut T`（借來改） | 還在，內容可能被改了 |
| `v.into_iter()` | `T`（拿走） | 被用掉了 |

`for x in &v` 等於 `for x in v.iter()`，`for x in v` 等於 `for x in v.into_iter()`。

### 3. 轉接器：一站一站加工

```rust
let names = vec!["a.png", "b.txt", "c.jpg"];

let pics: Vec<String> = names
    .iter()                                   // &&str 一個一個出來
    .filter(|n| n.ends_with(".png") || n.ends_with(".jpg")) // 只留圖片
    .map(|n| n.to_uppercase())                // 轉成大寫的 String
    .collect();                               // 收成 Vec
// ["A.PNG", "C.JPG"]
```

常用的轉接器：

| 轉接器 | 做什麼 |
| --- | --- |
| `map(f)` | 每個元素換個樣子 |
| `filter(f)` | 只留 `f` 回答 `true` 的 |
| `filter_map(f)` | `f` 回傳 `Option`：`Some` 的留下並取出值，`None` 的丟掉 |
| `enumerate()` | 變成 `(索引, 元素)` |
| `take(n)` / `skip(n)` | 只拿前 n 個 / 跳過前 n 個 |
| `rev()` | 反過來 |
| `zip(other)` | 兩條輸送帶配對成 `(a, b)` |
| `copied()` / `cloned()` | `&T` 變成 `T`（複製） |

### 4. 消費者：真正讓輸送帶動起來

```rust
let v = vec![3, 1, 4, 1, 5];
v.iter().sum::<i32>();             // 14
v.iter().count();                  // 5
v.iter().max();                    // Some(5)
v.iter().any(|&x| x > 4);          // true
v.iter().all(|&x| x > 0);          // true
v.iter().find(|&&x| x > 3);        // Some(4)
v.iter().position(|&x| x == 4);    // Some(2)
let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
```

`collect()` 可以收成很多種東西：`Vec`、`String`、`HashMap`、`BTreeMap`、`HashSet`……所以通常要在左邊標出型別，告訴它要收成什麼。

### 5. 惰性：沒有消費者就什麼都不做

```rust
names.iter().map(|n| println!("{n}"));   // 什麼都不會印！
```

`map` 只是把「要做什麼」記下來，並沒有真的去做。要等 `for`、`collect`、`sum` 這類消費者開始要元素，整條鏈才會一個一個動起來。編譯器會對上面這種寫法發出警告。

惰性的好處是：`take(3)` 拿到 3 個就停，後面的元素根本不會被處理；一條很長的鏈也不會產生一堆中間的暫存 `Vec`。

### 6. 零成本抽象

迭代器鏈經過編譯器最佳化後，通常跟你手寫的 `for` 迴圈一樣快，有時候甚至更快（例如省掉索引的範圍檢查）。所以不用為了效能刻意避開它，選好讀的寫法就好。

## 對照 Yarncat

`list_pictures`（`main.rs` 第 86–91 行）一條鏈列出圖片資料夾裡能用的圖片：

```rust
entries
    .filter_map(|e| e.ok())                              // 讀不到的項目丟掉
    .filter(|e| is_picture(&e.path()))                   // 只留圖片
    .filter_map(|e| e.file_name().into_string().ok())    // 轉成 String，不是合法 UTF-8 的丟掉
    .filter(|name| !name.starts_with('.'))               // 排除 macOS 的 ._ 隱藏檔
    .collect()                                           // 收成 Vec<String>
```

`entries` 是 `std::fs::read_dir` 給的迭代器，每個元素都是 `Result`（讀某個項目可能失敗）。`filter_map(|e| e.ok())` 一次做兩件事：失敗的丟掉、成功的取出值。整條鏈讀起來就是一句話：「讀資料夾 → 丟掉讀不到的 → 只留圖片 → 轉成檔名 → 排除隱藏檔 → 收起來」。

`list_screens`（第 569–587 行）用 `enumerate()` 幫螢幕編號，再 `map` 成給狀態視窗顯示的 `Screen`：

```rust
monitors
    .iter()
    .enumerate()
    .map(|(i, m)| {
        // ……
        Screen { label: format!("螢幕 {}：{}×{}{}", i + 1, m.size().width, m.size().height, ...), ... }
    })
    .collect()
```

`link.rs` 的 `new_id`（第 660–666 行）用範圍當迭代器，產生 10 個字元的電腦代號：

```rust
(0..10)
    .map(|_| {
        let d = (n % 36) as u32;
        n /= 36;
        char::from_digit(d, 36).unwrap_or('0')
    })
    .collect()
```

`0..10` 跑 10 次，每次從一個大數字裡取出一位 36 進位的數字（0–9、a–z），`collect()` 直接收成 `String`。

## 常見錯誤

### 忘了消費者

```text
warning: unused `Map` that must be used
 --> src/main.rs:3:5
  |
3 |     names.iter().map(|n| println!("{n}"));
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: iterators are lazy and do nothing unless consumed
```

`iterators are lazy and do nothing unless consumed`：迭代器是惰性的，沒有被消費就什麼都不做。只是想「對每個元素做一件事」，用 `for` 迴圈或 `.for_each(...)`。

### `collect` 不知道要收成什麼

```text
error[E0283]: type annotations needed
 --> src/main.rs:3:9
  |
3 |     let pics = names.iter().filter(|n| n.ends_with(".png")).collect();
  |         ^^^^                                                ------- type must be known at this point
  |
help: consider giving `pics` an explicit type
  |
3 |     let pics: Vec<_> = names.iter().filter(|n| n.ends_with(".png")).collect();
  |             ++++++++
```

`Vec<_>` 的 `_` 表示「元素型別請自己推斷」。

### 元素型別跟想收的不一樣

```text
error[E0277]: a value of type `Vec<String>` cannot be built from an iterator over elements of type `&&str`
 --> src/main.rs:3:74
  |
3 |     let pics: Vec<String> = names.iter().filter(|n| n.ends_with(".png")).collect();
  |                                                                          ^^^^^^^ value of type `Vec<String>` cannot be built from `std::iter::Iterator<Item=&&str>`
```

`names.iter()` 給的是 `&&str`（借來的 `&str`），不能直接收成 `Vec<String>`。在 `collect` 前面加一站 `.map(|n| n.to_string())`，或改收成 `Vec<&&str>`／加 `.copied()` 收成 `Vec<&str>`。編譯器還會列出「Item 在哪一站變成什麼型別」，照著往回找就知道要在哪裡轉換。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰，本週複習） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：挑出圖片檔

給 `vec!["a.png", "b.txt", ".c.jpg", "d.GIF"]`，用一條鏈留下圖片檔（不分大小寫、排除 `.` 開頭）。

參考解答的輸出：

```text
["a.png", "d.GIF"]
手寫迴圈的結果一樣：["a.png", "d.GIF"]
```

### 題 2：幫螢幕編號

用 `enumerate` 把 `["1920×1080", "2560×1440"]` 印成「螢幕 1：1920×1080」。

參考解答的輸出：

```text
螢幕 1：1920×1080
螢幕 2：2560×1440
["螢幕 1：1920×1080", "螢幕 2：2560×1440"]
```

### 題 3（挑戰，本週複習）：最近 7 天的總和

給日記 `BTreeMap<String, BTreeMap<String, u64>>`，用迭代器算出最近 7 天每個欄位的總和，結果是 `BTreeMap<String, u64>`。第 30 天會用到。

提示：`days.values().rev().take(n)` 從最新的一天往回拿 n 天；再用第 14 天的 `entry(...).or_default()` 加總。練習檔裡的假日記有 10 天，第 1 天摸 1 次、第 10 天摸 10 次，隔天玩一次雷射光。

參考解答的輸出：

```text
最近 7 天：{"pets": 49, "toy_laser_sec": 180}
最近 30 天（其實只有 10 天）：{"pets": 55, "toy_laser_sec": 300}
最近 0 天：{}
```

自己驗算看看：最近 7 天是第 4 到第 10 天，4 + 5 + … + 10 = 49。

## 小結

- 迭代器每次 `next()` 給一個元素；`iter()` 借來讀、`iter_mut()` 借來改、`into_iter()` 拿走。
- 轉接器（`map`、`filter`、`enumerate`、`take`……）是惰性的，要有消費者（`collect`、`sum`、`count`、`for`……）才會動。
- `collect()` 要知道收成什麼型別；元素型別不對時，在前面加一站 `map` 轉換。
- 迭代器鏈跟手寫迴圈一樣快，選好讀的寫法。

## 延伸閱讀

- 《Rust 程式設計語言》[13.2 使用疊代器來處理一系列的項目](https://rust-lang.tw/book-tw/ch13-02-iterators.html)、[13.4 比較效能：迴圈 vs. 疊代器](https://rust-lang.tw/book-tw/ch13-04-performance.html)
- [標準函式庫文件：`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html)：左邊列出了所有轉接器和消費者。
