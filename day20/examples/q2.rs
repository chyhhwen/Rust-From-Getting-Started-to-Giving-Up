//! Day 20 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// impl Fn(i32) -> i32：任何「收一個 i32、回傳 i32，而且可以重複呼叫」的東西。
/// 因為要呼叫兩次，所以不能是 FnOnce；只是讀，所以用 Fn 就夠。
fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    println!("加一兩次：{}", apply_twice(|x| x + 1, 10));
    println!("乘三兩次：{}", apply_twice(|x| x * 3, 10));

    let offset = 5;
    println!("加 offset 兩次：{}", apply_twice(|x| x + offset, 10));

    // 一般的函式名稱也可以當成「Fn」傳進去，因為函式本身就實作了 Fn。
    println!("一般函式也可以傳：{}", apply_twice(double, 10));

    // 如果閉包會修改捕捉的變數（FnMut），就不能傳給要求 Fn 的 apply_twice：
    //   let mut calls = 0;
    //   apply_twice(|x| { calls += 1; x + 1 }, 10);
    //   error[E0594]: cannot assign to `calls`, as it is a captured variable in a `Fn` closure
}
