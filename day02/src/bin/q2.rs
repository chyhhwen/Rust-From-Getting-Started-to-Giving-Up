//! Day 2 題 2：用遮蔽（shadowing）把字串 "42" 變成數字
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些變數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables)]

fn main() {
    let n = "42"; // 現在 n 是字串（&str）

    // 用同一個名字 n 再宣告一次，這次是 i32：
    //   let n: i32 = n.parse().unwrap();
    // 然後印出 n + 1。
    todo!("題 2：把 n 遮蔽成 i32，印出 n + 1")
}
