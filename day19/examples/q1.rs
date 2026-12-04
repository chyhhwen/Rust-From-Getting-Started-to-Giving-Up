//! Day 19 題 1 參考解答
//!
//! 執行：cargo run --example q1

/// <'a> 宣告一個生命週期參數，意思是：
/// 「回傳的參照，至少在 a 和 b 都還活著的時候是有效的。」
/// 換句話說，回傳值能用多久，以 a、b 裡比較短命的那個為準。
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.chars().count() >= b.chars().count() { a } else { b }
}

// 拿掉 'a 會得到：
//   error[E0106]: missing lifetime specifier
//   help: this function's return type contains a borrowed value,
//         but the signature does not say whether it is borrowed from `a` or `b`
// 編譯器只看簽名、不看函式內容，它不知道回傳的參照是借自 a 還是 b，所以要你寫清楚。

fn main() {
    println!("{}", longer("毛球", "橘子貓"));

    let name = String::from("黑糖");
    {
        let nickname = String::from("黑糖小姐");
        let l = longer(&name, &nickname);
        println!("{l}"); // OK：nickname 還活著
    }

    // 下面這段編譯不會過（打開註解試試看）：
    // let l;
    // {
    //     let nickname = String::from("黑糖小姐");
    //     l = longer(&name, &nickname);
    // } // ← nickname 在這裡被釋放
    // println!("{l}"); // l 可能指著 nickname，而 nickname 已經不在了
    // 錯誤：error[E0597]: `nickname` does not live long enough
}
