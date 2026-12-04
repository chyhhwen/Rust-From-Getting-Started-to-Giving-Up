//! Day 25 題 2 參考解答
//!
//! 執行：cargo run --example q2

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
    });

    loop {
        // 最多等 1 秒：等到就拿，等不到就回傳 Timeout，不會永遠卡在這裡
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(msg) => println!("收到：{msg}"),
            Err(RecvTimeoutError::Timeout) => println!("沒人理我"),
            Err(RecvTimeoutError::Disconnected) => {
                println!("大家都走了");
                break;
            }
        }
    }
}
