//! Day 7 題 3（挑戰，本週複習）：把貓名清單交給另一個執行緒印出來
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 步驟：
//!   1. 在 main 建立 Vec<String> 的貓名清單（例如 vec![String::from("毛球"), ...]）。
//!   2. 用 std::thread::spawn(move || { ... }) 開一個新執行緒，在裡面用 for 印出每個名字。
//!   3. spawn 會回傳一個 handle，呼叫 handle.join().unwrap() 等新執行緒跑完。
//!   4. 寫好之後拿掉 move，執行一次，讀編譯器怎麼說。

// 還沒寫完時，thread 還沒用到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports)]

use std::thread;

fn main() {
    todo!("題 3：把清單交給新執行緒印出來，並等它結束")
}
