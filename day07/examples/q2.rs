//! Day 7 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// 參數型別是 String：呼叫的人把所有權交進來，函式結束時 s 就被釋放（drop）。
fn take(s: String) {
    println!("take 拿走了 {s}");
} // ← s 在這裡離開作用域，字串的記憶體被釋放

/// 參數型別是 &String：只是借來看，函式結束時歸還，原本的主人不受影響。
fn peek(s: &String) {
    println!("peek 看了一眼 {s}");
}

fn main() {
    let name = String::from("毛球");

    peek(&name); // & 表示「借出去」
    println!("peek 之後 name 還在：{name}");

    take(name); // 沒有 &：把 name 整個交出去
    // println!("take 之後：{name}");
    // ↑ 打開這行會得到 error[E0382]: borrow of moved value: `name`
    //   編譯器還會建議：「如果函式不需要擁有這個值，考慮把參數改成借用」
    println!("take 之後 name 就不能再用了（值已經被移走並釋放）");
}
