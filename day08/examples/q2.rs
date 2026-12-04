//! Day 8 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// 把 n 加到清單最後面
fn add_cat(names: &mut Vec<String>, n: &str) {
    // names 是可變參照，可以透過它修改呼叫者的清單。
    names.push(n.to_string());
}

fn main() {
    // 要可變地借出去，變數本身就得是 mut。
    let mut names: Vec<String> = Vec::new();
    println!("一開始：{names:?}");

    add_cat(&mut names, "毛球"); // &mut：可變地借出去，借的期間只有 add_cat 能動它
    add_cat(&mut names, "橘子");
    println!("加完之後：{names:?}");
    println!("一共 {} 隻", names.len());
}
