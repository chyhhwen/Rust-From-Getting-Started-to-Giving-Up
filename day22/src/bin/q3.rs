//! Day 22 題 3（挑戰）：Rc 不能跨執行緒，換成 Arc
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 1. 把下面註解裡的程式打開，讀編譯錯誤（注意訊息裡的 Send）。
//! 2. 把 Rc 換成 std::sync::Arc（用法一模一樣），開 3 個執行緒，各自印出共享的名字和目前的計數。
//! 3. 用一兩句話說明：Send 是什麼意思？為什麼 Rc 不是 Send？

fn main() {
    // use std::rc::Rc;
    // use std::thread;
    // let name = Rc::new(String::from("毛球"));
    // let copy = Rc::clone(&name);
    // let h = thread::spawn(move || println!("執行緒裡：{copy}"));
    // h.join().unwrap();
    todo!("題 3：讀錯誤，再改用 Arc 開 3 個執行緒")
}
