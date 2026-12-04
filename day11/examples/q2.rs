//! Day 11 題 2 參考解答
//!
//! 執行：cargo run --example q2

#[derive(Debug)]
enum Toy {
    Yarn,
    Laser,
    Wand,
}

#[derive(Debug)]
enum Mood {
    Sleep,                           // 不帶資料
    Play(Toy),                       // 像 tuple 一樣帶一個值
    Eat { food: String, grams: u32 }, // 像 struct 一樣帶有名字的欄位
}

/// 加碼（明天的 match 預告）：把變體帶的資料拆出來用
fn describe(m: &Mood) -> String {
    match m {
        Mood::Sleep => String::from("在睡覺"),
        Mood::Play(toy) => format!("在玩 {toy:?}"),
        Mood::Eat { food, grams } => format!("在吃{food}，{grams} 克"),
    }
}

fn main() {
    let moods = [
        Mood::Sleep,
        Mood::Play(Toy::Laser),
        Mood::Eat { food: String::from("雞肉罐頭"), grams: 80 },
    ];
    for m in &moods {
        println!("{m:?} → 毛球{}", describe(m));
    }

    // 三種心情的型別都是 Mood，所以可以放在同一個陣列裡。
    // 這就是 enum 的好處：「好幾種可能」被收成「一種型別」。
    println!("毛線球和逗貓棒也是玩具：{:?}、{:?}", Toy::Yarn, Toy::Wand);
}
