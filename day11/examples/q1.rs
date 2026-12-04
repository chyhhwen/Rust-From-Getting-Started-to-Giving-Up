//! Day 11 題 1 參考解答
//!
//! 執行：cargo run --example q1

#[derive(Debug)]
enum Toy {
    Yarn,  // 毛線球
    Laser, // 雷射光
    Wand,  // 逗貓棒
}

fn follows_everywhere(t: &Toy) -> bool {
    // match 會比對 t 是哪一個變體，執行那一格的程式，整個 match 的值就是回傳值。
    match t {
        Toy::Yarn => false,
        Toy::Laser => true,
        Toy::Wand => true,
    }
    // 也可以寫成 Toy::Laser | Toy::Wand => true，| 是「或」。
}

fn main() {
    for t in [Toy::Yarn, Toy::Laser, Toy::Wand] {
        println!("{t:?} → {}", follows_everywhere(&t));
    }
}
