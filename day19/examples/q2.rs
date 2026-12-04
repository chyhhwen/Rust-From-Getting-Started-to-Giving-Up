//! Day 19 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// 'a 表示：一個 Highlight 不能比它的 text 指向的那段文字活得更久。
#[derive(Debug)]
struct Highlight<'a> {
    text: &'a str,
}

/// 只有一個參照參數：編譯器自動推斷回傳值借自 diary。
/// '_ 的意思是「這裡有一個生命週期，請編譯器推斷」，提醒讀程式的人：回傳值是借來的。
fn first_sentence(diary: &str) -> Highlight<'_> {
    let text = diary.split('。').next().unwrap_or("");
    Highlight { text }
}

fn main() {
    let diary = String::from("今天摸了 12 次。玩雷射光 340 秒。晚上睡在紙箱裡。");
    let h = first_sentence(&diary);
    println!("{h:?}");
    println!("重點：{}", h.text);

    // 這段編譯不會過：
    // let h;
    // {
    //     let diary = String::from("今天摸了 12 次。");
    //     h = first_sentence(&diary);
    // } // ← diary 在這裡被釋放，h.text 就指到不存在的文字了
    // println!("{h:?}");
    // 錯誤：error[E0597]: `diary` does not live long enough
    //
    // 如果 Highlight 需要比原文活得更久，就讓它自己擁有文字：struct Highlight { text: String }。
    // 拿不定主意時，struct 裡放「擁有的」資料（String、Vec）通常比較省事。
}
