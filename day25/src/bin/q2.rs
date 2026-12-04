//! Day 25 題 2：等不到訊息就說「沒人理我」
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 送訊息的執行緒已經寫好了：它會在 0.3 秒、2.8 秒、3.1 秒各送一則，然後離開。
//! 請寫主執行緒的迴圈：用 rx.recv_timeout(Duration::from_secs(1))
//!   Ok(msg)                              → 印出「收到：…」
//!   Err(RecvTimeoutError::Timeout)       → 印出「沒人理我」，繼續等
//!   Err(RecvTimeoutError::Disconnected)  → 送的人都走了：印出「大家都走了」，離開迴圈

// 還沒寫完時，有些匯入、變數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports, unused_variables)]

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        tx.send("喵").unwrap();
        thread::sleep(Duration::from_millis(2500));
        tx.send("呼嚕").unwrap();
        thread::sleep(Duration::from_millis(300));
        tx.send("哈氣").unwrap();
    }); // tx 在這裡被丟掉

    todo!("題 2：用 recv_timeout 寫出等待迴圈")
}
