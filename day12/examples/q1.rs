//! Day 12 題 1 參考解答
//!
//! 執行：cargo run --example q1

#[derive(Debug)]
enum Toy {
    Yarn,
    Laser,
    Wand,
}

#[derive(Debug)]
enum Mood {
    Sleep,
    Play(Toy),
    Eat { food: String, grams: u32 },
}

fn emoji(m: &Mood) -> &'static str {
    match m {
        Mood::Sleep => "😴",
        Mood::Play(_) => "🧶", // 不在乎在玩哪個玩具，用 _ 略過
        Mood::Eat { .. } => "🍗", // .. 表示「其他欄位都不看」
    }
    // 刪掉 Eat 那一格會得到：
    //   error[E0004]: non-exhaustive patterns: `&Mood::Eat { .. }` not covered
    // 編譯器會指出漏掉的是哪一種，這就是 match「窮舉」的保證。
}

/// 加碼：在 match 裡把資料拆出來，玩具不同、吃的量不同，就說不同的話
fn say(m: &Mood) -> String {
    match m {
        Mood::Sleep => String::from("呼……呼……"),
        Mood::Play(Toy::Yarn) => String::from("毛線球滾來滾去"),
        Mood::Play(toy) => format!("追著 {toy:?} 跑遍全螢幕"),
        Mood::Eat { food, grams } if *grams >= 100 => format!("{food}吃了 {grams} 克，吃太多了"),
        Mood::Eat { food, grams } => format!("{food}吃了 {grams} 克"),
    }
}

fn main() {
    let moods = [
        Mood::Sleep,
        Mood::Play(Toy::Wand),
        Mood::Play(Toy::Yarn),
        Mood::Eat { food: String::from("雞肉罐頭"), grams: 80 },
        Mood::Eat { food: String::from("鮪魚罐頭"), grams: 120 },
    ];
    for m in &moods {
        println!("{} {}", emoji(m), say(m));
    }
    println!("{:?}", Toy::Laser); // 讓每個玩具都有被用到
}
