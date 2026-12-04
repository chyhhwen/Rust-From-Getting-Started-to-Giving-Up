//! Day 19 題 3（挑戰）：要存起來的閉包必須是 'static
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! store 把一個閉包存成 Box<dyn Fn()>（第 22 天會講 Box 和 dyn，現在當成「一個可以存起來的函式」）。
//! F: Fn() + 'static 規定：這個閉包不能借用任何會先消失的區域變數。
//!   1. 把 main 裡那行註解打開，讀錯誤訊息。
//!   2. 用 move 修好它，然後呼叫存起來的閉包。

// 還沒寫完時，有些變數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn store<F: Fn() + 'static>(f: F) -> Box<dyn Fn()> {
    Box::new(f)
}

fn main() {
    let name = String::from("毛球");
    // let f = store(|| println!("{name} 喵了一聲"));
    todo!("題 3：打開上面那行讀錯誤，再用 move 修好並呼叫 f()")
}
