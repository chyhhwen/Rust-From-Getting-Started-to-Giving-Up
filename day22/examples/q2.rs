//! Day 22 題 2 參考解答
//!
//! 執行：cargo run --example q2

fn main() {
    // 每個閉包的型別都不一樣（編譯器替每個閉包產生一個獨一無二的型別），
    // 不能直接放進同一個 Vec。Box<dyn Fn(i32) -> i32> 的意思是：
    // 「放在堆積上的、某個收 i32 回傳 i32 的東西」，大家的型別就統一了。
    let offset = 3;
    let steps: Vec<(&str, Box<dyn Fn(i32) -> i32>)> = vec![
        ("加 1", Box::new(|x| x + 1)),
        ("乘 2", Box::new(|x| x * 2)),
        ("減 3", Box::new(move |x| x - offset)), // 閉包也可以捕捉變數
    ];

    let mut n = 10;
    println!("一開始：{n}");
    for (name, f) in &steps {
        n = f(n); // 透過 Box 呼叫，執行時才決定實際呼叫哪個閉包（動態分派）
        println!("{name} → {n}");
    }
}
