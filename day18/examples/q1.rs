//! Day 18 題 1 參考解答
//!
//! 執行：cargo run --example q1

use std::fmt;

#[derive(Debug)] // Debug：給工程師看的格式，自動產生
struct Cat {
    name: String,
    age: u8,
    coat: String,
}

// Display：給使用者看的格式，Rust 不知道你想怎麼呈現，所以要自己寫。
impl fmt::Display for Cat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}（{} 歲，{}）", self.name, self.age, self.coat)
    }
}

fn main() {
    let cat = Cat { name: String::from("毛球"), age: 2, coat: String::from("橘色") };
    println!("{cat}"); // 用 Display
    println!("{cat:?}"); // 用 Debug

    // 實作了 Display，就自動得到 to_string()（標準函式庫替所有 Display 型別寫好了）。
    let s: String = cat.to_string();
    println!("轉成 String：{s}，共 {} 個字", s.chars().count());
}
