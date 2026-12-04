//! Day 20 題 2：把閉包當參數傳進函式
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 寫 fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32：把 f 套用兩次，也就是 f(f(x))。
//! main 已經寫好用不同的閉包測試。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    todo!("題 2：把 f 套用兩次")
}

fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    println!("加一兩次：{}", apply_twice(|x| x + 1, 10));
    println!("乘三兩次：{}", apply_twice(|x| x * 3, 10));

    let offset = 5;
    println!("加 offset 兩次：{}", apply_twice(|x| x + offset, 10)); // 閉包捕捉了 offset

    println!("一般函式也可以傳：{}", apply_twice(double, 10));
}
