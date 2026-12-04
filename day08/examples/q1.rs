//! Day 8 題 1 參考解答
//!
//! 執行：cargo run --example q1

/// 所有名字的總長度（位元組數）
fn total_len(names: &Vec<String>) -> usize {
    let mut total = 0;
    // names 是借來的 &Vec<String>，for 走過它時，每個 n 也是借來的 &String。
    for n in names {
        total += n.len();
    }
    total
}

fn main() {
    let names = vec![
        String::from("毛球"),
        String::from("橘子"),
        String::from("黑糖"),
    ];

    // &names：借出去。total_len 只拿到參照，不會拿走 names。
    println!("總長度：{} 個位元組", total_len(&names));
    println!("呼叫完 names 還能用：{names:?}");

    // 為什麼 3 個兩字的名字是 18 而不是 6？因為 len() 算的是位元組，
    // 一個中文字在 UTF-8 裡佔 3 個位元組。明天（第 9 天）會詳細講。
}
