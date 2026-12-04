//! Day 19 題 1：longer 要標生命週期
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 fn longer<'a>(a: &'a str, b: &'a str) -> &'a str：回傳比較長的那個（一樣長就回傳 a）。
//! 寫好之後，試著把三個 'a 和 <'a> 都拿掉，執行一次讀錯誤訊息，再加回來。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!("題 1：回傳比較長的字串")
}

fn main() {
    println!("{}", longer("毛球", "橘子貓"));

    let name = String::from("黑糖");
    {
        let nickname = String::from("黑糖小姐");
        let l = longer(&name, &nickname);
        println!("{l}"); // 在 nickname 還活著的時候用 l：沒問題
    }
}
