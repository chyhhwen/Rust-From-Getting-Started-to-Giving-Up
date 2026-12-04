//! Day 25 題 1：三隻貓，一個投單口
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 1. let (tx, rx) = mpsc::channel();
//! 2. 開 3 個執行緒（貓 1、貓 2、貓 3），每個用自己的 tx.clone() 送 5 則「貓 N 喵了第 M 聲」。
//! 3. 主執行緒用 for msg in rx 收完全部、印出來，最後印「一共收到 15 則」。
//! 注意：for msg in rx 要等「所有 Sender 都消失」才會結束。主執行緒手上那個原本的 tx 記得 drop 掉！

// 還沒寫完時，有些匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports)]

use std::sync::mpsc;
use std::thread;

fn main() {
    todo!("題 1：三個執行緒送訊息，主執行緒全部收完")
}
