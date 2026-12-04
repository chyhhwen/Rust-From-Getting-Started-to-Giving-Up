//! Day 6 題 3 參考解答
//!
//! 執行：cargo run --example q3

fn main() {
    let moves = vec![
        (10.0, 20.0),
        (10.0, 20.0),
        (11.0, 20.0),
        (11.0, 20.0),
        (11.0, 20.0),
        (15.5, 22.0),
        (10.0, 20.0),
    ];

    // 跟 Yarncat 第 289 行一樣用 NaN 當「還沒有上一筆」。
    // NaN 跟任何數字（包括它自己）比較都是不相等，所以第一筆一定會通過。
    let mut last = (f64::NAN, f64::NAN);
    let mut skipped = 0;

    for (x, y) in moves {
        if (x, y) == last {
            skipped += 1;
            continue; // 跟上一筆一樣：這一輪剩下的都不做，直接換下一筆
        }
        last = (x, y);
        println!("通知前端：({x:.1}, {y:.1})"); // {:.1} 表示印到小數點後 1 位
    }

    println!("跳過了 {skipped} 筆重複的座標");
}
