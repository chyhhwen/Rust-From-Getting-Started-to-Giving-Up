//! cat 模組：Cat 的 name 是公開欄位，age 是私有欄位

// 還沒寫完時，有些欄位用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(dead_code)]

pub struct Cat {
    pub name: String, // 有 pub：模組外面可以直接讀寫
    age: u8,          // 沒有 pub：只有 cat 模組裡面的程式碼能碰
}

impl Cat {
    pub fn new(name: &str) -> Cat {
        Cat { name: name.to_string(), age: 1 }
    }

    /// 讓外面可以「讀」年齡，但不能直接改
    pub fn age(&self) -> u8 {
        todo!("題 2：回傳 age")
    }

    /// 年齡只能一年一年加
    pub fn birthday(&mut self) {
        todo!("題 2：age 加 1")
    }
}
