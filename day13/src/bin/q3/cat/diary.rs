//! cat::diary 模組：cat 的子模組

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables)]

// super 指的是上一層，也就是 cat 模組。
use super::Mood;

/// 回傳「今天 5 筆紀錄，開心分數 10」這樣的文字。
/// 提示：用 for 走過 moods，用 super::mood_score(m) 算每一筆的分數再加總。
pub fn summary(moods: &[Mood]) -> String {
    todo!("題 3：用 super::mood_score 算出總分")
}
