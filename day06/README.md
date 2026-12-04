# Day 6｜流程控制

[← Day 5](../day05/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 7 →](../day07/README.md)

> 第一週：打地基　·　預計 1 小時

## 今天的目標

- 用 `if`／`else` 做判斷，並把 `if` 當成表達式拿來給值。
- 會用 `loop`、`while`、`for` 三種迴圈，知道各自適合什麼情況。
- 用 `break`、`continue` 和迴圈標籤控制迴圈怎麼結束。

## 生活小故事：毛球的一天

小明上班前裝了一台寵物攝影機，想看看毛球白天都在做什麼。下班後他快轉一整天的錄影，發現毛球的行程規律得驚人。

只要醒著，毛球就在家裡繞圈巡邏：沙發、窗台、廚房、門口，走完一圈再一圈，沒有終點。唯一能讓巡邏結束的，是門口傳來的鑰匙聲：牠會立刻停下來，叼著今天最滿意的「戰利品」，一隻玩具老鼠，衝到門口交給小明。

巡邏途中，牠每經過飯碗就判斷一次：肚子餓就過去吃，不餓就繼續走。吃的時候，牠對碗裡的飼料一顆一顆處理，每一顆都先聞一下，遇到不喜歡的魚口味就跳過，直接換下一顆。

喝水也有規矩：只要水盆裡還有水，牠就一口接一口地喝，喝到見底才停。

最有趣的是下午五點那段。毛球正蹲在碗邊一顆一顆吃飼料，門口突然傳來鑰匙聲。牠沒有先把這碗吃完，也沒有再巡一圈，而是直接從「吃飯」連同「巡邏」一起跳出來，衝向門口。

小明看完錄影笑了出來：自己的貓，好像比自己更懂流程控制。

| 故事裡 | Rust 裡 |
| --- | --- |
| 醒著就一直巡邏，沒有終點 | `loop`：無限迴圈 |
| 鑰匙聲響，帶著戰利品停下來 | `break 值`：離開 `loop`，並把值帶出來 |
| 肚子餓才去吃 | `if 條件 { ... } else { ... }` |
| 碗裡的飼料一顆一顆吃 | `for 顆 in 碗 { ... }` |
| 不喜歡的口味就跳過 | `continue`：這一輪剩下的不做，直接下一輪 |
| 水盆還有水就繼續喝 | `while 條件 { ... }` |
| 從吃飯連同巡邏一起跳出 | 迴圈標籤：`'outer: loop` 加上 `break 'outer` |

## 原理

### 1. `if`：條件一定要是 `bool`

```rust
let food = 3;
if food == 0 {
    println!("碗空了");
} else if food < 5 {
    println!("快吃完了");
} else {
    println!("還很多");
}
```

條件不用加小括號，但**一定要是 `bool`**。有些語言允許 `if 3 { ... }`（把非 0 當成真），Rust 不行，你得明確寫出 `food != 0`。

### 2. `if` 是表達式

```rust
let hungry = true;
let plan = if hungry { "吃飯" } else { "巡邏" };
println!("{plan}");
```

昨天學過「區塊最後一個表達式就是它的值」，`if` 也一樣：哪個分支被執行，那個分支的值就是整個 `if` 的值。所以**兩個分支的型別必須一樣**，不然 `plan` 不知道該是什麼型別。這取代了其他語言的 `條件 ? a : b`。

### 3. `loop`：一直跑，直到 `break`

```rust
let mut tick = 0;
let result = loop {
    tick += 1;
    if tick == 300 {
        break tick * 2;   // 離開 loop，整個 loop 的值是 600
    }
};
```

- `loop` 會無限重複，靠 `break` 離開。
- `break` 後面可以帶一個值，它就是整個 `loop` 表達式的值。
- 不小心寫出停不下來的迴圈時，在終端機按 `Ctrl+C` 強制結束程式。

### 4. `while`：條件成立就繼續

```rust
let mut water = 3;
while water > 0 {
    println!("喝一口，還剩 {water}");
    water -= 1;
}
```

每一圈開始前檢查條件，不成立就結束。

### 5. `for`：一個一個走過

```rust
for i in 1..5 { print!("{i} "); }        // 1 2 3 4（不含 5）
for i in 1..=5 { print!("{i} "); }       // 1 2 3 4 5（含 5）
for i in (1..=3).rev() { print!("{i} "); } // 3 2 1（反過來）

let bowl = ["雞肉", "魚", "雞肉"];
for kibble in bowl {
    if kibble == "魚" {
        continue;        // 跳過這一顆，直接下一顆
    }
    println!("吃掉一顆{kibble}");
}
```

- `a..b` 是範圍，不含 `b`；`a..=b` 含 `b`。
- `for` 可以走過範圍、陣列，以及之後會學到的 `Vec`、`HashMap` 等等。
- 需要「走過一組東西」時，優先用 `for`：不用自己管索引，也就不會超出範圍。

### 6. 迴圈標籤：指定要跳出哪一層

```rust
'patrol: loop {
    for kibble in ["雞肉", "雞肉", "雞肉"] {
        let key_sound = true;
        if key_sound {
            break 'patrol;   // 直接跳出外層的 'patrol 迴圈
        }
        println!("吃掉一顆{kibble}");
    }
}
```

巢狀迴圈裡，`break` 預設只跳出最內層。在外層迴圈前面加上 `'名字:` 標籤，就可以 `break '名字` 或 `continue '名字` 指定要操作哪一層。

### 7. 怎麼選迴圈？

| 情況 | 用 |
| --- | --- |
| 走過一組東西、一個範圍 | `for` |
| 條件成立就繼續 | `while` |
| 一直跑，由裡面決定何時停，或需要帶值出來 | `loop` |

## 對照 Yarncat

`watch_cursor`（第 287–324 行）在獨立的執行緒裡跑一個永遠不會結束的 `loop`，每 16 毫秒看一次游標在哪裡。節錄重點：

```rust
loop {
    thread::sleep(Duration::from_millis(16));
    tick = tick.wrapping_add(1);
    let now = PLACE_NOW.swap(false, Ordering::Relaxed);
    if now || tick % PLACE_CHECK_TICKS == 0 {
        placer.check(&win);          // 每 60 格（約 1 秒）檢查一次長條位置
        strip = actual_rect(&win);
    }
    let Some((left, top, w, h)) = strip else {
        continue;                    // 還不知道長條在哪：這一輪先跳過
    };
    // ……算出游標座標 (x, y)……
    if (x, y) == last {
        continue;                    // 游標沒動：不用通知前端
    }
    last = (x, y);
    let _ = win.emit("cursor", Cursor { x, y });
}
```

- 用 `loop` 是因為桌寵開著的時候，這個監看工作永遠不該停。
- `tick % PLACE_CHECK_TICKS == 0` 讓「檢查位置」每 60 圈才做一次，不必每 16 毫秒都問作業系統。
- 好幾個 `continue` 負責「這一輪沒事就提早結束」：還不知道長條位置、游標在長條外、游標沒動，都直接進入下一輪。這比把主要的程式碼包在好幾層 `if` 裡面好讀得多。

`place_status_window` 第 1011 行是 `if` 表達式的好例子：

```rust
let y = if cy > screen_mid { bottom - h - margin } else { top + margin };
```

系統匣圖示在螢幕下半部（Windows 工作列通常在下面），狀態視窗就往上長；在上半部（macOS 選單列在上面），就往下長。一行就決定了 `y`，而且 `y` 不需要是 `mut`。

## 常見錯誤

### `if` 的條件不是 `bool`

```text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if kibble {
  |        ^^^^^^ expected `bool`, found integer
```

改成明確的比較，例如 `if kibble > 0`。

### `if` 和 `else` 的型別不同

```text
error[E0308]: `if` and `else` have incompatible types
 --> src/main.rs:3:42
  |
3 |     let plan = if hungry { "吃飯" } else { 0 };
  |                            ------          ^ expected `&str`, found integer
  |                            |
  |                            expected because of this
```

`if` 拿來給值時，每個分支都要算出同一種型別。

### 在 `for` 裡 `break` 帶值

```text
error[E0571]: `break` with value from a `for` loop
 --> src/main.rs:4:13
  |
2 |     let gift = for i in 0..10 {
  |                -------------- you can't `break` with a value in a `for` loop
3 |         if i == 5 {
4 |             break i;
  |             ^^^^^^^ can only break with a value inside `loop` or breakable block
```

只有 `loop` 可以 `break 值`。`for` 和 `while` 可能一圈都沒跑就結束，那時就沒有值可以給，所以不允許。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：貓版 FizzBuzz

用 `for i in 1..=100` 做 FizzBuzz：3 的倍數印「喵」、5 的倍數印「呼嚕」、15 的倍數印「喵呼嚕」，其他印數字本身。

提示：`i % 3 == 0` 表示 `i` 是 3 的倍數。想一想 15 的倍數要放在第幾個判斷。

參考解答的輸出（共 100 行，這裡只列前 16 行）：

```text
1
2
喵
4
呼嚕
喵
7
8
喵
呼嚕
11
喵
13
14
喵呼嚕
16
```

### 題 2：節拍器

用 `loop` 模擬 Yarncat 的節拍器：每圈 `tick += 1`，每 60 圈印一次「檢查位置」，跑到 300 圈用 `break tick` 把值帶出來印出。

參考解答的輸出：

```text
第 60 格：檢查位置
第 120 格：檢查位置
第 180 格：檢查位置
第 240 格：檢查位置
第 300 格：檢查位置
迴圈結束，帶出來的值：300
```

### 題 3（挑戰）：游標沒動就不通知

給一個游標座標的清單，跟 Yarncat 一樣「跟上一筆一樣就跳過」，印出真正需要通知前端的座標。

提示：`let mut last = (f64::NAN, f64::NAN);` 當作「還沒有上一筆」。`NaN`（Not a Number）跟任何數字比較都不相等，連跟自己比都不相等，所以第一筆一定會通過。tuple 可以直接用 `==` 比較。

參考解答的輸出：

```text
通知前端：(10.0, 20.0)
通知前端：(11.0, 20.0)
通知前端：(15.5, 22.0)
通知前端：(10.0, 20.0)
跳過了 3 筆重複的座標
```

想一想：最後一筆 `(10.0, 20.0)` 前面出現過，為什麼還是要通知？

## 小結

- `if` 的條件一定要是 `bool`；`if` 是表達式，可以直接拿來給值，分支型別要一致。
- `for` 走過一組東西、`while` 看條件、`loop` 一直跑直到 `break`，只有 `loop` 能 `break 值`。
- `continue` 跳到下一輪，讓「這一輪沒事」的情況提早結束；巢狀迴圈用標籤指定要跳出哪一層。

## 延伸閱讀

- 《Rust 程式設計語言》[3.5 控制流程](https://rust-lang.tw/book-tw/ch03-05-control-flow.html)
- [Rust by Example：Flow of Control](https://doc.rust-lang.org/rust-by-example/flow_control.html)
