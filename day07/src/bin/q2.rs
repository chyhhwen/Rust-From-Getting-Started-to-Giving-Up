//! Day 7 題 2：拿走 vs. 借看
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 寫兩個函式：
//!   fn take(s: String)   參數是 String：呼叫時，所有權交給函式
//!   fn peek(s: &String)  參數是 &String：呼叫時，只是借給函式看
//! 在 main 裡分別呼叫，呼叫完再印一次原本的變數，看看哪一個會失敗、為什麼。

// 還沒寫完時，有些參數、函式用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn take(s: String) {
    todo!("題 2：印出「take 拿走了 …」")
}

fn peek(s: &String) {
    todo!("題 2：印出「peek 看了一眼 …」")
}

fn main() {
    let name = String::from("毛球");
    // 先呼叫 peek(&name)，再印 name；
    // 再呼叫 take(name)，再試著印 name（會編譯失敗：讀完錯誤後把那行改成註解）。
    todo!("題 2：呼叫 peek 和 take，觀察 name 還能不能用")
}
