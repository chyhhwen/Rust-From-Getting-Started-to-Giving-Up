//! Day 15 題 2 參考解答
//!
//! 執行：cargo run --example q2

fn read_first_line(path: &str) -> Result<String, std::io::Error> {
    // ?：成功就取出值繼續；失敗就把 io::Error 原封不動地往上回傳。
    let text = std::fs::read_to_string(path)?;
    // 空檔案沒有第一行，lines().next() 會是 None，用 unwrap_or("") 當成空字串。
    Ok(text.lines().next().unwrap_or("").to_string())
}

fn main() -> Result<(), std::io::Error> {
    let path = std::env::temp_dir().join("yarncat_day15_q2.txt");
    std::fs::write(&path, "第一行：毛球醒了\n第二行：毛球又睡了\n")?;
    let path = path.to_str().expect("暫存資料夾的路徑不是 UTF-8");

    println!("第一行是：{}", read_first_line(path)?);

    match read_first_line("沒有這個檔案.txt") {
        Ok(line) => println!("怎麼可能讀到：{line}"),
        // e.kind() 是錯誤的種類（每個作業系統都一樣）；
        // 直接印 e 會得到作業系統的說明文字，會隨語言和系統不同，例如「系統找不到指定的檔案。 (os error 2)」。
        Err(e) => println!("讀不到，錯誤種類：{:?}", e.kind()),
    }
    Ok(())
}
