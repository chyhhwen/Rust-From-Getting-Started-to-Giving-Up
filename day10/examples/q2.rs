//! Day 10 題 2 參考解答
//!
//! 執行：cargo run --example q2

struct Cat {
    name: String,
    age: u8,
    coat: String,
}

impl Cat {
    fn new(name: &str) -> Cat {
        Cat { name: name.to_string(), age: 1, coat: String::from("灰色") }
    }

    /// 過生日：要修改自己，所以是 &mut self
    fn birthday(&mut self) {
        self.age += 1;
    }

    /// 描述：只需要讀，所以是 &self
    fn describe(&self) -> String {
        format!("{}（{} 歲，{}）", self.name, self.age, self.coat)
    }
}

fn main() {
    let mut c = Cat::new("毛球"); // 要呼叫 &mut self 的方法，變數本身就要是 mut
    println!("{}", c.describe());
    c.birthday(); // 等於 Cat::birthday(&mut c)，Rust 自動幫你借用
    println!("過完生日：{}", c.describe());
}
