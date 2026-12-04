//! Day 10 題 2：幫 Cat 加上 birthday 和 describe 兩個方法
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數、欄位用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

struct Cat {
    name: String,
    age: u8,
    coat: String,
}

impl Cat {
    fn new(name: &str) -> Cat {
        Cat { name: name.to_string(), age: 1, coat: String::from("灰色") }
    }

    /// 過生日：age 加 1。要修改自己，所以是 &mut self
    fn birthday(&mut self) {
        todo!("題 2：age 加 1")
    }

    /// 回傳「毛球（2 歲，灰色）」這樣的字串。只需要讀，所以是 &self
    /// 提示：format!("{}（{} 歲，{}）", self.name, self.age, self.coat)
    fn describe(&self) -> String {
        todo!("題 2：組出描述文字")
    }
}

fn main() {
    // 想一想：c 要不要加 mut？
    let c = Cat::new("毛球");
    println!("{}", c.describe());
    todo!("題 2：讓毛球過一次生日，再印一次描述")
}
