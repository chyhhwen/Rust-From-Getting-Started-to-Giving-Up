//! Day 8 題 1：借來算總長度，算完清單還是原本的主人的
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

/// 所有名字的總長度（位元組數）。參數是 &Vec<String>：只借來看，不拿走。
/// 提示：用 for 走過 names，把每個名字的 .len() 加起來。
fn total_len(names: &Vec<String>) -> usize {
    todo!("題 1：算出總長度")
}

fn main() {
    let names = vec![
        String::from("毛球"),
        String::from("橘子"),
        String::from("黑糖"),
    ];
    println!("總長度：{} 個位元組", total_len(&names));
    println!("呼叫完 names 還能用：{names:?}");
}
