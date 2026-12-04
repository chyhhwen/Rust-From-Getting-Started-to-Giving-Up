//! Day 12 題 3 參考解答
//!
//! 執行：cargo run --example q3

/// 原本的寫法：三層 if let 巢狀，越寫越往右
fn parse_pair_nested(arg: &str) -> Option<(String, u64)> {
    if let Some((key, value)) = arg.split_once('=') {
        if let Ok(n) = value.parse::<u64>() {
            if let Some(first) = key.chars().next() {
                if first.is_ascii_lowercase() {
                    return Some((key.to_string(), n));
                }
            }
        }
    }
    None
}

/// 改寫成 let ... else：每一關「過不了就離開」，通過的值直接留在外層繼續用
fn parse_pair(arg: &str) -> Option<(String, u64)> {
    let Some((key, value)) = arg.split_once('=') else {
        return None; // 沒有 =
    };
    let Ok(n) = value.parse::<u64>() else {
        return None; // = 後面不是數字
    };
    let Some(first) = key.chars().next() else {
        return None; // = 前面是空的
    };
    if !first.is_ascii_lowercase() {
        return None; // 欄位名稱要小寫英文開頭
    }
    Some((key.to_string(), n)) // 主線：一路讀下來就是正常流程
}

fn main() {
    for arg in ["pets=3", "toy_laser_sec=40", "pets", "pets=abc", "=3", "Pets=3"] {
        println!("{arg:>16} → {:?}", parse_pair(arg));
        assert_eq!(parse_pair(arg), parse_pair_nested(arg));
    }
    // 比較：let ... else 的版本，每個錯誤情況緊跟在它的檢查旁邊，
    // 新增一個檢查只要多寫一段，不用把整塊程式再往右推一層。
}
