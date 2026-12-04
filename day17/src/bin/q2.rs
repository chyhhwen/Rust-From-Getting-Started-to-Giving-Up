//! Day 17 題 2：泛型 struct Pair<T>
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! struct Pair<T> { a: T, b: T } 裝兩個同型別的值。
//! 幫它寫 fn swap(self) -> Pair<T>，回傳 a、b 對調後的新 Pair。
//! 提示：impl 也要寫泛型：impl<T> Pair<T> { ... }

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

#[derive(Debug)]
struct Pair<T> {
    a: T,
    b: T,
}

impl<T> Pair<T> {
    fn swap(self) -> Pair<T> {
        todo!("題 2：a、b 對調")
    }
}

fn main() {
    let p = Pair { a: 1, b: 2 };
    println!("{p:?} → {:?}", Pair { a: 1, b: 2 }.swap());

    let names = Pair { a: String::from("毛球"), b: String::from("橘子") };
    println!("交換後：{:?}", names.swap());
}
