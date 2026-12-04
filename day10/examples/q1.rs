//! Day 10 題 1 參考解答
//!
//! 執行：cargo run --example q1

#[derive(Debug)]
struct Cat {
    name: String,
    age: u8,
    coat: String,
}

impl Cat {
    /// 建立一隻新貓：預設 1 歲、灰色。
    /// 沒有 self 參數的函式叫「關聯函式」，用 Cat::new(...) 呼叫，常拿來當建構子。
    fn new(name: &str) -> Cat {
        Cat {
            name: name.to_string(),
            age: 1,
            coat: String::from("灰色"),
        }
    }
}

fn main() {
    let c = Cat::new("毛球");
    println!("{c:?}"); // Debug 格式
    println!("{c:#?}"); // {:#?} 是排版過的 Debug 格式，欄位多時比較好讀
    println!("名字：{}，{} 歲，{}", c.name, c.age, c.coat);

    // 欄位名和變數同名時可以簡寫：Cat { name, age, coat } 等於 Cat { name: name, age: age, coat: coat }
    let name = String::from("橘子");
    let age = 3;
    let coat = String::from("橘色");
    let orange = Cat { name, age, coat };
    println!("{orange:?}");
}
