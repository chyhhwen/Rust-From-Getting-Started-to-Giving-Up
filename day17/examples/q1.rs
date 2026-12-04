//! Day 17 題 1 參考解答
//!
//! 執行：cargo run --example q1

/// T 是「還沒決定的型別」。冒號後面規定 T 必須會兩件事：
///   PartialOrd：能用 > 比大小
///   Copy：能直接複製，才能把 xs[0] 拿出來放進 m（不然只能借用）
fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T {
    let mut m = xs[0];
    for &x in xs {
        // &x：xs 裡的元素是借來的 &T，這個模式把它解開成 T（因為 T 是 Copy，可以直接複製）
        if x > m {
            m = x;
        }
    }
    m
}

/// 加碼：不要求 Copy 的版本，回傳參照就好，String 這種不能 Copy 的型別也能用
fn largest_ref<T: PartialOrd>(xs: &[T]) -> &T {
    let mut m = &xs[0];
    for x in xs {
        if x > m {
            m = x;
        }
    }
    m
}

fn main() {
    // 同一個 largest，編譯器會分別產生 i32、f64、char 三個版本（單態化）。
    println!("最大的整數：{}", largest(&[3, 7, 2, 5]));
    println!("最大的浮點數：{}", largest(&[1.5, 0.3, 2.25]));
    println!("最大的字元：{}", largest(&['毛', '球', '貓']));

    let names = vec![String::from("毛球"), String::from("橘子"), String::from("黑糖")];
    println!("字典順序最後的名字：{}", largest_ref(&names));
}
