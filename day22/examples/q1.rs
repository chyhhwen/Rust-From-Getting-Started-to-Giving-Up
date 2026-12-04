//! Day 22 題 1 參考解答
//!
//! 執行：cargo run --example q1

use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("毛球")); // 字串放在堆積上，計數 = 1
    println!("建立之後：{}", Rc::strong_count(&a));

    let b = Rc::clone(&a); // 不是複製字串，只是計數 +1；a 和 b 指著同一份字串
    println!("clone 一次：{}", Rc::strong_count(&a));

    {
        let c = Rc::clone(&a); // 計數 +1
        println!("clone 兩次：{}（c 也看得到 {c}）", Rc::strong_count(&a));
    } // c 在這裡離開作用域：計數 -1

    println!("c 離開之後：{}", Rc::strong_count(&a));
    println!("a 和 b 指著同一份資料嗎？{}", Rc::ptr_eq(&a, &b));

    drop(b); // 也可以手動提早丟掉
    println!("丟掉 b 之後：{}", Rc::strong_count(&a));
} // a 離開：計數變成 0，字串才真正被釋放
