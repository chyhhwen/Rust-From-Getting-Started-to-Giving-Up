//! Day 17 題 2 參考解答
//!
//! 執行：cargo run --example q2

#[derive(Debug)]
struct Pair<T> {
    a: T,
    b: T,
}

// impl<T>：先宣告「這裡有一個型別參數 T」，再說「替 Pair<T> 寫方法」。
impl<T> Pair<T> {
    /// 拿走 self（不是借用），所以可以把 a、b 直接搬進新的 Pair，String 也不用 clone。
    fn swap(self) -> Pair<T> {
        Pair { a: self.b, b: self.a }
    }
}

// 只有「能比大小、能印出來」的 T 才有 larger 這個方法。
impl<T: PartialOrd + std::fmt::Debug> Pair<T> {
    fn larger(&self) -> &T {
        if self.a >= self.b { &self.a } else { &self.b }
    }
}

fn main() {
    let p = Pair { a: 1, b: 2 };
    println!("{p:?} → {:?}", Pair { a: 1, b: 2 }.swap());
    println!("比較大的是 {:?}", p.larger());

    let names = Pair { a: String::from("毛球"), b: String::from("橘子") };
    println!("交換後：{:?}", names.swap());
}
