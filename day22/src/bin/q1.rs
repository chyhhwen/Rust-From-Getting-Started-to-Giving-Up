//! Day 22 題 1：看 Rc 的計數怎麼變
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 1. 建立 let a = Rc::new(String::from("毛球"));
//! 2. clone 兩次（Rc::clone(&a)），印出 Rc::strong_count(&a)。
//! 3. 讓其中一個 clone 寫在內層的 { } 裡，離開大括號之後再印一次計數。

// 還沒寫完時，有些匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports)]

use std::rc::Rc;

fn main() {
    todo!("題 1：觀察 Rc 的計數")
}
