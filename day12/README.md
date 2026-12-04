# Day 12｜match 與模式

[← Day 11](../day11/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 13 →](../day13/README.md)

> 第二週：用型別說話　·　預計 1 小時

## 今天的目標

- 用 `match` 處理每一種可能，並理解「窮舉」為什麼是保護。
- 會用模式拆開 tuple、struct、enum，並使用守衛 `if`、綁定 `@`。
- 用 `if let` 處理只關心的一種情況，用 `let ... else` 讓主線程式不縮排。

## 生活小故事：郵局的分信機

小明到郵局寄一箱貓砂給在台中的阿傑，順便參觀了分信區。一台長長的機器把信件分進一格一格的箱子：台北一格、台中一格、高雄一格，最後還有一格寫著「其他地區」。

站長說，這台機器在設計時有一條規定：每封信都一定要被分到某一格，絕對不能掉在地上。新增一個城市時，工程師必須同時加一格；要是忘了，機器根本不准開機。

分信的規則也不只看郵遞區號。掛號信如果超過兩公斤，就算寄到台北，也要先分到「大型掛號」那格；同一封信符合好幾條規則時，排在前面的規則優先。有些格子還會順手做記錄：「把信放進這格，同時記下它的追蹤號碼」。

小明注意到，窗口的郵務員只在乎一種信：寫著「招領」的那種，其他信看都不看，直接放回輸送帶。

最後，站長帶他走到員工出入口：「進來的人一定要有識別證。沒有的話，警衛在門口就請你回去，不會讓你一路走到裡面才被攔下來。」

| 故事裡 | Rust 裡 |
| --- | --- |
| 每封信一定分到某一格 | `match` 必須窮舉所有情況 |
| 「其他地區」那格 | `_`：其他所有情況 |
| 忘了加格子，機器不准開機 | 漏了變體就編譯失敗（E0004） |
| 超過兩公斤的掛號信另外處理 | 守衛：`模式 if 條件 =>` |
| 排在前面的規則優先 | `match` 由上往下比對，第一個符合的生效 |
| 放進格子，同時記下追蹤號碼 | `名字 @ 模式`：比對的同時把值綁到名字上 |
| 只在乎招領信的郵務員 | `if let`：只處理一種情況 |
| 沒有識別證，在門口就請回 | `let ... else`：拿不到值就提早離開 |

## 原理

### 1. `match`：每種情況都要有一格

```rust
let n = 7;
let kind = match n {
    0 => "零",
    1..=9 => "個位數",     // 範圍模式
    10 | 20 | 30 => "整十", // | 是「或」
    _ => "其他",           // _ 接住剩下的全部
};
```

- 每一格寫成 `模式 => 表達式`，格子之間用逗號隔開。
- 由上往下比對，**第一個符合的格子生效**，後面的不看。
- 必須涵蓋所有可能的值，否則編譯失敗。數字有無限多種，所以通常需要 `_`；enum 的變體是有限的，可以一個一個列完。
- `match` 是表達式，每一格的值型別要一樣。

窮舉聽起來囉唆，但它是很強的保護：哪天你在 enum 加了一個新變體，所有沒處理它的 `match` 都會編譯失敗，編譯器會一個一個指給你看，不會有地方被漏掉。

### 2. 用模式拆開資料

```rust
let point = (3, -2);
match point {
    (0, 0) => println!("原點"),
    (x, 0) => println!("在 x 軸上，x = {x}"),
    (_, y) if y < 0 => println!("在下半部，y = {y}"),
    (x, y) => println!("({x}, {y})"),
}

enum Mood { Sleep, Play(Toy), Eat { food: String, grams: u32 } }
match m {
    Mood::Sleep => ...,
    Mood::Play(Toy::Yarn) => ...,          // 巢狀：玩的正好是毛線球
    Mood::Play(toy) => ...,                // 其他玩具，綁到 toy
    Mood::Eat { food, grams } => ...,      // 拆出欄位
}
```

- 模式可以是字面值、範圍、變數名稱（接住任何值）、`_`（接住但不要）。
- 可以拆開 tuple、struct、enum，也可以一層包一層。
- `..` 表示「剩下的不看」：`Mood::Eat { .. }`、`(first, ..)`。

### 3. 守衛：模式加上條件

```rust
match bytes {
    0 => "空檔",
    b if b < 1024 * 1024 => "小於 1 MB",
    _ => "比較大",
}
```

`b if 條件`：模式符合「而且」條件成立，這一格才算數。守衛可以寫任何 `bool` 表達式，處理範圍模式寫不出來的規則。

### 4. `@`：比對的同時綁定

```rust
match age {
    n @ 0..=1 => println!("{n} 歲，還是小貓"),
    n => println!("{n} 歲"),
}
```

`名字 @ 模式`：先檢查值符不符合 `@` 右邊的模式，符合的話，把整個值綁到左邊的名字上。

### 5. `if let`：只關心一種情況

```rust
let grams: Option<u32> = Some(80);
if let Some(g) = grams {
    println!("吃了 {g} 克");
} else {
    println!("還沒吃");
}
```

`if let 模式 = 值` 等於「只有一格（加上 `else`）的 `match`」。只在乎一種情況時，比 `match` 簡潔。也有 `while let`：模式符合就一直跑。

### 6. `let ... else`：拿不到就提早離開

```rust
fn first_word(s: &str) -> &str {
    let Some(w) = s.split_whitespace().next() else {
        return "";               // 拿不到：一定要離開（return、break、continue 或 panic）
    };
    w                            // 拿到了：w 直接留在外面繼續用
}
```

這是今天最實用的寫法。`if let` 拿到的值只能在大括號**裡面**用，條件一多，程式就一層一層往右縮。`let ... else` 反過來：拿不到就在 `else` 裡離開，拿到的值留在**外面**，主線程式一路往下寫，不用縮排。`else` 區塊一定要「離開」，不能正常往下走。

### 7. `matches!`：只想要 true／false

```rust
let is_toy = matches!(m, Mood::Play(_));
```

## 對照 Yarncat

`read_dlc_file`（`main.rs` 第 172–180 行）用守衛把讀 DLC 檔的結果分成四格：

```rust
let code = match std::fs::metadata(path) {
    Ok(m) if !m.is_file() => Err("不是檔案".to_string()),
    Ok(m) if m.len() > DLC_MAX_BYTES => Err("檔案太大".to_string()),
    Ok(_) => std::fs::read_to_string(path).map_err(...),
    Err(e) => Err(e.to_string()),
};
```

`metadata` 回傳 `Result`（第 15 天），`Ok(m)` 有三格，順序很重要：先擋「不是檔案」、再擋「太大」，都通過的才落到 `Ok(_)` 去讀檔。如果把 `Ok(_)` 放到最前面，後面兩格永遠輪不到。

`let ... else` 在 Yarncat 裡到處都是：

```rust
let Some(dir) = picture_dir(&app) else {        // list_pictures，第 80 行
    return Vec::new();                          // 沒有圖片資料夾：直接回傳空清單
};

let Ok(Some(want)) = strip_rect(win) else {     // Placer::check，第 254 行
    return;                                     // 算不出位置：這次先不檢查
};
```

第二個例子的模式是兩層的：`strip_rect` 回傳 `Result<Option<Rect>>`，`Ok(Some(want))` 一次檢查「沒出錯」而且「有值」，兩個條件都成立才拿到 `want`。

`link.rs` 第 516 行用 `if let` 加上 `@`：

```rust
if let Ok(msg @ Value::Object(_)) = serde_json::from_str::<Value>(&line) {
```

從網路收到的一行文字，解析成 JSON 之後，**只接受 JSON 物件**（`{...}`），陣列、數字、字串都不要；符合的話，把整個物件綁到 `msg` 上交給主程式。一行同時完成「解析成功」「型別正確」「取出值」三件事。

## 常見錯誤

### 漏掉一種情況

```text
error[E0004]: non-exhaustive patterns: `&Mood::Eat { .. }` not covered
  --> src/main.rs:20:11
   |
20 |     match m {
   |           ^ pattern `&Mood::Eat { .. }` not covered
   |
note: `Mood` defined here
  --> src/main.rs:13:6
   |
13 | enum Mood {
   |      ^^^^
...
16 |     Eat { food: String, grams: u32 },
   |     --- not covered
```

編譯器會指出漏掉的是哪一種，以及它定義在哪裡。

### `let ... else` 的 `else` 沒有離開

```text
error[E0308]: `else` clause of `let...else` does not diverge
 --> src/main.rs:2:52
  |
2 |       let Some(w) = s.split_whitespace().next() else {
  |  ____________________________________________________^
3 | |         println!("空字串");
4 | |     };
  | |_____^ expected `!`, found `()`
  |
  = help: try adding a diverging expression, such as `return` or `panic!(..)`
```

`else` 裡面只印東西、沒有離開，後面的程式就拿不到 `w`。補上 `return`、`continue`、`break` 或 `panic!`。

### 警告：永遠輪不到的格子

```text
warning: unreachable pattern
 --> src/main.rs:4:9
  |
3 |         _ => "其他",
  |         - matches any value
4 |         0 => "空檔",
  |         ^ no value can reach this
```

`_` 放在前面，會把所有值都接走。這個警告幾乎都代表順序寫錯了。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：每種心情一個表情

為昨天的 `Mood` 寫 `fn emoji(m: &Mood) -> &'static str`，故意漏掉一個變體看錯誤。

參考解答的輸出（參考解答多寫了一個用守衛拆資料的 `say`）：

```text
😴 呼……呼……
🧶 追著 Wand 跑遍全螢幕
🧶 毛線球滾來滾去
🍗 雞肉罐頭吃了 80 克
🍗 鮪魚罐頭吃了 120 克，吃太多了
Laser
```

### 題 2：用守衛替檔案大小分類

寫 `fn size_label(bytes: u64) -> &'static str`，用守衛分出「空檔」「小於 1 MB」「小於 20 MB」「太大」。

提示：1 MB = `1024 * 1024` 位元組；小的範圍放前面。

參考解答的輸出：

```text
        0 位元組 → 空檔
      512 位元組 → 小於 1 MB
  1048576 位元組 → 小於 20 MB
  5242880 位元組 → 小於 20 MB
 20971520 位元組 → 太大
 26214400 位元組 → 太大
```

### 題 3（挑戰）：把三層 `if let` 改寫成 `let ... else`

練習檔裡的 `parse_pair_nested` 把命令列參數 `"pets=3"` 拆成 `("pets", 3)`，用了三層 `if let`。請寫一個做一樣事情的 `parse_pair`，改用 `let ... else`，再比較兩者的可讀性。（第 29 天的專題會用到這個函式。）

參考解答的輸出：

```text
          pets=3 → Some(("pets", 3))
toy_laser_sec=40 → Some(("toy_laser_sec", 40))
            pets → None
        pets=abc → None
              =3 → None
          Pets=3 → None
```

## 小結

- `match` 由上往下比對，必須窮舉；加了新變體，編譯器會找出所有沒處理的地方。
- 模式能拆開 tuple、struct、enum，搭配守衛 `if`、綁定 `@`、略過 `_` 和 `..`。
- 只關心一種情況用 `if let`；「拿不到就離開」用 `let ... else`，主線程式不必一路縮排。

## 延伸閱讀

- 《Rust 程式設計語言》[6.2 match 控制流建構子](https://rust-lang.tw/book-tw/ch06-02-match.html)、[6.3 透過 if let 簡化控制流](https://rust-lang.tw/book-tw/ch06-03-if-let.html)、[18.3 模式語法](https://rust-lang.tw/book-tw/ch18-03-pattern-syntax.html)
- [Rust by Example：match](https://doc.rust-lang.org/rust-by-example/flow_control/match.html)
