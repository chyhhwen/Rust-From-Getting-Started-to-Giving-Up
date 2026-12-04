//! Day 23 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::sync::Mutex;

#[derive(Debug, Clone)]
struct Settings {
    coat: String,
}

struct Store {
    settings: Mutex<Settings>,
}

impl Store {
    /// 讀目前的毛色（會拿一次鎖）
    fn coat(&self) -> String {
        self.settings.lock().unwrap().coat.clone()
    }

    /// 跟 Yarncat 的 update_settings 一樣的形狀
    fn update(&self, change: impl FnOnce(&mut Settings)) {
        let snapshot = {
            let mut s = self.settings.lock().unwrap(); // 上鎖
            change(&mut s); // 修改
            s.clone() // 複製一份快照，當成這個區塊的值
        }; // ← s（鑰匙）在這裡離開作用域，鎖就打開了

        // 以下都在鎖外面做：
        println!("已存檔：{snapshot:?}"); // 真正的程式在這裡寫檔，可能要好幾毫秒，不該讓別人等
        println!("通知視窗：現在的毛色是 {}", self.coat()); // 這裡會再拿一次鎖

        // 如果把這兩行搬進上面的大括號（鎖還沒放掉），self.coat() 要拿的是同一把鎖：
        // 自己等自己，程式就卡死了（題 2 的死結）。
        // 真實程式的「通知」常常會呼叫別人的回呼函式，你不知道它裡面會不會又來讀設定，
        // 所以規則很簡單：拿著鎖的時候，不要呼叫任何你控制不了的東西。
    }
}

fn main() {
    let store = Store { settings: Mutex::new(Settings { coat: String::from("gray") }) };
    store.update(|s| s.coat = String::from("orange"));
    store.update(|s| s.coat.push_str("（虎斑）"));
}
