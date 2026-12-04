# Day 2｜變數、可變性與常數

[← Day 1](../day01/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 3 →](../day03/README.md)

> 第一週：打地基　·　預計 1 小時

## 今天的目標

- 用 `let` 宣告變數，知道為什麼 Rust 的變數「預設不能改」。
- 分清楚 `let mut`、遮蔽（shadowing）、`const`、`static` 四種東西。
- 看懂 Yarncat 開頭那一排常數在做什麼。

## 生活小故事：便利商店的價目表和購物籃

下班後，小明繞去巷口的便利商店幫毛球買罐頭。櫃台後面貼著一張印好的價目表：「貓罐頭 35 元」。這張表是總公司印好寄來的，店員不能拿筆偷改，要調價就得等總公司重印一張。所以小明一看就知道：這個價錢今天不會變。

手上的購物籃就不一樣了。先放三個罐頭，想到毛球最近很挑嘴又拿出一個，再順手丟進一包貓草。籃子裡的東西隨時在變，但大家也都知道：籃子本來就是拿來裝來裝去的。

出門前，小明在手機便條寫了「罐頭 3」。到了店裡他沒有回去改那則便條，而是新增一則，標題一樣叫「購物清單」，內容寫成「罐頭 5 罐，共 175 元」，舊的那則就不再看了。新便條連格式都換了：從一個數字變成一句完整的帳。

店門口還有一塊「營業中／休息中」的牌子。整家店只有這一塊，不管是櫃台店員、補貨的工讀生還是店長，看的都是同一塊，誰翻了牌子，所有人都立刻看得到。

結完帳，小明發現這家店把「哪些東西會變」交代得很清楚：價目表不會變，購物籃會變，要改就得事先講好。

| 故事裡 | Rust 裡 |
| --- | --- |
| 總公司印好的價目表 | `const`：編譯時就決定、永遠不變的常數 |
| 購物籃 | `let mut`：宣告時就說好「之後會改」的變數 |
| 沒說要改的東西，就不能改 | `let`：變數預設不可變 |
| 新增一則同名便條，舊的不再看 | 遮蔽：用 `let` 再宣告一個同名的新變數，連型別都能換 |
| 全店只有一塊的營業牌 | `static`：整支程式只有一份、住在固定位置 |

## 原理

### 1. `let`：變數預設不能改

```rust
let price = 35;
println!("罐頭 {price} 元"); // {price} 會換成變數 price 的值
// price = 40;              // ← 編譯錯誤：不能改不可變的變數
```

為什麼預設不能改？因為程式讀到後面，你最想知道的就是「這個值有沒有被動過」。預設不可變的話，只要看到沒有 `mut` 的變數，就可以放心它從頭到尾都是同一個值。

### 2. `let mut`：說好要改，才能改

```rust
let mut basket = 3; // 籃子裡 3 個罐頭
basket -= 1;        // 拿出一個
basket += 3;        // 再放三個
println!("籃子裡有 {basket} 個罐頭"); // 5
```

`mut` 是 mutable（可變的）的縮寫。如果你寫了 `mut` 卻從來沒改過，編譯器會好心提醒你拿掉（見「常見錯誤」）。

### 3. 型別：多半可以省略

```rust
let a = 5;        // 編譯器自己推斷 a 是 i32
let b: u32 = 5;   // 也可以用「: 型別」明確標出來
```

Rust 每個變數都有固定的型別，只是大多數時候編譯器猜得出來，你不必寫。第 3 天會詳細介紹各種數字型別。

### 4. 遮蔽：同一個名字，新的變數

```rust
let n = "42";              // n 是字串
let n: i32 = n.parse().unwrap(); // 新的 n 是數字，舊的 n 從此叫不到
let n = n + 1;             // 再遮蔽一次，n 是 43
```

遮蔽不是修改，而是「宣告一個同名的新變數」，所以：

- 新變數的型別可以跟舊的不一樣（`mut` 做不到這件事）。
- 新變數可以是不可變的，不用為了「整理一下資料」就把變數開成 `mut`。

常見用法是「把資料一步步整理好，但名字不變」，例如從輸入讀到字串 `port`，轉成數字後還是叫 `port`。

### 5. `const`：常數

```rust
const DAY_SECONDS: u32 = 24 * 60 * 60;
```

- 一定要標型別（`: u32`），編譯器不會幫你猜。
- 名字慣例全大寫、用底線分隔。
- 值必須在**編譯時**就算得出來，可以寫算式，編譯器會先算好。
- 可以寫在函式外面，整個檔案都能用。

### 6. `static`：整支程式只有一份

```rust
static GREETING: &str = "喵";
```

`static` 跟 `const` 很像，差別在 `static` 在記憶體裡**只有一個固定位置**，大家拿到的都是同一份；`const` 則是在每個用到的地方直接把值貼過去。

`static` 通常也是不可變的。如果需要「全程式共用、而且會變」的值（例如多個執行緒都要讀寫的開關），要搭配原子型別或 `Mutex`（第 23、24 天）。你可能會在網路上看到 `static mut`，它需要 `unsafe` 而且很容易出錯，這門課不會用它。

### 7. 命名慣例

| 種類 | 寫法 | 例子 |
| --- | --- | --- |
| 變數、函式 | 小寫加底線（snake_case） | `pet_count`、`is_picture` |
| 常數、static | 全大寫加底線 | `STRIP_HEIGHT`、`FOLLOW_EVERYWHERE` |
| 型別（struct、enum） | 每個字首大寫（CamelCase） | `Settings`、`DlcFile` |

不照慣例也能編譯，但編譯器會給警告。

## 對照 Yarncat

打開 `src-tauri/src/main.rs`，開頭就是一排常數：

```rust
const STRIP_HEIGHT: f64 = 150.0;
static FOLLOW_EVERYWHERE: AtomicBool = AtomicBool::new(false);
const PLACE_CHECK_TICKS: u32 = 60;
const PLACE_RETRIES: u8 = 3;
const PICTURE_MAX_BYTES: u64 = 20 * 1024 * 1024;
```

- `STRIP_HEIGHT`（第 31 行）是貓待的那條長條視窗的高度，150 個邏輯像素。把「150」取名字放在最上面，以後要改高度只要改一個地方，也不用猜程式裡某個 150 是什麼意思。
- `PLACE_CHECK_TICKS`、`PLACE_RETRIES`（第 44、47 行）：每 60 格檢查一次位置、最多補擺 3 次。
- `PICTURE_MAX_BYTES`（第 62 行）寫成 `20 * 1024 * 1024`，比寫 `20971520` 好懂得多：一看就知道是 20 MB。編譯器會先算好，執行時沒有任何成本。
- `FOLLOW_EVERYWHERE`（第 35 行）是 `static`，因為它是一個**會變**、而且**很多地方都要看**的開關：監看游標的執行緒要讀它，前端換玩具時要改它，所以必須是全程式唯一的一份，就像店門口唯一的那塊營業牌。它的型別 `AtomicBool` 是「可以安全地被多個執行緒同時讀寫的 bool」，第 24 天會回來看它。

你會發現 Yarncat 的常數上面都有一行 `///` 註解說明用途。好的常數名稱加上一句說明，就是最好的文件。

## 常見錯誤

### 對沒有 `mut` 的變數賦值

```text
error[E0384]: cannot assign twice to immutable variable `count`
 --> src/main.rs:3:5
  |
2 |     let count = 0;
  |         ----- first assignment to `count`
3 |     count += 1;
  |     ^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut count = 0;
  |         +++
```

讀法：`-----` 標出第一次賦值的地方，`^^^^` 標出出錯的地方，`help:` 告訴你在哪裡補上 `mut`。

### `const` 沒標型別

```text
error: missing type for `const` item
 --> src/main.rs:1:26
  |
1 | const MAX_PETS_PER_MINUTE = 60;
  |                          ^ help: provide a type for the constant: `: i32`
```

`let` 可以省略型別，`const` 不行。

### 警告：多寫了 `mut`、變數沒用到

```text
warning: variable does not need to be mutable
 --> src/main.rs:2:9
  |
2 |     let mut basket = 3;
  |         ----^^^^^^
  |         |
  |         help: remove this `mut`

warning: unused variable: `price`
 --> src/main.rs:3:9
  |
3 |     let price = 35;
  |         ^^^^^ help: if this is intentional, prefix it with an underscore: `_price`
```

警告（warning）不會讓編譯失敗，但通常代表你寫錯了什麼，例如以為改了某個變數、其實改到另一個。養成習慣把警告清乾淨。如果某個變數真的是故意不用，名字前面加 `_` 就不會被警告。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：讀懂錯誤再修好

在 `src/bin/q1.rs` 寫出 `let count = 0;` 再執行 `count += 1;`，讀懂編譯錯誤訊息，然後修好並印出 `count`。

參考解答的輸出：

```text
count = 1
罐頭一個 35 元
```

### 題 2：用遮蔽把字串變成數字

用遮蔽把字串 `"42"` 變成數字：`let n = "42"; let n: i32 = n.parse().unwrap();`，印出 `n + 1`。

- `parse()` 把文字轉成數字，要轉成哪一種數字，看左邊標的型別。
- `unwrap()` 的意思是「轉換失敗就讓程式停下來」。現在先這樣用，第 15 天會學到更好的處理方式。

參考解答的輸出：

```text
遮蔽前：n 是字串 "42"
遮蔽後：n 是數字 42，n + 1 = 43
```

想一想：如果改用 `let mut n = "42";` 再寫 `n = 42;`，為什麼不行？（提示：`mut` 只能改值，不能換型別。）

### 題 3（挑戰）：一天最多能摸幾次貓

仿照 Yarncat 定義 `const MAX_PETS_PER_MINUTE: u32 = 60;` 和 `const DAY_SECONDS: u32 = 24 * 60 * 60;`，印出一天最多能摸幾次貓。

提示：一天有 `DAY_SECONDS / 60` 分鐘。常數也可以用其他常數算出來。

參考解答的輸出：

```text
一天有 86400 秒，也就是 1440 分鐘
一分鐘最多摸 60 次
一天最多能摸 86400 次貓
```

## 小結

- `let` 預設不可變，要改就寫 `let mut`；「看到沒有 `mut` 就放心」是 Rust 程式好讀的原因之一。
- 遮蔽是「宣告同名的新變數」，可以換型別；`mut` 是「改同一個變數的值」，不能換型別。
- `const` 一定要標型別、編譯時算好；`static` 是全程式唯一的一份，要可變得搭配原子型別或 `Mutex`。

## 延伸閱讀

- 《Rust 程式設計語言》[3.1 變數與可變性](https://rust-lang.tw/book-tw/ch03-01-variables-and-mutability.html)
- [Rust by Example：變數綁定](https://doc.rust-lang.org/rust-by-example/variable_bindings.html)
