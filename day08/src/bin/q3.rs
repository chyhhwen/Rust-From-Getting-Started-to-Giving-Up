//! Day 8 題 3（挑戰）：拿著第一個元素的參照，又 push 新元素，會怎樣？
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）

fn main() {
    // 第 1 步：把下面四行開頭的 // 刪掉，執行 cargo run --bin q3，讀編譯器的錯誤訊息。
    // let mut v = vec![String::from("毛球")];
    // let first = &v[0];
    // v.push(String::from("橘子"));
    // println!("第一隻：{first}");

    // 第 2 步：修好它（提示：調整順序，或複製一份），
    // 並用一兩句話寫下：為什麼 push 可能讓 first 指到無效的記憶體？
    // 想驗證的話，可以在 push 前後印出 v.capacity()（目前預留了幾格位置）。
    todo!("題 3：修好程式並說明原因")
}
