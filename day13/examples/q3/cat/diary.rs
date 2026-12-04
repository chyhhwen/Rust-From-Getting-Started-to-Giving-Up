//! Day 13 題 3 參考解答（cat/diary.rs）

use super::Mood;

pub fn summary(moods: &[Mood]) -> String {
    let mut total = 0;
    for m in moods {
        // 子模組可以使用父模組的私有項目：super::mood_score 雖然沒有 pub，這裡照樣叫得到。
        total += super::mood_score(m);
    }
    format!("今天 {} 筆紀錄，開心分數 {total}", moods.len())
}
