//! Day 9 題 3 參考解答
//!
//! 執行：cargo run --example q3

/// 寫法一：用迴圈一個字一個字處理
fn clean_name(s: &str) -> String {
    let mut out = String::new(); // 一本空白的新日記，我們擁有它，可以一直往後寫
    let mut count = 0;
    for c in s.chars() {
        if c.is_control() {
            continue; // 控制字元（響鈴、tab、換行……）直接跳過
        }
        if count == 40 {
            break; // 已經有 40 個字了
        }
        out.push(c);
        count += 1;
    }
    // trim() 回傳的是 &str（指著 out 裡中間那一段的書籤），
    // 函式結束時 out 會被釋放，書籤不能帶出去，所以用 to_string() 複製成新的 String 再回傳。
    out.trim().to_string()
}

/// 寫法二：Yarncat 的寫法（link.rs 第 592–594 行），一條鏈做完（第 21 天會講迭代器）
fn clean_name_yarncat(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(40).collect::<String>().trim().to_string()
}

fn main() {
    let long = "喵".repeat(50); // 50 個「喵」
    for raw in ["A\u{7}B", "  小明的電腦  ", "\t阿傑\n", long.as_str()] {
        let cleaned = clean_name(raw);
        assert_eq!(cleaned, clean_name_yarncat(raw)); // 兩種寫法結果一定要一樣，不一樣就 panic
        println!("{raw:?} → {cleaned:?}（{} 個字）", cleaned.chars().count());
    }
}
