# Day 25｜channel 與訊息傳遞

[← Day 24](../day24/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 26 →](../day26/README.md)

> 第四週：並行、測試與真實世界　·　預計 1 小時

## 今天的目標

- 用 `mpsc::channel` 在執行緒之間傳送訊息。
- 理解 `send` 會交出所有權，所以傳訊息天生沒有資料競爭。
- 會用 `recv`、`recv_timeout`、`for msg in rx`，並知道 channel 什麼時候會「關閉」。

## 生活小故事：銀行的投單口

小明去銀行幫毛球繳寵物保險。大廳服務台旁有一個投單口：客人把需求寫在單子上，投進去就可以去做別的事；櫃員在後面一張一張拿出來處理。客人和櫃員不必同時站在同一個地方，也不用彼此等待。

單子一旦投進去，就是銀行的了，客人沒辦法再把手伸進去改字。所以不會發生「櫃員正在處理，客人卻在旁邊偷改金額」這種事。

投單口只有一個，寫單子的人卻可以有很多：一般客人、企業客戶、代辦的業務員，大家都投進同一個口；後面處理的櫃員只有一位。

這位櫃員有自己的習慣：有單就處理，沒單就等。中午他會設一個鬧鐘：「再等十分鐘，沒人投單我就先去吃飯。」到了傍晚，大門拉下、最後一位客人也離開了，他把箱子裡剩下的單子處理完，確定不會再有人投單，才收工回家。

| 故事裡 | Rust 裡 |
| --- | --- |
| 投單口 | channel |
| 寫單子、投進去 | `Sender::send` |
| 一張一張拿出來處理 | `Receiver::recv` |
| 投進去就改不了 | `send` 會交出所有權 |
| 很多人投、一位櫃員處理 | mpsc：多個生產者、單一消費者 |
| 再等十分鐘，沒單就去吃飯 | `recv_timeout` |
| 所有客人都走了、單子處理完才收工 | 所有 `Sender` 都消失後，`recv` 回傳 `Err` |

## 原理

### 1. 建立 channel

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();       // tx：Sender（送），rx：Receiver（收）

thread::spawn(move || {
    tx.send(String::from("喵")).unwrap();   // 送出
});

let msg = rx.recv().unwrap();         // 等到有訊息為止
println!("{msg}");
```

- `mpsc` = multiple producer, single consumer：可以有很多個 `Sender`，但只有一個 `Receiver`。
- channel 裡傳什麼型別，由第一次 `send` 的值推斷。
- `send` 回傳 `Result`：收的那一邊已經不在了，就會得到 `Err`。

### 2. `send` 交出所有權

```rust
let msg = String::from("喵");
tx.send(msg).unwrap();
// println!("{msg}");   // ← 編譯錯誤：msg 已經被送走了
```

送出去的值就不再屬於你。資料從頭到尾只有一個擁有者，只是從一個執行緒「搬」到另一個執行緒，所以根本不可能兩邊同時修改。Go 語言有句名言：「不要用共享記憶體來溝通，要用溝通來共享記憶體。」channel 就是這個意思：比起大家一起鎖住、修改同一份資料（第 23 天），把資料**送來送去**通常更簡單。

### 3. 很多個送的人：`tx.clone()`

```rust
for cat in 1..=3 {
    let tx = tx.clone();              // 每個執行緒一份 Sender
    thread::spawn(move || {
        tx.send(format!("貓 {cat} 喵")).unwrap();
    });
}
```

### 4. 三種收法

```rust
rx.recv()                                 // 一直等，直到有訊息（或 channel 關閉）
rx.try_recv()                             // 不等：有就拿，沒有就立刻回傳 Err
rx.recv_timeout(Duration::from_secs(1))   // 最多等 1 秒
for msg in rx { ... }                     // 一直收，直到 channel 關閉
```

### 5. channel 什麼時候關閉？

**所有的 `Sender` 都被丟掉，而且裡面的訊息都被拿完**，channel 才算關閉。這時 `recv()` 回傳 `Err`，`for msg in rx` 也就結束了。

這裡有一個超級常見的陷阱：主執行緒建立 channel 後，自己手上還拿著最原本的那個 `tx`。就算所有工作執行緒都送完、結束了，`for msg in rx` 還是會一直等，因為主執行緒的 `tx` 還在，channel 永遠不會關閉。解法：clone 完之後，`drop(tx)`。

### 6. 有上限的 channel

`mpsc::channel()` 沒有容量上限，送的人永遠不用等。`mpsc::sync_channel(10)` 則最多放 10 則，滿了 `send` 就會等，可以避免「送的太快、收的太慢」把記憶體塞爆。

## 對照 Yarncat

`link.rs` 測試裡的 `node`（第 711–719 行）把連線層接到 channel：

```rust
fn node(me: &str, ports: (u16, u16)) -> (Arc<Link>, mpsc::Receiver<Event>) {
    let (tx, rx) = mpsc::channel();
    let tx = Mutex::new(tx);
    let link = Link::new(me.into(), format!("電腦{me}"), ports, move |e| {
        let _ = tx.lock().unwrap().send(e);
    });
    link.set_ips(vec![Ipv4Addr::LOCALHOST]);
    (link, rx)
}
```

連線層會在好幾個不同的執行緒裡呼叫回呼（廣播迴圈、每條 TCP 連線），回呼把事件 `send` 進 channel，測試的主執行緒再用 `next_msg`（第 729–739 行）一則一則檢查：

```rust
match rx.recv_timeout(Duration::from_secs(10)) {
    Ok(Event::Msg(v)) => return v,
    Ok(_) => {}
    Err(e) => panic!("沒收到訊息：{e}"),
}
```

`recv_timeout` 讓測試不會永遠卡住：10 秒內沒收到訊息，測試就失敗並說明原因。

補充一個驗證時發現的小細節：`Link::new` 要求回呼是 `Fn + Send + Sync`，以前的 Rust 裡 `Sender` 不能被好幾個執行緒同時使用（不是 `Sync`），所以要用 `Mutex` 包起來。**從 Rust 1.72 開始，`Sender` 本身就是 `Sync` 了**，這裡的 `Mutex::new(tx)` 其實可以省略（題 3 的參考解答就沒有用 `Mutex`）。Yarncat 保留它也完全正確，只是多一層。

macOS 版的 `cursor_in_strip`（`main.rs` 第 340–352 行）則用 channel 把結果從主執行緒「帶回來」：

```rust
let (tx, rx) = std::sync::mpsc::channel();
let w = win.clone();
win.run_on_main_thread(move || {
    let pos = /* 向 AppKit 問游標位置（只能在主執行緒做） */;
    let _ = tx.send(pos);
})
.ok()?;
rx.recv().ok().flatten()
```

macOS 的視窗只能在主執行緒操作，但 `watch_cursor` 在自己的執行緒裡。所以把工作丟給主執行緒做，做完用 channel 把答案送回來，`recv()` 等它送到。

## 常見錯誤

### 送出去之後又拿來用

```text
error[E0382]: borrow of moved value: `msg`
 --> src/main.rs:7:20
  |
5 |     let msg = String::from("喵");
  |         --- move occurs because `msg` has type `String`, which does not implement the `Copy` trait
6 |     tx.send(msg).unwrap();
  |             --- value moved here
7 |     println!("送出了 {msg}");
  |                       ^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
6 |     tx.send(msg.clone()).unwrap();
  |                ++++++++
```

想在送出前印出來，就把 `println!` 移到 `send` 前面。

### `for msg in rx` 永遠不結束

程式印完所有訊息後卡住，沒有任何錯誤訊息。九成是主執行緒手上還留著原本的 `tx`：在 clone 給所有執行緒之後加上 `drop(tx);`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：三隻貓，一個投單口

開三個執行緒，各送 5 則「貓 N 喵了第 M 聲」到同一個 channel，主執行緒全部收完印出。

參考解答的輸出（三隻貓的訊息會交錯，順序每次都不一樣，但同一隻貓的 5 聲一定照順序）：

```text
貓 1 喵了第 1 聲
貓 2 喵了第 1 聲
貓 3 喵了第 1 聲
貓 1 喵了第 2 聲
貓 2 喵了第 2 聲
……
一共收到 15 則
```

想一想：為什麼同一隻貓的訊息一定照順序，不同貓之間卻不一定？

### 題 2：沒人理我

用 `recv_timeout(Duration::from_secs(1))` 寫一個「等不到訊息就印『沒人理我』」的迴圈。練習檔裡送訊息的執行緒會在 0.3 秒、2.8 秒、3.1 秒各送一則，然後離開。

參考解答的輸出：

```text
收到：喵
沒人理我
沒人理我
收到：呼嚕
收到：哈氣
大家都走了
```

### 題 3（挑戰）：自己的 `Event`

仿照 `link::Event` 定義 `enum Event { Msg(String), Conn, Changed }`，寫一個背景執行緒產生事件、主執行緒用 `match` 分別處理。參考解答還仿照 Yarncat 的測試，把「回呼函式」接到 channel 上。

參考解答的輸出：

```text
清單有變，重畫狀態視窗
連線狀態變了
隔壁的貓說：喵
隔壁的貓說：呼嚕
清單有變，重畫狀態視窗
連線狀態變了
連線層結束
```

## 小結

- `mpsc::channel()` 給你一對 `(Sender, Receiver)`；`tx.clone()` 讓很多執行緒一起送。
- `send` 交出所有權，資料只是從一個執行緒搬到另一個，天生沒有資料競爭。
- `recv` 會等、`recv_timeout` 最多等一段時間、`try_recv` 不等。
- 所有 `Sender` 都消失、訊息也拿完，channel 才關閉；記得 `drop` 掉用不到的 `tx`。

## 延伸閱讀

- 《Rust 程式設計語言》[16.2 使用訊息傳遞在執行緒間傳送資料](https://rust-lang.tw/book-tw/ch16-02-message-passing.html)
- [標準函式庫文件：`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html)
