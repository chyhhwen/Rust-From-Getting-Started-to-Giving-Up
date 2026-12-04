//! Day 9 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// 寫法一：用 for 迴圈一格一格檢查，最直白
fn valid_day(day: &str) -> bool {
    let b = day.as_bytes(); // &[u8]：把字串當成一排位元組來看（借用，不會複製）
    if b.len() != 10 {
        return false;
    }
    for i in 0..10 {
        let c = b[i];
        if i == 4 || i == 7 {
            if c != b'-' {
                return false;
            }
        } else if !c.is_ascii_digit() {
            return false;
        }
    }
    true
}

/// 寫法二：Yarncat 的寫法（main.rs 第 646–650 行），學完第 21 天的迭代器就看得懂了
fn valid_day_yarncat(day: &str) -> bool {
    let b = day.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

fn main() {
    for day in ["2026-12-04", "2026/12/04", "26-12-04"] {
        println!("{day:>10} → {}（Yarncat 寫法：{}）", valid_day(day), valid_day_yarncat(day));
    }

    // 為什麼可以用位元組檢查？因為合法的日期只會有英文數字和 -，每個都剛好 1 個位元組。
    // 如果有人傳進全形數字「２０２６-１２-０４」，它的位元組數不是 10，第一關就被擋下來。
    println!("全形數字 → {}", valid_day("２０２６-１２-０４"));
}
