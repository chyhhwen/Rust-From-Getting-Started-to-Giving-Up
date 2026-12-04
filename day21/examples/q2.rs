//! Day 21 題 2 參考解答
//!
//! 執行：cargo run --example q2

fn main() {
    let screens = ["1920×1080", "2560×1440"];

    for (i, s) in screens.iter().enumerate() {
        println!("螢幕 {}：{s}", i + 1); // 索引從 0 開始，給人看的編號從 1 開始
    }

    // 也可以用 map 把每一個變成 String，再收成一個 Vec（Yarncat 的 list_screens 就是這樣做的）：
    let labels: Vec<String> = screens
        .iter()
        .enumerate()
        .map(|(i, s)| format!("螢幕 {}：{s}", i + 1))
        .collect();
    println!("{labels:?}");
}
