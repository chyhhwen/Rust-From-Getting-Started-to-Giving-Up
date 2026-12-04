//! Day 25 題 3（挑戰）：仿照 link::Event，背景執行緒產生事件、主執行緒用 match 處理
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 1. 定義 enum Event { Msg(String), Conn, Changed }（跟 Yarncat link.rs 第 60–67 行一樣的形狀）。
//! 2. 開一個背景執行緒，依序送出：Changed、Conn、Msg("喵")、Msg("呼嚕")、Changed、Conn。
//! 3. 主執行緒用 for e in rx 收，用 match 分別處理：
//!      Msg(text) → 「隔壁的貓說：…」
//!      Conn      → 「連線狀態變了」
//!      Changed   → 「清單有變，重畫狀態視窗」

// 還沒寫完時，有些匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports)]

use std::sync::mpsc;
use std::thread;

// 在這裡定義 Event

fn main() {
    todo!("題 3：背景執行緒送事件，主執行緒 match 處理")
}
