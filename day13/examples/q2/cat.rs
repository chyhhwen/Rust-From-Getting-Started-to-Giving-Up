//! Day 13 題 2 參考解答（cat.rs）

pub struct Cat {
    pub name: String,
    age: u8,
}

impl Cat {
    pub fn new(name: &str) -> Cat {
        Cat { name: name.to_string(), age: 1 }
    }

    /// 讀取年齡（這種方法常叫 getter）
    pub fn age(&self) -> u8 {
        self.age
    }

    /// 年齡只能一年一年加，而且不會超過 u8 的上限
    pub fn birthday(&mut self) {
        self.age = self.age.saturating_add(1);
    }
}
