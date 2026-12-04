//! Day 19 題 2：struct 裡放參照，要標生命週期
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! struct Highlight<'a> { text: &'a str }：一段「指著日記裡某一句」的重點，本身不擁有文字。
//!   1. 寫 fn first_sentence(diary: &str) -> Highlight：用 diary.split('。').next() 取出第一句。
//!      （只有一個參照參數，編譯器會自己推斷回傳的 Highlight 借自 diary，不用寫 'a。）
//!   2. 寫一段「Highlight 比原本的字串活得更久」的程式，讀錯誤訊息，再把它改成註解。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

#[derive(Debug)]
struct Highlight<'a> {
    text: &'a str,
}

fn first_sentence(diary: &str) -> Highlight<'_> {
    todo!("題 2：取出第一句")
}

fn main() {
    let diary = String::from("今天摸了 12 次。玩雷射光 340 秒。晚上睡在紙箱裡。");
    let h = first_sentence(&diary);
    println!("{h:?}");

    // 第 2 步：在這裡寫一段會編譯失敗的程式（讓 Highlight 比它指向的字串活得更久）
}
