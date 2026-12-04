//! Day 13 題 2 參考解答（main.rs）
//!
//! 執行：cargo run --example q2

mod cat;

use cat::Cat;

fn main() {
    let mut c = Cat::new("毛球");
    println!("{} 現在 {} 歲", c.name, c.age());
    c.birthday();
    println!("過完生日：{} 歲", c.age());

    c.name.push_str("（大胃王）"); // name 是 pub，可以直接改
    println!("改名：{}", c.name);

    // c.age = 5;
    // ↑ 打開會得到 error[E0616]: field `age` of struct `Cat` is private
    //   年齡只能透過 birthday() 一年一年加，外面的人沒辦法把貓直接改成 5 歲。
}
