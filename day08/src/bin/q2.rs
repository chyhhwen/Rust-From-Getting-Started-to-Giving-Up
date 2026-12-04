//! Day 8 題 2：用可變參照把新名字加進清單
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

/// 把 n 加到清單最後面。提示：names.push(...) 要的是 String，n 是 &str，用 n.to_string() 轉
fn add_cat(names: &mut Vec<String>, n: &str) {
    todo!("題 2：把 n 推進清單")
}

fn main() {
    // 想一想：names 要不要加 mut？呼叫 add_cat 時要怎麼把它「可變地借出去」？
    let names: Vec<String> = Vec::new();
    println!("一開始：{names:?}");
    todo!("題 2：呼叫 add_cat 加入「毛球」和「橘子」，再印出清單")
}
