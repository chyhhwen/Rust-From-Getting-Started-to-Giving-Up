//! Day 5 題 3 參考解答
//!
//! 執行：cargo run --example q3

fn check_name(s: &str) -> Result<(), String> {
    // if 也是表達式（明天會詳細講）：兩個分支各算出一個 Result，整個 if 的值就是回傳值。
    if !s.is_empty() && s.len() <= 20 && s.chars().all(|c| c.is_ascii_lowercase()) {
        Ok(())
    } else {
        // format! 跟 println! 用法一樣，只是不印出來，而是做出一個 String。
        Err(format!("毛色的名字不對：{s}"))
    }
}

fn main() {
    for name in ["gray", "Gray", ""] {
        println!("{name:?} → {:?}", check_name(name));
    }

    // 比起 bool，Result 可以把「為什麼不行」一起帶回去。Yarncat 的 set_coat 就是這樣，
    // 錯誤訊息會一路傳回前端。
    // if let 是第 12 天的內容，意思是「如果是 Err，就把裡面的訊息取出來叫 msg」。
    if let Err(msg) = check_name("Blue") {
        println!("顯示給使用者看：{msg}");
    }
}
