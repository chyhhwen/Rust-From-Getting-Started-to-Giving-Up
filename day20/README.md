# Day 20｜閉包

[← Day 19](../day19/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 21 →](../day21/README.md)

> 第三週：寫出可靠又好讀的程式　·　預計 1 小時

## 今天的目標

- 會寫閉包 `|x| x + 1`，知道它怎麼「捕捉」周圍的變數。
- 分清楚 `Fn`、`FnMut`、`FnOnce` 三種閉包，以及 `move` 的作用。
- 把閉包當參數傳進函式，像 Yarncat 的 `update_settings` 一樣，把「固定流程」和「要改什麼」分開。

## 生活小故事：請阿傑代購的便條

週末阿傑要去逛寵物用品展，小明拜託他幫忙帶東西。小明寫了一張便條：「看到藍色的貓抓板就買，不超過 500 元。」這張便條很特別：它記得小明的要求（藍色、500 元），但真正「執行」是在阿傑逛展場的時候，看到東西才拿出來對照。

小明寫了好幾種便條。第一種是「幫我看看有沒有新款逗貓棒」，阿傑可以拿出來看很多次，便條本身不會變。第二種是「每看到一個貓砂盆就在便條上劃一筆，回來告訴我有幾個」，阿傑每用一次，便條上的記號就多一筆。第三種是一張禮券：「拿這張券去換一包零食」，用過一次就被店家收走，不能再用第二次。

有些便條小明夾了錢，交給阿傑之後錢就是阿傑的了；有些便條只寫「去看一下我放在你車上的購物袋」，袋子還是小明的，只是借阿傑看。

小明後來把常用的便條收在一個資料夾裡。每張便條的內容都不一樣，但用法都一樣：抽一張出來交給別人，「拿去照著做」。

| 故事裡 | Rust 裡 |
| --- | --- |
| 記得要求、之後才執行的便條 | 閉包：會捕捉周圍變數的匿名函式 |
| 可以看很多次、不會變的便條 | `Fn`：只讀取捕捉的變數 |
| 每用一次就劃一筆的便條 | `FnMut`：會修改捕捉的變數 |
| 用一次就被收走的禮券 | `FnOnce`：會拿走捕捉的變數，只能呼叫一次 |
| 夾了錢交給對方 | `move`：把變數搬進閉包 |
| 只是叫他看一下購物袋 | 借用捕捉（預設） |
| 收在資料夾、用法都一樣的便條 | `Box<dyn Fn(...)>`：把不同的閉包放在一起 |

## 原理

### 1. 閉包的寫法

```rust
let add_one = |x| x + 1;                 // 最短的寫法
let add_one = |x: i32| -> i32 { x + 1 }; // 把型別寫完整
let hello = || println!("喵");            // 沒有參數

println!("{}", add_one(41));             // 42
hello();
```

- 參數寫在兩條直線 `| |` 中間，後面接內容。
- 型別通常可以省略，編譯器會從用法推斷。
- 內容只有一個表達式時可以不寫大括號。

你其實已經用過很多次了：`chars().all(|c| c.is_ascii_lowercase())`、`map_err(|e| e.to_string())`。

### 2. 閉包會捕捉周圍的變數

```rust
let offset = 5;
let add = |x| x + offset;   // 用到了外面的 offset
println!("{}", add(10));    // 15
```

一般的 `fn` 只能用自己的參數，閉包則可以直接用定義它時周圍的變數。這是閉包和函式最大的不同：**它記得它出生時的環境**。

### 3. 三種閉包：`Fn`、`FnMut`、`FnOnce`

編譯器會依照閉包**怎麼使用**捕捉到的變數，自動決定它是哪一種：

```rust
let name = String::from("毛球");

let greet = || println!("{name}");        // 只讀：Fn，可以呼叫很多次

let mut count = 0;
let mut inc = || count += 1;              // 會修改：FnMut，可以呼叫很多次，但要 mut

let take = || drop(name);                 // 會拿走 name：FnOnce，只能呼叫一次
```

| 種類 | 對捕捉的變數做什麼 | 可以呼叫幾次 |
| --- | --- | --- |
| `Fn` | 只讀 | 很多次，可以同時被好幾個地方用 |
| `FnMut` | 修改 | 很多次，但一次只能一個地方用（閉包本身要 `mut`） |
| `FnOnce` | 拿走（移動） | 一次 |

它們是包含關係：`Fn` 也算 `FnMut`，`FnMut` 也算 `FnOnce`。所以函式的參數要求 `FnOnce` 時，三種都能傳；要求 `Fn` 時，只有 `Fn` 能傳。**寫函式時，選最寬鬆、夠用的那一種**：只呼叫一次就要 `FnOnce`，要呼叫很多次才要求 `FnMut` 或 `Fn`。

### 4. `move`：把變數搬進閉包

```rust
let name = String::from("毛球");
let greet = move || println!("{name}");   // name 被搬進閉包，外面不能再用 name
```

預設情況下，閉包「借用」捕捉的變數。加上 `move` 就是「拿走」：閉包擁有這些變數，可以比原本的作用域活得更久。開執行緒（第 7、24 天）、把閉包存起來（第 19 天）都需要它。

注意：`move` 決定的是**怎麼捕捉**，`Fn`／`FnMut`／`FnOnce` 決定的是**怎麼使用**。`move` 的閉包如果只讀它擁有的資料，仍然是 `Fn`。

### 5. 閉包當參數

```rust
fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

apply_twice(|x| x + 1, 10);   // 12
apply_twice(double, 10);      // 一般函式也可以傳，因為函式也實作了 Fn
```

`impl Fn(i32) -> i32` 的意思是「任何收一個 `i32`、回傳 `i32`、可以重複呼叫的東西」。

### 6. 把不同的閉包存在一起

每個閉包的型別都是獨一無二的（即使內容長得一樣），所以不能直接放進同一個 `Vec`。要存起來，就裝進 `Box<dyn Fn(...)>`：

```rust
let steps: Vec<Box<dyn Fn(i32) -> i32>> = vec![
    Box::new(|x| x + 1),
    Box::new(|x| x * 2),
];
```

`dyn Fn` 的意思是「某個實作了 `Fn` 的東西，具體是哪個執行時才知道」，`Box` 把它放到堆積上。第 22 天會詳細講。

## 對照 Yarncat

`update_settings`（`main.rs` 第 491–502 行）是今天的主角：

```rust
fn update_settings(app: &AppHandle, change: impl FnOnce(&mut Settings)) {
    let state = app.state::<Mutex<Settings>>();
    let snapshot = {
        let Ok(mut s) = state.lock() else {
            return;
        };
        change(&mut s);
        s.clone()
    };
    save_settings(app, &snapshot);
    let _ = app.emit("settings", &snapshot);
}
```

每次改設定都要做一樣的事：上鎖、修改、複製一份快照、放鎖、存檔、通知所有視窗。這段固定流程寫在 `update_settings` 裡，只有「改什麼」交給呼叫的人用閉包決定。所以每個 `set_xxx` 指令都只剩一兩行：

```rust
update_settings(&app, |s| s.coat = Some(coat));        // set_coat，第 522 行
update_settings(&app, |s| s.screen = Some(key));       // set_screen，第 605 行
update_settings(&app, |s| {                             // set_furniture，第 542–544 行
    s.furniture.insert(name, on);
});
```

為什麼參數是 `FnOnce`？`set_coat` 的閉包把 `coat` 搬進設定（`Some(coat)` 拿走了 `coat`），搬了就沒了，只能呼叫一次。`update_settings` 也只需要呼叫它一次，所以要求最寬鬆的 `FnOnce`，三種閉包都能傳進來。

`link.rs` 測試裡的 `wait`（第 721–727 行）則用了 `FnMut`：

```rust
fn wait(what: &str, mut ok: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < Duration::from_secs(20), "等太久：{what}");
        thread::sleep(Duration::from_millis(50));
    }
}
```

它要一直呼叫 `ok()`，直到條件成立，所以不能是 `FnOnce`；檢查條件時，閉包可能要改自己捕捉的狀態（例如記住收到的事件），所以要求 `FnMut` 而不是 `Fn`。

另外，`parse_beacon` 的 `.map(clean_name)`（第 603 行）直接把函式名稱傳給 `map`：函式也實作了 `Fn`，不必寫成 `.map(|s| clean_name(s))`。

## 常見錯誤

### `FnMut` 的閉包沒有 `mut`

```text
error[E0596]: cannot borrow `inc` as mutable, as it is not declared as mutable
 --> src/main.rs:4:5
  |
3 |     let inc = || count += 1;
  |                  ----- calling `inc` requires mutable binding due to mutable borrow of `count`
4 |     inc();
  |     ^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
3 |     let mut inc = || count += 1;
  |         +++
```

### 把 `FnOnce` 的閉包呼叫兩次

```text
error[E0382]: use of moved value: `set`
 --> src/main.rs:8:5
  |
7 |     set();
  |     ----- `set` moved due to this call
8 |     set();
  |     ^^^ value used here after move
  |
note: closure cannot be invoked more than once because it moves the variable `coat` out of its environment
 --> src/main.rs:4:29
  |
4 |         let owned: String = coat;
  |                             ^^^^
```

`note:` 指出原因：閉包把 `coat` 搬走了，第二次呼叫時已經沒有 `coat` 可以搬。

### 要求 `Fn` 卻傳了會修改東西的閉包

```text
error[E0594]: cannot assign to `calls`, as it is a captured variable in a `Fn` closure
 --> src/main.rs:7:31
  |
1 | fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
  |                   ------------------- change this to accept `FnMut` instead of `Fn`
...
7 |     let r = apply_twice(|x| { calls += 1; x + 1 }, 10);
  |             ----------- ---   ^^^^^^^^^^ cannot assign
  |             |           |
  |             |           in this closure
  |             expects `Fn` instead of `FnMut`
```

兩種修法：讓閉包不要修改東西，或照編譯器建議把參數改成 `FnMut`（呼叫時 `f` 也要宣告成 `mut f`）。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：計數器閉包

寫一個計數器閉包 `let mut count = 0; let mut inc = || count += 1;`，呼叫三次後印出 `count`。它是哪一種 trait？

參考解答的輸出：

```text
count = 3
哈囉，毛球
哈囉，毛球
```

### 題 2：`apply_twice`

寫 `fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32`，用不同閉包測試。

參考解答的輸出：

```text
加一兩次：12
乘三兩次：90
加 offset 兩次：20
一般函式也可以傳：40
```

### 題 3（挑戰）：自己的 `update_settings`

仿照 `update_settings`，寫 `fn update<T: Clone>(state: &mut T, change: impl FnOnce(&mut T)) -> T`，回傳修改後的快照，並用它實作 `set_coat` 和 `set_furniture`。

參考解答的輸出：

```text
一開始：Settings { coat: None, furniture: {} }
換毛色：Settings { coat: Some("orange"), furniture: {} }
收起貓跳台：Settings { coat: Some("orange"), furniture: {"tree": false} }
擺出紙箱：Settings { coat: Some("orange"), furniture: {"box": true, "tree": false} }
```

## 小結

- 閉包 `|參數| 內容` 是會捕捉周圍變數的匿名函式。
- 依照怎麼使用捕捉的變數，分成 `Fn`（讀）、`FnMut`（改）、`FnOnce`（拿走）；參數選最寬鬆、夠用的那一種。
- `move` 讓閉包擁有捕捉的變數，交給執行緒或存起來時需要它。
- 「固定流程寫在函式裡，可變的部分用閉包傳進來」是 Yarncat `update_settings` 讓每個指令只剩一兩行的祕訣。

## 延伸閱讀

- 《Rust 程式設計語言》[13.1 閉包：獲取其環境的匿名函式](https://rust-lang.tw/book-tw/ch13-01-closures.html)
- [Rust by Example：Closures](https://doc.rust-lang.org/rust-by-example/fn/closures.html)
