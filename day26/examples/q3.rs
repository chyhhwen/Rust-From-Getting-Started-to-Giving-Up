//! Day 26 題 3 參考解答
//!
//! 執行測試：cargo test --example q3
//! 看那個會失敗的測試：cargo test --example q3 -- --ignored

fn valid_day(day: &str) -> bool {
    let b = day.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

/// 如果真的需要「日曆上存在的日期」，可以另外寫一個比較嚴格的版本
fn valid_date(day: &str) -> bool {
    if !valid_day(day) {
        return false;
    }
    // 前面已經確定格式是 YYYY-MM-DD 而且都是數字，這裡的 unwrap 不會失敗
    let year: u32 = day[0..4].parse().unwrap();
    let month: u32 = day[5..7].parse().unwrap();
    let date: u32 = day[8..10].parse().unwrap();
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false, // 0 月、13 月……
    };
    (1..=days_in_month).contains(&date)
}

fn main() {
    println!("這一題要用 cargo test --example q3 執行測試。");
    println!("2026-13-45 → valid_day：{}，valid_date：{}", valid_day("2026-13-45"), valid_date("2026-13-45"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 揭露問題的測試：它會失敗，因為 valid_day 只檢查格式。
    /// 加上 #[ignore]，平常 cargo test 會略過它；用 cargo test -- --ignored 才會執行。
    #[test]
    #[ignore = "valid_day 只檢查格式，這個測試會失敗；留著記錄這個已知的行為"]
    fn rejects_impossible_date() {
        assert!(!valid_day("2026-13-45"), "13 月 45 日不該是合法的日期");
    }

    /// 把「目前的行為」寫成測試：以後有人改了 valid_day，這個測試會提醒大家行為變了
    #[test]
    fn valid_day_only_checks_format() {
        assert!(valid_day("2026-13-45"));
        assert!(valid_day("0000-00-00"));
    }

    #[test]
    fn valid_date_checks_the_calendar() {
        assert!(valid_date("2026-12-04"));
        assert!(!valid_date("2026-13-45"));
        assert!(!valid_date("2026-02-29")); // 2026 不是閏年
        assert!(valid_date("2028-02-29")); // 2028 是閏年
        assert!(!valid_date("2100-02-29")); // 整百年不是閏年
        assert!(valid_date("2000-02-29")); // 但 400 的倍數是
        assert!(!valid_date("2026-04-31"));
        assert!(!valid_date("2026-00-10"));
    }
}

// 要不要修 Yarncat 的 valid_day？我的判斷是：不用。
// 日期在 diary_add 裡只拿來當 BTreeMap 的 key、用來排序和剪掉最舊的一天。
// 它真正要防的是「格式亂掉」：例如 "2026/12/4" 會排錯位置、"../../x" 這種奇怪字串混進檔案。
// "2026-13-45" 排序仍然正確，也不會造成任何安全問題；日期是前端用 JavaScript 的 Date 產生的，
// 正常使用也不會出現。為了它加上一套月份、閏年的判斷，只會多出更多需要測試的程式碼。
// 檢查要跟著「壞資料會造成什麼實際問題」走，而不是越嚴格越好。
