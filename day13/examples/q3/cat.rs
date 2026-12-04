//! Day 13 題 3 參考解答（cat.rs）

pub mod diary;

#[derive(Debug)]
pub enum Mood {
    Sleep,
    Play,
    Eat,
}

/// 沒有 pub：只有 cat 模組和它的子模組用得到
fn mood_score(m: &Mood) -> u32 {
    match m {
        Mood::Sleep => 1,
        Mood::Play => 3,
        Mood::Eat => 2,
    }
}
