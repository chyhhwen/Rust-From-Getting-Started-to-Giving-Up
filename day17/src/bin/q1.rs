//! Day 17 題 1：一個 largest，整數和浮點數都能用
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T，回傳最大的那個。
//!   PartialOrd：T 可以用 > 比大小
//!   Copy：T 可以直接複製（才能把 xs[0] 拿出來放進變數）
//! 提示：先 let mut m = xs[0];，再用 for 走過 xs，遇到更大的就換掉。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T {
    todo!("題 1：找出最大的那個")
}

fn main() {
    println!("最大的整數：{}", largest(&[3, 7, 2, 5]));
    println!("最大的浮點數：{}", largest(&[1.5, 0.3, 2.25]));
    println!("最大的字元：{}", largest(&['毛', '球', '貓']));
}
