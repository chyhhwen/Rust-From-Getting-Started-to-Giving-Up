//! Day 14 題 1 參考解答
//!
//! 執行：cargo run --example q1

use std::collections::{HashMap, HashSet};

fn main() {
    let text = "喵 呼嚕 喵 哈氣 喵 呼嚕 喵";
    let mut counts: HashMap<String, u32> = HashMap::new();

    for w in text.split_whitespace() {
        // entry(key)：找到這個 key 的「位置」。
        // or_insert(0)：如果還沒有，就先放一個 0。回傳的是那個值的可變參照。
        // *... += 1：透過參照把值加 1。一次查詢就完成「有就加一、沒有就新增」。
        *counts.entry(w.to_string()).or_insert(0) += 1;
    }

    println!("一共 {} 種叫聲", counts.len());

    // HashMap 的順序是亂的，每次執行都可能不同，所以不直接用 for 走過它來印。
    // 改成照「第一次出現的順序」印：再走一次原文，用 HashSet 記住印過哪些。
    let mut printed = HashSet::new();
    for w in text.split_whitespace() {
        if printed.insert(w) {
            // insert 回傳 true：第一次放進去，也就是第一次遇到這個詞
            println!("{w}：{} 次", counts[w]); // 確定有這個 key，才用 [] 取值
        }
    }

    // get 回傳 Option：沒有這個 key 時是 None，不會 panic。
    println!("汪：{:?}", counts.get("汪"));
}
