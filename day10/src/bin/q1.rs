//! Day 10 題 1：定義 Cat，並寫一個建立預設貓的 new
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

/// #[derive(Debug)] 讓 Cat 可以用 {:?} 印出來（第 18 天會解釋 derive）
#[derive(Debug)]
struct Cat {
    name: String,
    age: u8,
    coat: String,
}

impl Cat {
    /// 建立一隻新貓：名字由參數決定，預設 1 歲、灰色。
    /// 提示：回傳 Cat { name: ..., age: ..., coat: ... }，name 要從 &str 轉成 String
    fn new(name: &str) -> Cat {
        todo!("題 1：建立一隻 1 歲的灰色貓")
    }
}

fn main() {
    let c = Cat::new("毛球");
    println!("{c:?}");
    println!("名字：{}，{} 歲，{}", c.name, c.age, c.coat);
}
