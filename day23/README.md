# Day 23｜Mutex 與共享狀態

[← Day 22](../day22/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 24 →](../day24/README.md)

> 第四週：並行、測試與真實世界　·　預計 1 小時

## 今天的目標

- 用 `Mutex<T>` 讓好幾個執行緒安全地修改同一份資料，並搭配 `Arc` 共享它。
- 理解「鑰匙（guard）離開作用域就自動解鎖」，學會盡早放鎖。
- 認識兩個陷阱：中毒（poisoned）和死結（deadlock）。

## 生活小故事：辦公室唯一的廁所

小明的辦公室只有一間廁所，門上掛著一塊翻牌：「空」或「使用中」。進去前翻成「使用中」，其他人看到就在外面等；出來時翻回「空」，下一個人就能進去。有了這塊牌子，再也沒有人會尷尬地撞門。

後來公司換了一扇智慧門：只要人走出門，牌子就會自動翻回「空」。以前偶爾有人忘了翻牌，大家在外面白等一個小時；換了新門之後，這種事再也沒發生過。

但智慧門管不了一件事：有個同事每次都帶手機進去滑半小時，外面排了一長串的人。主管只好宣布：「廁所只做廁所的事，看影片請回座位。」

有一天更驚險：某位同事在廁所裡突然昏倒。救護車離開之後，總務在門上貼了一張紙條：「請先檢查」。下一個要進去的人得先確認裡面沒問題，才能照常使用。

最荒謬的是阿傑：他人在廁所裡，卻用手機登記了「下一個使用廁所」，然後坐在裡面等通知。通知永遠不會來，因為廁所要等他自己出去才會空出來。

| 故事裡 | Rust 裡 |
| --- | --- |
| 門上的「使用中」翻牌 | `Mutex<T>`：一次只讓一個執行緒碰資料 |
| 進門前翻牌 | `lock()` 拿到 `MutexGuard`（鑰匙） |
| 走出門自動翻回「空」 | 鑰匙離開作用域，自動解鎖 |
| 在裡面滑手機半小時 | 拿著鎖做慢的事，所有人都得等 |
| 有人昏倒，門上貼「請先檢查」 | 拿著鎖的執行緒 panic，鎖被標成中毒 |
| 人在裡面又排隊等自己 | 同一個執行緒重複上鎖：死結 |

## 原理

### 1. `Mutex<T>`：上鎖才能碰資料

```rust
use std::sync::Mutex;

let m = Mutex::new(5);
{
    let mut num = m.lock().unwrap();  // 上鎖，拿到鑰匙 num
    *num += 1;                        // 透過鑰匙修改裡面的值
}                                     // num 離開作用域：自動解鎖
println!("{:?}", m.lock().unwrap());  // 6
```

- `Mutex` = mutual exclusion（互斥）。資料被**包在鎖裡面**，不拿到鎖根本碰不到資料，所以不可能「忘了上鎖就去改」。
- `lock()` 會一直等，直到拿到鎖。它回傳 `Result`，原因見下面的「中毒」。
- 拿到的 `MutexGuard` 用起來就像 `&mut T`，用 `*` 讀寫裡面的值。

### 2. 鑰匙離開作用域，就自動解鎖

這種「值被丟掉時自動收拾」的設計叫 RAII，第 7 天的 drop 就是它。對 `Mutex` 來說，代表**你不可能忘記解鎖**。反過來說，想盡早解鎖，就讓鑰匙盡早離開作用域：

```rust
let snapshot = {
    let mut s = settings.lock().unwrap();
    s.coat = String::from("orange");
    s.clone()           // 區塊的值：一份快照
};                      // ← 鎖在這裡就打開了
save_to_file(&snapshot);   // 慢的事在鎖外面做
```

也可以用 `drop(guard)` 手動提早丟掉。

### 3. `Arc<Mutex<T>>`：讓很多執行緒共享

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];
for _ in 0..10 {
    let c = Arc::clone(&counter);         // 每個執行緒一份 Arc
    handles.push(thread::spawn(move || {
        *c.lock().unwrap() += 1;          // 輪流上鎖修改
    }));
}
for h in handles { h.join().unwrap(); }
println!("{}", *counter.lock().unwrap()); // 10
```

`Arc` 負責「大家都擁有它」，`Mutex` 負責「一次只有一個人能改」。這是多執行緒程式最常見的組合。

### 4. 中毒：拿著鎖的執行緒出事了

如果某個執行緒拿著鎖的時候 panic，資料可能只改到一半。Rust 會把這把鎖標成**中毒**（poisoned），之後所有人 `lock()` 都會拿到 `Err`，提醒你「裡面的資料可能不完整」。

```rust
let guard = m.lock().unwrap_or_else(|e| e.into_inner());   // 中毒了也照用
```

要不要照用，看資料的性質：如果資料即使改到一半也不會出大事，可以用 `into_inner()` 取回鑰匙繼續用；否則 `unwrap()` 讓程式停下來比較安全。

### 5. 死結：自己等自己

```rust
let g = m.lock().unwrap();
let g2 = m.lock().unwrap();   // 永遠等不到：鎖在 g 手上
```

同一個執行緒還拿著鑰匙，又去要同一把鎖，就會一直等下去。標準函式庫只保證第二次 `lock()` 不會成功，實際上可能卡死，也可能 panic。兩個執行緒各拿一把鎖、又各自等對方那把，也是死結。

避免的原則：

- 拿著鎖的時間越短越好：改完、複製快照，就放鎖。
- **拿著鎖的時候，不要呼叫你控制不了的程式**（回呼函式、通知其他模組），因為你不知道它會不會回頭來拿同一把鎖。
- 需要拿好幾把鎖時，所有地方都用同一個順序拿。

### 6. `static` 也能放 `Mutex`

```rust
static DIARY_LOCK: Mutex<()> = Mutex::new(());
```

`Mutex::new` 可以在編譯時執行，所以能直接放在 `static` 裡，當成全程式共用的鎖。

## 對照 Yarncat

`update_settings`（`main.rs` 第 491–502 行）是教科書等級的寫法：

```rust
fn update_settings(app: &AppHandle, change: impl FnOnce(&mut Settings)) {
    let state = app.state::<Mutex<Settings>>();
    let snapshot = {
        let Ok(mut s) = state.lock() else {
            return;
        };
        change(&mut s);
        s.clone()
    };                              // ← 鎖在這裡就放掉了
    save_settings(app, &snapshot);  // 寫檔不拿著鎖
    let _ = app.emit("settings", &snapshot);
}
```

用一個大括號把「修改」包起來，複製一份快照就放鎖；寫檔、通知所有視窗都在鎖外面做。寫檔可能要好幾毫秒，`emit` 會觸發前端的程式，這些都不該讓其他想讀設定的執行緒乾等。

`link.rs` 處處都是這個模式。`set_on`（第 160–181 行）在大括號裡改狀態，出了大括號才 `emit`：

```rust
let (run, dropped) = {
    let mut s = self.lock();
    // ……改連線狀態……
    (s.run, hang_up(&mut s))
};
if on {
    let link = self.clone();
    thread::spawn(move || link.run_loop(run));
}
if dropped {
    self.emit(Event::Conn);
}
self.emit(Event::Changed);
```

`emit` 會呼叫主程式傳進來的回呼函式 `sink`。主程式收到 `Changed` 事件時，會呼叫 `send_link_status`，裡面的 `link.status()` 要讀連線狀態，而 `status()` 第一件事就是 `self.lock()`，拿的正是同一把鎖（`main.rs` 第 743–760 行、`link.rs` 第 241–242 行）。如果 `emit` 寫在鎖裡面，就是故事裡阿傑的處境：自己等自己。

再看 `link.rs` 第 151–153 行處理中毒的方式：

```rust
/// 某個執行緒拿著鎖時當掉，鎖會被標成壞掉；裡面的資料還是能用，照用
fn lock(&self) -> MutexGuard<'_, Inner> {
    self.inner.lock().unwrap_or_else(|e| e.into_inner())
}
```

連線狀態就算改到一半，下一輪廣播、下一次連線也會把它修正回來，所以選擇照用，而不是讓整個連線功能停擺。註解把這個判斷寫得很清楚。

最後是 `diary_add` 用的 `static DIARY_LOCK: Mutex<()>`（第 631 行）。它的型別是 `Mutex<()>`：鎖裡面**沒有任何資料**。它保護的不是資料，而是一段流程：「讀日記檔、改、寫回去」要一次做完，兩次寫入才不會互相蓋掉。

## 常見錯誤

### 沒有 `Arc` 就想讓很多執行緒共用

```text
error[E0382]: use of moved value: `counter`
 --> src/main.rs:8:36
  |
5 |     let counter = Mutex::new(0u32);
  |         ------- move occurs because `counter` has type `std::sync::Mutex<u32>`, which does not implement the `Copy` trait
6 |     let mut handles = Vec::new();
7 |     for _ in 0..10 {
  |     -------------- inside of this loop
8 |         handles.push(thread::spawn(move || {
  |                                    ^^^^^^^ value moved into closure here, in previous iteration of loop
```

第一圈就把 `counter` 搬進第一個執行緒了，第二圈沒東西可搬。用 `Arc::new(Mutex::new(0))`，每一圈 `Arc::clone` 一份。

### 鑰匙沒有 `mut`

```text
error[E0596]: cannot borrow `g` as mutable, as it is not declared as mutable
 --> src/main.rs:5:6
  |
5 |     *g += 1;
  |      ^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
4 |     let mut g = m.lock().unwrap();
  |         +++
```

要透過鑰匙修改資料，鑰匙本身要宣告成 `mut`。

### 程式卡住不動

死結不會有任何錯誤訊息，程式就是停在那裡。遇到這種情況，先找「拿著鎖的時候又呼叫了什麼」，特別是會回頭拿同一把鎖的函式。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：大家一起加

用 `Arc<Mutex<u32>>` 開 10 個執行緒，每個加 1000 次，最後印出 10000。

參考解答的輸出：

```text
總數：10000
```

### 題 2：鎖兩次

故意在 `let g = m.lock().unwrap();` 之後、`drop(g)` 之前再 `m.lock()` 一次，觀察程式卡住，說明原因。程式卡住時按 `Ctrl+C` 結束。

參考解答預設不會真的卡住（用 `try_lock` 觀察），想親眼看卡住就執行 `cargo run --example q2 -- --deadlock`。預設模式的輸出：

```text
拿著第一把鑰匙時，再試一次 try_lock：拿不到
drop 之後再 lock：拿到了，值是 0

原因：lock() 會一直等，直到鎖被打開。第一把鑰匙 g 還在同一個執行緒手上，
要等到 g 被丟掉鎖才會打開；但程式卡在第二次 lock()，永遠走不到丟掉 g 的那一行。
自己等自己，這就是死結（deadlock）。
（標準函式庫只保證第二次 lock 不會成功：實際上可能卡住，也可能 panic，不要依賴哪一種。）
```

### 題 3（挑戰）：鎖外存檔、鎖外通知

寫一個 `struct Settings { coat: String }` 放在 `Mutex` 裡，實作 `update(&self, change: impl FnOnce(&mut Settings))`，在鎖外面印出「已存檔：…」，並說明為什麼印出動作要放在鎖外。練習檔的 `update` 最後還要呼叫 `self.coat()` 通知視窗，而 `coat()` 自己也會拿同一把鎖。

參考解答的輸出：

```text
已存檔：Settings { coat: "orange" }
通知視窗：現在的毛色是 orange
已存檔：Settings { coat: "orange（虎斑）" }
通知視窗：現在的毛色是 orange（虎斑）
```

想一想：把「通知」搬進鎖還沒放掉的大括號裡，會怎樣？（試試看，然後按 `Ctrl+C`。）

## 小結

- `Mutex<T>` 把資料包在鎖裡，不上鎖就碰不到；鑰匙離開作用域自動解鎖。
- 多執行緒共享就用 `Arc<Mutex<T>>`。
- 鎖裡只做最少的事：修改、複製快照，然後放鎖；寫檔、通知、呼叫回呼都在鎖外面。
- 中毒表示有人拿著鎖時 panic，可以選擇用 `into_inner()` 照用；死結沒有錯誤訊息，程式會直接卡住。

## 延伸閱讀

- 《Rust 程式設計語言》[16.3 共享狀態並行](https://rust-lang.tw/book-tw/ch16-03-shared-state.html)
- [標準函式庫文件：`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html)：「Poisoning」一節說明中毒的細節。
