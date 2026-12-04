//! Day 15 題 2：只用 ? 讀出檔案的第一行
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 寫 fn read_first_line(path: &str) -> Result<String, std::io::Error>，全程只用 ?，不用 match。
//! 提示：std::fs::read_to_string(path)? 讀出整個檔案；text.lines().next() 拿到第一行（Option）。
//! main 已經寫好：先在暫存資料夾寫一個測試檔，再讀它；最後故意讀一個不存在的檔案。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn read_first_line(path: &str) -> Result<String, std::io::Error> {
    todo!("題 2：只用 ? 讀出第一行")
}

// main 也可以回傳 Result：裡面就能用 ?，出錯時程式會印出錯誤並以失敗狀態結束。
fn main() -> Result<(), std::io::Error> {
    let path = std::env::temp_dir().join("yarncat_day15_q2.txt");
    std::fs::write(&path, "第一行：毛球醒了\n第二行：毛球又睡了\n")?;
    let path = path.to_str().expect("暫存資料夾的路徑不是 UTF-8");

    println!("第一行是：{}", read_first_line(path)?);

    match read_first_line("沒有這個檔案.txt") {
        Ok(line) => println!("怎麼可能讀到：{line}"),
        Err(e) => println!("讀不到，錯誤種類：{:?}", e.kind()),
    }
    Ok(())
}
