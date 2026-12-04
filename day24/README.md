# Day 24｜執行緒與原子型別

[← Day 23](../day23/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 25 →](../day25/README.md)

> 第四週：並行、測試與真實世界　·　預計 1 小時

## 今天的目標

- 用 `thread::spawn` 開執行緒、用 `join` 等它結束。
- 知道 `Send`、`Sync` 在說什麼，以及編譯器怎麼用它們擋下危險的程式。
- 用 `AtomicBool`、`AtomicU64` 這類原子型別，做「不用上鎖的開關和計數器」。

## 生活小故事：餐廳廚房的出餐燈

週末小明去朋友開的小餐館幫忙。廚房裡，主廚在爐子前炒菜，助手在水槽邊洗菜、切菜，兩個人各做各的，同時進行，不必等對方做完才開始。打烊時，老闆會等所有人把手上的工作做完，才關燈鎖門。

廚房牆上有一顆「出餐燈」。外場服務生按一下，燈就亮，代表「有新單，快看」；主廚每隔一陣子瞄一眼，看到燈亮就把它按熄，順手去拿單子。這顆燈誰都能看、誰都能按，不需要排隊，也不用像廁所一樣上鎖：它只有亮和不亮兩種狀態，按下去的瞬間就完成，不會有「按到一半」這種事。

主廚有個好習慣：他看到燈亮，會「看一眼的同時順手按熄」，一個動作完成。如果先看、再另外伸手去按熄，中間剛好服務生又按了一次，就會漏掉一張單。

小明也發現，廚房裡的東西有不同的規矩：一把刀可以交給別人帶走，交出去就是對方在用；牆上的食譜大家可以同時看；但同一鍋正在收汁的醬，絕對不能讓兩個人同時攪。

| 故事裡 | Rust 裡 |
| --- | --- |
| 主廚和助手各做各的 | 執行緒：`thread::spawn` |
| 打烊前等所有人做完 | `JoinHandle::join()` |
| 出餐燈：誰都能看、誰都能按 | 原子型別 `AtomicBool` |
| 只有亮和不亮，按下就完成 | 原子操作：不會只做到一半 |
| 看一眼的同時按熄 | `swap(false)`：讀出來並清掉，一步完成 |
| 可以交給別人帶走的刀 | `Send`：可以搬到另一個執行緒 |
| 大家可以同時看的食譜 | `Sync`：可以被很多執行緒同時借用 |

## 原理

### 1. 開執行緒、等它結束

```rust
use std::thread;
use std::time::Duration;

let handle = thread::spawn(|| {
    for i in 1..=3 {
        println!("助手：切第 {i} 顆洋蔥");
        thread::sleep(Duration::from_millis(100));
    }
    "洋蔥切好了"                // 執行緒也可以回傳值
});

println!("主廚：先熱鍋");
let msg = handle.join().unwrap(); // 等助手做完，拿回它的回傳值
println!("{msg}");
```

- `thread::spawn` 立刻回傳一個 `JoinHandle`，新執行緒在背景開始跑。兩邊印出的順序每次都可能不同。
- `join()` 會等那個執行緒結束。它回傳 `Result`：執行緒 panic 的話是 `Err`，主執行緒可以決定怎麼處理，不會跟著當掉。
- **主執行緒結束時，整個程式就結束了**，還沒跑完的執行緒會被直接中止。所以要記得 `join`。
- 閉包通常要 `move`，把要用的資料交給新執行緒（第 7 天）。

### 2. 不想 `move`？用 `thread::scope`

```rust
let names = vec![String::from("毛球"), String::from("橘子")];
thread::scope(|s| {
    s.spawn(|| println!("借來看：{}", names.len()));
    s.spawn(|| println!("也借來看：{}", names[0]));
});   // 離開 scope 前，裡面開的執行緒一定都結束了
```

`thread::scope` 保證裡面的執行緒在 scope 結束前全部跑完，所以它們可以直接**借用**外面的變數，不用 `move`、也不用 `Arc`。

### 3. `Send` 和 `Sync`

- **`Send`**：這個型別的值可以**搬**到另一個執行緒。
- **`Sync`**：這個型別的值可以被很多執行緒**同時借用**（`&T` 可以跨執行緒）。

你不用自己實作它們，編譯器會依照型別的組成自動判斷。大部分型別兩個都是；`Rc` 兩個都不是（計數不是原子操作）；`RefCell` 是 `Send` 但不是 `Sync`。`thread::spawn` 要求閉包是 `Send`，所以不安全的東西根本搬不過去。這就是 Rust 說的「無懼並行」：資料競爭在編譯時就被擋下來。

### 4. 原子型別：不用上鎖的單一數值

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static STOP: AtomicBool = AtomicBool::new(false);
static PETS: AtomicU64 = AtomicU64::new(0);

STOP.store(true, Ordering::Relaxed);           // 寫
let stop = STOP.load(Ordering::Relaxed);       // 讀
PETS.fetch_add(1, Ordering::Relaxed);          // 加一，回傳加之前的值
let was = STOP.swap(false, Ordering::Relaxed); // 讀出舊值，同時寫入新值
```

原子操作由 CPU 保證「一次做完」：好幾個執行緒同時 `fetch_add`，也不會有人的加法被吃掉。它們不用上鎖，所以不會死結、不會中毒，速度也比 `Mutex` 快。限制是只能保護**一個**數字或 `bool`；要同時改好幾個欄位，還是得用 `Mutex`。

`static` 的原子變數全程式只有一份，每個執行緒都看得到，不需要 `Arc`。

### 5. `Ordering` 是什麼？

每個原子操作都要指定一個 `Ordering`，描述「這次讀寫跟其他記憶體操作之間的先後保證」。入門時記住兩個就好：

- `Ordering::Relaxed`：只保證這個值本身不會壞。適合獨立的開關和計數器，例如「要不要停」「一共摸了幾次」。
- `Ordering::SeqCst`：最嚴格、最不容易出錯。拿不定主意時就用它。

如果你想用一個原子開關告訴別的執行緒「另一份資料準備好了」，就需要更嚴格的 `Release`／`Acquire`，那是進階主題，可以先用 `Mutex` 或明天的 channel 代替。

### 6. 補充：`async`

你可能會在 Yarncat 看到 `async fn`（例如 `list_pictures`、`diary_add`）。那是 Tauri 指令的另一種並行模型：由非同步執行環境排程，讀檔時不會卡住介面。它跟執行緒是不同的工具，入門後再深入即可；這門課只需要知道「`async` 指令不會卡住視窗」。

## 對照 Yarncat

`main.rs` 開頭的兩個原子開關：

```rust
static FOLLOW_EVERYWHERE: AtomicBool = AtomicBool::new(false);   // 第 35 行
static PLACE_NOW: AtomicBool = AtomicBool::new(false);           // 第 41 行
```

`watch_cursor`（第 287 行）用 `thread::spawn` 開一個獨立的執行緒，每 16 毫秒輪詢一次游標。它跟前端的指令在不同的執行緒，兩邊用這兩個開關溝通：

```rust
#[tauri::command]
fn set_follow(on: bool) {                         // 第 887 行：前端換玩具時呼叫
    FOLLOW_EVERYWHERE.store(on, Ordering::Relaxed);
}

// set_screen（第 604 行）：換螢幕時，請監看執行緒馬上重擺
PLACE_NOW.store(true, Ordering::Relaxed);

// watch_cursor 的迴圈裡（第 298、312 行）
let now = PLACE_NOW.swap(false, Ordering::Relaxed);
let report = FOLLOW_EVERYWHERE.load(Ordering::Relaxed) || inside || was_inside;
```

- `FOLLOW_EVERYWHERE`：雷射光、逗貓棒要跟著游標跑遍全螢幕，就一直回報游標位置；毛線球只在乎長條裡面。前端換玩具時改它，監看執行緒每一格讀它。
- `PLACE_NOW`：平常監看執行緒每秒才檢查一次長條的位置；使用者換了螢幕，就把它設成 `true`，下一格（16 毫秒內）馬上重擺。
- `swap(false, ...)` 一次做到「讀出來並清掉」：不會漏掉（讀和清之間不會被別人插隊），也不會重複處理（清掉了，下一格就不會再擺一次）。這就是故事裡主廚「看一眼的同時按熄」。
- 兩個都只是開關，所以用原子型別，比 `Mutex<bool>` 輕得多，也完全不用擔心死結。

## 常見錯誤

### 執行緒的閉包忘了 `move`

```text
error[E0373]: closure may outlive the current function, but it borrows `tick`, which is owned by the current function
 --> src/main.rs:5:27
  |
5 |     let h = thread::spawn(|| {
  |                           ^^ may outlive borrowed value `tick`
6 |         println!("每 {tick} 格檢查一次");
  |                       ---- `tick` is borrowed here
  |
help: to force the closure to take ownership of `tick` (and any other referenced variables), use the `move` keyword
  |
5 |     let h = thread::spawn(move || {
  |                           ++++
```

或者改用 `thread::scope`，就可以借用。

### 對原子型別用 `+=`

```text
error[E0368]: binary assignment operation `+=` cannot be applied to type `Atomic<u32>`
 --> src/main.rs:4:5
  |
4 |     PETS += 1;
  |     ----^^^^^
  |     |
  |     cannot use `+=` on type `Atomic<u32>`
```

原子型別要用方法操作：`PETS.fetch_add(1, Ordering::Relaxed)`。（訊息裡的 `Atomic<u32>` 就是 `AtomicU32`，新版 Rust 把它們統一成一個泛型型別。）

### 忘了 `join`，執行緒的輸出不見了

程式沒有錯誤訊息，但新執行緒該印的東西沒印出來：主執行緒先跑完，整個程式就結束了。記得保留 `JoinHandle` 並 `join`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：叫巡邏的執行緒停下來

開一個執行緒每 100 毫秒印一次「巡邏中」，主執行緒睡 1 秒後用 `AtomicBool` 叫它停下，再 `join`。

參考解答的輸出（最後幾行；圈數大約是 10，可能多一兩圈或少一兩圈）：

```text
巡邏中
巡邏中
巡邏結束，一共巡了 10 圈
```

### 題 2：原子計數器

用 `AtomicU64` 取代昨天題 1 的 `Mutex<u32>`，比較兩種寫法。

參考解答的輸出：

```text
AtomicU64：10000
Mutex<u32>：10000
```

### 題 3（挑戰）：按 Enter 馬上整理

仿照 `PLACE_NOW`，寫一個「主執行緒每按一次 Enter 就請背景執行緒立刻重新整理」的程式，背景執行緒平時每 1 秒自己整理一次。輸入 `q` 再按 Enter 結束。

參考解答的輸出範例（時間會依你按 Enter 的時機不同）：

```text
每按一次 Enter 就馬上整理一次；輸入 q 再按 Enter 結束。
[  1.0 秒] 整理一次（定期）
[  2.0 秒] 整理一次（定期）
[  2.5 秒] 整理一次（你按了 Enter）
[  2.9 秒] 整理一次（你按了 Enter）
[  3.0 秒] 整理一次（定期）
[  4.0 秒] 整理一次（定期）
收工
```

想一想：在 50 毫秒內連按兩次 Enter，會整理幾次？為什麼這樣其實剛好符合需求？

## 小結

- `thread::spawn` 開執行緒，`join` 等它結束並拿回結果；主執行緒結束，整個程式就結束。
- `Send`（能搬過去）和 `Sync`（能一起借）由編譯器自動判斷，不安全的資料搬不進執行緒。
- 原子型別保護單一數值，不用上鎖；`swap` 可以「讀出並清掉」一步完成。
- 開關、計數器用原子型別；要一起改好幾個欄位，用 `Mutex`。

## 延伸閱讀

- 《Rust 程式設計語言》[16.1 使用執行緒同時執行程式碼](https://rust-lang.tw/book-tw/ch16-01-threads.html)、[16.4 透過 Sync 與 Send 特徵擴展並行性](https://rust-lang.tw/book-tw/ch16-04-extensible-concurrency-sync-and-send.html)
- [標準函式庫文件：`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html)
- 想深入原子操作和 `Ordering`：Mara Bos 的免費線上書 [Rust Atomics and Locks](https://marabos.nl/atomics/)
