//! Day 11 題 3 參考解答
//!
//! 執行：cargo run --example q3

fn find_cat(names: &[&str], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i); // 找到了：把位置包在 Some 裡
        }
    }
    None // 全部看完都沒有
}

fn main() {
    let names = ["毛球", "橘子", "黑糖"];
    for who in ["橘子", "小白"] {
        // 回傳值是 Option<usize>，不是 usize：你沒辦法「忘記」處理找不到的情況，
        // 不先拆開它，就拿不到裡面的數字。
        match find_cat(&names, who) {
            Some(i) => println!("{who} 在第 {} 個（索引 {i}）", i + 1),
            None => println!("找不到 {who}"),
        }
    }

    // 不想處理 None 時，可以給一個備案值：
    let pos = find_cat(&names, "小白").unwrap_or(999);
    println!("小白的位置（找不到就當 999）：{pos}");

    // 標準函式庫也有一樣功能的方法（第 21 天的迭代器）：
    println!("用 position 找黑糖：{:?}", names.iter().position(|n| *n == "黑糖"));
}
