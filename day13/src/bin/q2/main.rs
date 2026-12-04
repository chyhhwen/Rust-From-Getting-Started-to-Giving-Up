//! Day 13 題 2：age 欄位保持私有，只能透過 age() 讀、透過 birthday() 改
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2/（cargo run --example q2）
//!
//! 先完成旁邊 cat.rs 裡的兩個方法，再回來做第 2 步。

mod cat;

use cat::Cat;

fn main() {
    let mut c = Cat::new("毛球");
    println!("{} 現在 {} 歲", c.name, c.age());
    c.birthday();
    println!("過完生日：{} 歲", c.age());

    // 第 2 步：把下一行開頭的 // 刪掉，執行一次，讀錯誤訊息（從 main 不能直接改私有欄位），再改回註解。
    // c.age = 5;
}
