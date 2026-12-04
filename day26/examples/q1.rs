//! Day 26 題 1 參考解答
//!
//! 執行測試：cargo test --example q1

fn valid_day(day: &str) -> bool {
    let b = day.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

fn main() {
    println!("這一題要用 cargo test --example q1 執行測試。");
    println!("2026-12-04 → {}", valid_day("2026-12-04"));
}

// #[cfg(test)]：這個模組只有在 cargo test 時才會被編譯，正式的執行檔裡不會有它。
#[cfg(test)]
mod tests {
    // tests 是子模組，use super::* 把父模組的東西（包括私有的 valid_day）都帶進來。
    use super::*;

    #[test]
    fn accepts_normal_day() {
        assert!(valid_day("2026-12-04"));
        assert!(valid_day("1999-01-31"));
    }

    #[test]
    fn rejects_slashes() {
        assert!(!valid_day("2026/12/04"));
    }

    #[test]
    fn rejects_empty() {
        assert!(!valid_day(""));
    }

    #[test]
    fn rejects_wrong_length() {
        assert!(!valid_day("2026-12-041"), "11 個字元"); // 第二個參數是失敗時要顯示的說明
        assert!(!valid_day("2026-12-4"), "9 個字元");
        assert!(!valid_day("26-12-04"), "年只有兩位");
    }

    #[test]
    fn rejects_full_width_digits() {
        // 全形數字每個佔 3 個位元組，長度不會剛好是 10
        assert!(!valid_day("２０２６-１２-０４"));
    }

    #[test]
    fn rejects_letters_and_spaces() {
        assert!(!valid_day("2026-1a-04"));
        assert!(!valid_day(" 2026-12-04"));
        assert!(!valid_day("2026-12-04 "));
    }

    #[test]
    fn dash_must_be_in_the_right_place() {
        assert!(!valid_day("202-612-04"));
        assert!(!valid_day("2026--1204"));
    }
}
