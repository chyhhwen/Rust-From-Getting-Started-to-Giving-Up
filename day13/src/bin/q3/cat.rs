//! cat 模組

// 還沒寫完時，有些函式用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(dead_code)]

pub mod diary; // 子模組，內容在 cat/diary.rs；加 pub，main 才能用 cat::diary::summary

#[derive(Debug)]
pub enum Mood {
    Sleep,
    Play,
    Eat,
}

/// 每種心情的開心分數。沒有 pub：cat 模組外面（例如 main）叫不到它，
/// 但 cat 的子模組 diary 可以用 super::mood_score 叫到。
fn mood_score(m: &Mood) -> u32 {
    match m {
        Mood::Sleep => 1,
        Mood::Play => 3,
        Mood::Eat => 2,
    }
}
