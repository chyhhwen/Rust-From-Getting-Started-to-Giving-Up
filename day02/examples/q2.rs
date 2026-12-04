//! Day 2 題 2 參考解答
//!
//! 執行：cargo run --example q2

fn main() {
    let n = "42"; // n 是字串
    println!("遮蔽前：n 是字串 {n:?}"); // {:?} 會把字串連引號一起印出來，看得出它是文字

    // 遮蔽：用 let 再宣告一個同名的新變數。舊的 n 還在記憶體裡，只是之後再也叫不到它。
    // parse() 把文字轉成數字；要轉成哪一種數字，看左邊標的型別 i32。
    // 轉換可能失敗（例如 "abc"），unwrap() 的意思是「失敗就讓程式停下來」，第 15 天會學更好的寫法。
    let n: i32 = n.parse().unwrap();
    println!("遮蔽後：n 是數字 {n}，n + 1 = {}", n + 1);

    // 遮蔽和 mut 不一樣：mut 只能改「值」，不能換「型別」。
    // let mut m = "42";
    // m = 42;          // ← 這行會編譯失敗：expected `&str`, found integer
}
