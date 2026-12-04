# Day 9｜字串與 slice

[← Day 8](../day08/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 10 →](../day10/README.md)

> 第二週：用型別說話　·　預計 1 小時

## 今天的目標

- 分清楚 `String`（擁有的文字）和 `&str`（借來的一段文字）。
- 知道 Rust 字串是 UTF-8：`len()` 算的是位元組，不是字數。
- 會用 slice `&x[a..b]` 借用一段連續的資料。

## 生活小故事：毛球的成長日記和書籤

小明替毛球準備了一本成長日記，從領養那天開始寫：第一次打預防針、第一次抓壞沙發、第一次自己跳上冰箱。這本日記是小明的，他可以隨時翻到最後面接著寫；本子寫滿了，就換一本更厚的，把舊內容整本抄過去。

同事阿傑想看「第一次跳上冰箱」那段。小明沒有把那幾頁撕下來給他，而是在那一段夾了一張書籤：「從這裡讀到這裡。」書籤本身不包含任何文字，它只是指著小明日記裡的某一段。哪天小明把日記丟了，那張書籤也就什麼都指不到了。

客廳牆上貼著一張印好的海報：「毛球，歡迎回家！」這張海報從搬進來那天就在，也會一直在，誰都可以隨時指著它念。

有一天小美問：「這段寫了幾個字？」小明說：「我數一下佔了幾格……」小美笑他：「格數跟字數不一樣啦。」小明的筆記本每個英文字母只佔一格，一個中文字卻要佔三格。如果書籤剛好夾在一個中文字的中間，讀出來就是半個字，根本念不出來。

| 故事裡 | Rust 裡 |
| --- | --- |
| 小明擁有、可以接著寫的日記本 | `String`：擁有、可以增長的 UTF-8 文字 |
| 夾在某一段的書籤 | `&str`：借來的一段文字（字串 slice） |
| 日記丟了，書籤就指不到東西 | slice 不能比原本的 `String` 活得更久 |
| 牆上一直都在的海報 | 字串字面值 `"..."`，型別是 `&'static str` |
| 格數跟字數不一樣 | `.len()` 是位元組數，`.chars().count()` 才是字數 |
| 書籤夾在中文字中間 | 在一個字的中間切 slice，程式會 panic |

## 原理

### 1. `String` 和 `&str`

```rust
let poster: &str = "毛球，歡迎回家！";      // 字面值：寫死在程式裡，程式結束前都在
let mut diary = String::from("第一天：");   // String：擁有、可以修改
diary.push_str("打預防針");                 // 接著寫
diary.push('。');                           // 加一個字元
let part: &str = &diary[0..9];              // 借用前面一段（位元組 0 到 8）
println!("{part}");                         // 第一天
```

| | `String` | `&str` |
| --- | --- | --- |
| 是誰的 | 自己擁有 | 借來的 |
| 能不能改 | 可以（變數要是 `mut`） | 不行 |
| 放在哪 | 文字放在堆積 | 指向別人的文字（`String` 裡的，或寫死在程式裡的） |
| 怎麼來 | `String::from("..")`、`"..".to_string()`、`format!(..)` | `"..."`、`&s[..]`、`s.as_str()` |

### 2. 函式參數優先用 `&str`

```rust
fn greet(name: &str) {
    println!("哈囉，{name}");
}

let owned = String::from("毛球");
greet(&owned);   // &String 會自動轉成 &str
greet("橘子");   // 字面值本來就是 &str
```

參數寫 `&str`，`String` 和字面值都能傳進來；寫 `&String` 的話，就只收 `String`。所以只是要讀文字的函式，參數一律寫 `&str`。

### 3. UTF-8：位元組不等於字數

Rust 的字串一律用 UTF-8 編碼：英文字母和數字 1 個位元組，常用中文字 3 個，emoji 4 個。

```rust
let name = "毛球貓";
println!("{}", name.len());             // 9：位元組數
println!("{}", name.chars().count());   // 3：字數
```

所以 Rust **不讓你用 `s[0]` 取「第一個字」**：第 0 個位元組只是「毛」的三分之一，拿出來沒有意義。想一個字一個字處理，用 `.chars()`；想看位元組，用 `.bytes()` 或 `.as_bytes()`。

### 4. slice：借用一段連續的資料

```rust
let s = String::from("hello 毛球");
let hello: &str = &s[0..5];   // "hello"：位元組 0～4
let cat: &str = &s[6..];      // "毛球"：從位元組 6 到最後

let nums = [10, 20, 30, 40];
let middle: &[i32] = &nums[1..3];   // [20, 30]：陣列、Vec 也能切
```

- `a..b` 不含 `b`；`..b` 從頭開始；`a..` 到最後；`..` 是全部。
- 字串的範圍是**位元組**位置，切在一個字的中間會 panic（見「常見錯誤」）。
- 陣列和 `Vec` 切出來的型別是 `&[T]`。函式參數寫 `&[T]`，陣列、`Vec`、別人切出來的一段都能傳進來，跟 `&str` 是同一個道理。

### 5. 常用的字串方法

```rust
let s = "  Hello, 毛球  ";
s.trim();                       // "Hello, 毛球"：去掉頭尾空白
s.trim().starts_with("Hello");  // true
s.contains("毛球");              // true
s.replace("毛球", "橘子");       // 新的 String："  Hello, 橘子  "
s.to_uppercase();               // 新的 String："  HELLO, 毛球  "
"a b  c".split_whitespace();    // 依空白切成 "a"、"b"、"c"
format!("{}-{}", "2026", "12"); // 新的 String："2026-12"
```

注意哪些方法回傳 `&str`（借用原本的文字，例如 `trim`）、哪些回傳新的 `String`（例如 `replace`、`format!`）。回傳 `&str` 的結果，不能活得比原本的字串更久。

## 對照 Yarncat

貓咪日記的日期要是 `YYYY-MM-DD`，`valid_day`（`main.rs` 第 646–650 行）這樣檢查：

```rust
fn valid_day(day: &str) -> bool {
    let b = day.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}
```

- 參數是 `&str`，只是借來看。
- 合法的日期只會是英文數字和 `-`，每個都剛好 1 個位元組，所以轉成位元組逐一比對最簡單。如果有人傳進全形數字或中文，位元組數就不會剛好是 10，第一關就被擋下來。
- `b'-'` 是「`-` 這個字元的位元組值」。

`read_dlc_file` 第 183 行的 `code.trim_start_matches('\u{feff}')` 去掉檔案最前面的 BOM：Windows 記事本存成 UTF-8 時，有時會在開頭多塞一個看不見的 `\u{feff}`，不去掉的話，DLC 的 JavaScript 第一個字就會壞掉。它回傳的是 `&str`（指著原本文字去掉開頭之後的那一段），後面再用 `.to_string()` 做成自己的 `String`。

`link.rs` 第 317 行處理從網路收到的資料：

```rust
Ok((n, from)) => self.on_beacon(&udp, &buf[..n], from),
```

`buf` 是一塊固定大小的緩衝區，這次只收到 `n` 個位元組，`&buf[..n]` 就只把收到的那一段借給 `on_beacon`，不用複製，也不會讓它讀到後面殘留的舊資料。

## 常見錯誤

### 用整數索引字串

```text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:22
  |
3 |     let first = name[0];
  |                      ^ string indices are ranges of `usize`
  |
  = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
  = note: you can use `.chars().nth()` or `.bytes().nth()`
```

字串不能用 `s[0]` 取字，訊息已經建議改用 `.chars().nth(0)`（第幾個字）或 `.bytes().nth(0)`（第幾個位元組）。

### 切在一個字的中間

```text
thread 'main' (17820) panicked at src/main.rs:4:25:
end byte index 1 is not a char boundary; it is inside '毛' (bytes 0..3 of string)
```

「毛」佔位元組 0～2，切到位元組 1 就是切在字的中間。處理中文時，盡量用 `.chars()` 一個字一個字處理，不要自己算位元組位置。

### `String` 和 `&str` 搞混

```text
error[E0308]: mismatched types
 --> src/main.rs:2:24
  |
2 |     let name: String = "毛球";
  |               ------   ^^^^^^ expected `String`, found `&str`
  |               |
  |               expected due to this
  |
help: try using a conversion method
  |
2 |     let name: String = "毛球".to_string();
  |                              ++++++++++++
```

字面值是 `&str`，要變成 `String` 就用 `.to_string()` 或 `String::from(...)`。反過來，`String` 要當成 `&str` 用，前面加 `&` 就好。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：「毛球貓」有多長？

印出 `"毛球貓"` 的 `len()` 和 `chars().count()`，解釋為什麼不一樣。

參考解答的輸出：

```text
len()           = 9
chars().count() = 3
位元組：[e6, af, 9b, e7, 90, 83, e8, b2, 93]
毛 佔 3 個位元組
球 佔 3 個位元組
貓 佔 3 個位元組
"Mochi"：len() = 5，chars().count() = 5
```

### 題 2：自己實作 `valid_day`

自己實作 `valid_day`，用 `"2026-12-04"`、`"2026/12/04"`、`"26-12-04"` 測試。

提示：`day.as_bytes()` 把字串當成一排位元組；用 `for i in 0..10` 一格一格檢查。第 4、7 格（從 0 數起）要是 `b'-'`，其他格要 `is_ascii_digit()`。

參考解答的輸出：

```text
2026-12-04 → true（Yarncat 寫法：true）
2026/12/04 → false（Yarncat 寫法：false）
  26-12-04 → false（Yarncat 寫法：false）
全形數字 → false
```

### 題 3（挑戰）：清理電腦名稱

寫 `fn clean_name(s: &str) -> String`，去掉控制字元、最多保留 40 個字（字，不是位元組），再去掉頭尾空白。寫完對照 `link.rs` 第 592 行檢查你的答案。

提示：`for c in s.chars()` 一個字一個字處理；`c.is_control()` 判斷控制字元；用 `String::new()` 開一個空字串，`push(c)` 一個字一個字加進去。

參考解答的輸出（最後一行很長，這裡省略中間）：

```text
"A\u{7}B" → "AB"（2 個字）
"  小明的電腦  " → "小明的電腦"（5 個字）
"\t阿傑\n" → "阿傑"（2 個字）
"喵喵喵……（50 個喵）" → "喵喵喵……（40 個喵）"（40 個字）
```

想一想：為什麼函式最後要寫 `out.trim().to_string()`，不能直接回傳 `out.trim()`？

## 小結

- `String` 是擁有、可修改的文字；`&str` 是借來的一段文字。只要讀的函式，參數寫 `&str`。
- 字串是 UTF-8：`len()` 是位元組數，字數用 `chars().count()`；不能用 `s[0]` 取字。
- slice `&x[a..b]` 借用一段連續資料，字串、陣列、`Vec` 都能切；字串要切在字的邊界上。

## 延伸閱讀

- 《Rust 程式設計語言》[4.3 切片型別](https://rust-lang.tw/book-tw/ch04-03-slices.html)、[8.2 透過字串儲存 UTF-8 編碼的文字](https://rust-lang.tw/book-tw/ch08-02-strings.html)
- [標準函式庫文件：`str` 的所有方法](https://doc.rust-lang.org/std/primitive.str.html)
