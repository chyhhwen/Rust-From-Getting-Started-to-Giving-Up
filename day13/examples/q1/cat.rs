//! Day 13 題 1 參考解答（cat.rs）：cat 模組

// enum 加了 pub，它的所有變體也跟著公開（struct 的欄位則要一個一個加 pub，見題 2）。
#[derive(Debug)]
pub enum Toy {
    Yarn,
    Laser,
    Wand,
}

#[derive(Debug)]
pub enum Mood {
    Sleep,
    Play(Toy),
    Eat { food: String, grams: u32 },
}
