//! Day 10 題 3 參考解答
//!
//! 執行：cargo run --example q3

/// (x, y, 寬, 高)
type Rect = (i32, i32, u32, u32);

/// 同一個目標位置最多補擺幾次
const PLACE_RETRIES: u8 = 3;

/// 假的視窗：stubborn 是 true 時，系統「不肯配合」，叫它搬它也不動。
struct FakeWindow {
    pos: Rect,
    stubborn: bool,
    moves: u32,
}

impl FakeWindow {
    fn actual_rect(&self) -> Rect {
        self.pos
    }

    fn apply_rect(&mut self, r: Rect) {
        self.moves += 1;
        if !self.stubborn {
            self.pos = r;
        }
    }
}

struct Placer {
    want: Option<Rect>,
    retries: u8,
}

impl Placer {
    // 這裡的 win 是 &mut FakeWindow，因為搬家會改到 FakeWindow 的欄位。
    // Yarncat 的 check 只要 &WebviewWindow：真正的視窗由作業系統管理，
    // 呼叫 set_position 不會改到 WebviewWindow 這個 Rust 值本身。
    fn check(&mut self, win: &mut FakeWindow, want: Rect) -> String {
        // 1. 已經在對的位置：記下來、次數歸零
        if win.actual_rect() == want {
            self.want = Some(want);
            self.retries = 0;
            return String::from("位置正確");
        }
        if self.want == Some(want) {
            // 2. 同一個目標：最多補擺 PLACE_RETRIES 次
            if self.retries >= PLACE_RETRIES {
                return format!("放棄：已經補擺 {PLACE_RETRIES} 次，先不搬了");
            }
            self.retries += 1;
        } else {
            // 3. 目標換了：重新計算次數
            self.want = Some(want);
            self.retries = 1;
        }
        // 4. 搬過去（Rect 有 Copy，want 傳進去之後這裡還能用）
        win.apply_rect(want);
        format!("補擺（第 {} 次）", self.retries)
    }
}

fn main() {
    let mut win = FakeWindow { pos: (0, 0, 800, 600), stubborn: true, moves: 0 };
    let mut placer = Placer { want: None, retries: 0 };

    let want = (0, 930, 1920, 150);
    for sec in 1..=5 {
        println!("第 {sec} 秒：{}", placer.check(&mut win, want));
    }
    println!("系統不配合的這 5 秒，一共搬了 {} 次", win.moves);

    // 系統恢復正常，使用者也換了螢幕（目標位置變了）
    win.stubborn = false;
    let want = (1920, 930, 2560, 150);
    for sec in 6..=8 {
        println!("第 {sec} 秒：{}", placer.check(&mut win, want));
    }
    println!("最後位置：{:?}，總共搬了 {} 次", win.actual_rect(), win.moves);
}
