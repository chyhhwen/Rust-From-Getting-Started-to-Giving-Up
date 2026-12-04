//! Day 18 題 1：幫 Cat 實作 Display，讓 println!("{cat}") 印出「毛球（2 歲，橘色）」
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! Display 要實作一個方法：
//!   fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result
//! 裡面用 write!(f, "格式", 值...) 把文字寫進 f，用法跟 format! 一樣。

// 還沒寫完時，有些參數、欄位用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

use std::fmt;

#[derive(Debug)]
struct Cat {
    name: String,
    age: u8,
    coat: String,
}

impl fmt::Display for Cat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!("題 1：寫出「毛球（2 歲，橘色）」")
    }
}

fn main() {
    let cat = Cat { name: String::from("毛球"), age: 2, coat: String::from("橘色") };
    println!("{cat}");
    println!("{cat:?}");
}
