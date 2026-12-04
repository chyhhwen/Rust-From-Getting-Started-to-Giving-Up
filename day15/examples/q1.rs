//! Day 15 題 1 參考解答
//!
//! 執行：cargo run --example q1

fn parse_port(s: &str) -> Result<u16, String> {
    // 先解析成 u64：範圍夠大，70000 也放得下，才分得出「太大」和「不是數字」。
    let n: u64 = match s.parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("不是數字：「{s}」")), // 加上「」，空字串才看得出來
    };
    if n == 0 {
        return Err(String::from("port 不能是 0"));
    }
    if n > 65535 {
        return Err(format!("port 太大：{n}"));
    }
    Ok(n as u16) // 上面已經檢查過範圍，這裡用 as 很安全
}

/// 另一種寫法：用 map_err 把錯誤換成我們的訊息，再用 ? 往上丟（第 16、20 天會更熟悉這種寫法）
fn parse_port_short(s: &str) -> Result<u16, String> {
    let n: u64 = s.parse().map_err(|_| format!("不是數字：「{s}」"))?;
    match n {
        0 => Err(String::from("port 不能是 0")),
        1..=65535 => Ok(n as u16),
        _ => Err(format!("port 太大：{n}")),
    }
}

fn main() {
    for s in ["52525", "abc", "0", "70000", "-1", ""] {
        assert_eq!(parse_port(s), parse_port_short(s)); // 兩種寫法結果一樣
        println!("{s:?} → {:?}", parse_port(s));
    }
}
