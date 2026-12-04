//! Day 12 題 2 參考解答
//!
//! 執行：cargo run --example q2

const MB: u64 = 1024 * 1024;

fn size_label(bytes: u64) -> &'static str {
    // match 由上往下比對，第一個符合的那一格生效，所以範圍小的條件要放前面。
    match bytes {
        0 => "空檔",
        b if b < MB => "小於 1 MB", // 守衛：模式符合「而且」if 條件成立才算
        b if b < 20 * MB => "小於 20 MB",
        _ => "太大", // 剩下的全部
    }
}

/// 另一種寫法：用範圍模式。..MB 表示「小於 MB」（不含 MB）
fn size_label_ranges(bytes: u64) -> &'static str {
    match bytes {
        0 => "空檔",
        1..MB => "小於 1 MB",
        MB..20_971_520 => "小於 20 MB", // 範圍模式的兩端要是常數或字面值，20 MB = 20971520
        _ => "太大",
    }
}

fn main() {
    for bytes in [0, 512, MB, 5 * MB, 20 * MB, 25 * MB] {
        assert_eq!(size_label(bytes), size_label_ranges(bytes)); // 兩種寫法結果要一樣
        println!("{bytes:>9} 位元組 → {}", size_label(bytes));
    }
}
