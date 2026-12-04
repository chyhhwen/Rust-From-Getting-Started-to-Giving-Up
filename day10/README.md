# Day 10｜struct 與 impl

[← Day 9](../day09/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 11 →](../day11/README.md)

> 第二週：用型別說話　·　預計 1 小時

## 今天的目標

- 用 `struct` 把相關的資料組成一個有名字的型別。
- 用 `impl` 幫型別加上方法，分清楚 `&self`、`&mut self`、`self`。
- 會寫 `Cat::new(...)` 這種建構子，讀懂 Yarncat 的 `Placer`。

## 生活小故事：毛球的健康手冊

第一次帶毛球打預防針時，動物醫院發給小明一本健康手冊。內頁印好了固定欄位：名字、生日、毛色、體重、疫苗紀錄。每一欄該填什麼都規定好了，不會有人在「體重」那欄寫上「很可愛」；少填一欄，櫃台也不收。

手冊封底印著幾條使用說明。「查看」：任何人都可以翻開看，但不能在上面寫字。「更新體重」：只有拿著筆的獸醫或護理師可以寫，而且是寫在毛球自己那本上。「申請新手冊」：櫃台會給你一本新的，除了名字，其他欄位先填好預設值，例如「年齡：1 歲」。

小明覺得這本手冊最貼心的地方，是「資料」和「怎麼使用這些資料」放在一起。不用另外去找說明書，翻到封底就知道能對它做哪些事、誰可以做。

有一次護理師量完體重，順手把手冊遞給隔壁櫃台：「借你看一下格式。」對方只能看，不能拿筆改。手冊回到護理師手上，她才在體重欄寫下新的數字。

| 故事裡 | Rust 裡 |
| --- | --- |
| 印好固定欄位的手冊 | `struct`：欄位都定好的資料型別 |
| 少填一欄，櫃台不收 | 建立 struct 時每個欄位都要給值 |
| 封底的使用說明 | `impl` 區塊：附在型別上的方法 |
| 「查看」：只能看，不能寫 | `&self` 方法 |
| 「更新體重」：拿筆的人才能改 | `&mut self` 方法 |
| 「申請新手冊」：櫃台發新的 | 關聯函式 `Cat::new(...)`：沒有 `self`，常當建構子 |

## 原理

### 1. 定義與建立 struct

```rust
struct Cat {
    name: String,
    age: u8,
    coat: String,
}

let c = Cat {
    name: String::from("毛球"),
    age: 1,
    coat: String::from("灰色"),
};
println!("{} {} 歲", c.name, c.age);   // 用 . 取欄位
```

- 型別名稱用大寫開頭（`Cat`），欄位名稱用小寫加底線。
- 建立時**每個欄位都要給值**，順序可以跟定義不同。
- 要修改欄位，整個變數要是 `mut`：`let mut c = ...; c.age = 2;`。Rust 沒有「只有某個欄位可變」這種設定。

### 2. 兩個好用的簡寫

```rust
let name = String::from("橘子");
let age = 3;
let coat = String::from("橘色");
let a = Cat { name, age, coat };              // 欄位名和變數同名：直接寫名字

let b = Cat { name: String::from("黑糖"), ..a }; // 其他欄位都照抄 a
```

第二種叫「結構更新語法」，`..a` 會把 `a` 剩下的欄位搬過來（`String` 欄位會被移動，`a` 之後就不能整個拿來用了）。

### 3. 印出 struct：`#[derive(Debug)]`

```rust
#[derive(Debug)]
struct Cat { name: String, age: u8, coat: String }

println!("{c:?}");   // Cat { name: "毛球", age: 1, coat: "灰色" }
println!("{c:#?}");  // 每個欄位一行，欄位多時比較好讀
```

自己定義的 struct，Rust 不知道該怎麼印。在上面加 `#[derive(Debug)]`，編譯器就會自動幫你產生「除錯用的印法」。第 18 天會詳細講 `derive`。

### 4. `impl`：幫型別加上方法

```rust
impl Cat {
    fn new(name: &str) -> Cat {           // 沒有 self：關聯函式
        Cat { name: name.to_string(), age: 1, coat: String::from("灰色") }
    }

    fn describe(&self) -> String {        // &self：只讀
        format!("{}（{} 歲，{}）", self.name, self.age, self.coat)
    }

    fn birthday(&mut self) {              // &mut self：會修改自己
        self.age += 1;
    }

    fn into_name(self) -> String {        // self：拿走整隻貓（用完這隻貓就不能再用了）
        self.name
    }
}

let mut c = Cat::new("毛球");   // 關聯函式用 型別::名字 呼叫
c.birthday();                   // 方法用 . 呼叫
println!("{}", c.describe());   // 毛球（2 歲，灰色）
```

方法的第一個參數決定「這個方法要對資料做什麼」：

| 第一個參數 | 意思 | 呼叫後原本的變數 |
| --- | --- | --- |
| `&self` | 借來看 | 還能用 |
| `&mut self` | 借來改（變數要是 `mut`） | 還能用，內容可能變了 |
| `self` | 拿走 | 不能再用 |
| 沒有 `self` | 關聯函式，不需要現成的值 | — |

在 `impl` 裡面，`Self` 是「這個型別」的簡寫，所以 `fn new(name: &str) -> Self` 跟 `-> Cat` 一樣。

### 5. 為什麼要把方法和資料放在一起？

規則跟著資料走：「年齡只能透過 `birthday` 加一」寫在 `Cat` 身上，用的人不必記住規則，也比較不會改錯。再配合第 13 天的「欄位私有」，外面的人甚至只能透過方法改資料，規則就一定會被遵守。

### 6. 另外兩種 struct

```rust
struct Point(i32, i32);   // tuple struct：欄位沒有名字，用 .0、.1 取
struct Marker;            // unit struct：沒有任何欄位
```

tuple struct 跟第 4 天的 `type` 別名不同：`struct Point(i32, i32)` 是全新的型別，不能拿普通的 `(i32, i32)` 冒充它。

## 對照 Yarncat

`main.rs` 第 247–273 行的 `Placer` 是一個小小的「擺放員」：

```rust
struct Placer {
    want: Option<Rect>,   // 該擺在哪（還不知道時是 None）
    retries: u8,          // 同一個位置已經補擺幾次
}

impl Placer {
    fn check(&mut self, win: &WebviewWindow) {
        let Ok(Some(want)) = strip_rect(win) else {
            return;
        };
        if actual_rect(win) == Some(want) {
            self.want = Some(want);
            self.retries = 0;
            return;
        }
        if self.want == Some(want) {
            if self.retries >= PLACE_RETRIES {
                return;
            }
            self.retries += 1;
        } else {
            self.want = Some(want);
            self.retries = 1;
        }
        let _ = apply_rect(win, want);
    }
}
```

換螢幕、改縮放比例、搬工作列之後，長條要跟著重擺，但這些變化不一定有事件可以聽，所以 `watch_cursor` 每秒呼叫一次 `check`，比對「該在的位置」和「實際位置」。如果作業系統不配合（例如某些全螢幕程式擋著），`check` 最多補擺 `PLACE_RETRIES`（3）次就放棄，不會每秒都在搬視窗。狀態（`want`、`retries`）和規則（`check`）放在一起，讀起來就是一個完整的小角色。`check` 要修改 `retries`，所以是 `&mut self`。

`watch_cursor` 第 291 行建立它：`let mut placer = Placer { want: None, retries: 0 };`。

`DlcFile`（第 145 行）則是純資料的 struct，沒有任何方法：

```rust
#[derive(Serialize)]
struct DlcFile {
    file: String,
    code: Option<String>,
    error: Option<String>,
}
```

`#[derive(Serialize)]` 讓它能直接轉成 JSON 傳給前端。第 184 行建立它時用了欄位簡寫：`DlcFile { file, code: None, error: Some(error) }`，其中 `file` 就是 `file: file` 的簡寫。

`link.rs` 的 `Link::new(...)`（第 141 行）則是典型的關聯函式：沒有 `self`，用 `Link::new` 呼叫，回傳一個新建好的 `Link`。

## 常見錯誤

### 少給一個欄位

```text
error[E0063]: missing field `coat` in initializer of `Cat`
 --> src/main.rs:8:13
  |
8 |     let c = Cat { name: String::from("毛球"), age: 1 };
  |             ^^^ missing `coat`
```

### 欄位或方法名稱寫錯

```text
error[E0560]: struct `Cat` has no field named `weight`
  --> src/main.rs:13:53
   |
13 |     let c = Cat { name: String::from("毛球"), age: 1, weight: 4 };
   |                                                       ^^^^^^ `Cat` does not have this field

error[E0599]: no method named `meow` found for struct `Cat` in the current scope
  --> src/main.rs:14:7
   |
 1 | struct Cat {
   | ---------- method `meow` not found for this struct
...
14 |     c.meow();
   |       ^^^^ method not found in `Cat`
```

### 用不可變的變數呼叫 `&mut self` 方法

```text
error[E0596]: cannot borrow `c` as mutable, as it is not declared as mutable
  --> src/main.rs:13:5
   |
13 |     c.birthday();
   |     ^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
12 |     let mut c = Cat { age: 1 };
   |         +++
```

`birthday` 要 `&mut self`，所以 `c` 必須宣告成 `let mut c`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：定義 `Cat` 和 `new`

定義 `struct Cat { name: String, age: u8, coat: String }`，寫 `fn new(name: &str) -> Cat`，預設 1 歲、灰色。

參考解答的輸出：

```text
Cat { name: "毛球", age: 1, coat: "灰色" }
Cat {
    name: "毛球",
    age: 1,
    coat: "灰色",
}
名字：毛球，1 歲，灰色
Cat { name: "橘子", age: 3, coat: "橘色" }
```

### 題 2：`birthday` 和 `describe`

幫 `Cat` 加 `fn birthday(&mut self)` 和 `fn describe(&self) -> String`。

參考解答的輸出：

```text
毛球（1 歲，灰色）
過完生日：毛球（2 歲，灰色）
```

### 題 3（挑戰）：模擬 `Placer`

照抄 `Placer` 的邏輯，但把 `WebviewWindow` 換成你自己的 `struct FakeWindow`，模擬「系統連續三次不肯配合」的情況，確認第四次不再搬。練習檔已經寫好 `FakeWindow` 和 `main`，你只要寫 `Placer::check`，規則寫在練習檔的註解裡。

參考解答的輸出：

```text
第 1 秒：補擺（第 1 次）
第 2 秒：補擺（第 2 次）
第 3 秒：補擺（第 3 次）
第 4 秒：放棄：已經補擺 3 次，先不搬了
第 5 秒：放棄：已經補擺 3 次，先不搬了
系統不配合的這 5 秒，一共搬了 3 次
第 6 秒：補擺（第 1 次）
第 7 秒：位置正確
第 8 秒：位置正確
最後位置：(1920, 930, 2560, 150)，總共搬了 4 次
```

想一想：為什麼練習檔的 `check` 要 `&mut FakeWindow`，Yarncat 的卻只要 `&WebviewWindow`？（答案寫在參考解答的註解裡。）

## 小結

- `struct` 把相關資料組成有名字的型別，建立時每個欄位都要給值。
- `impl` 裡的方法用第一個參數表明意圖：`&self` 讀、`&mut self` 改、`self` 拿走；沒有 `self` 的是關聯函式。
- 把狀態和規則放在一起（像 `Placer`），程式就會像一個個分工清楚的小角色。

## 延伸閱讀

- 《Rust 程式設計語言》[5.1 定義與實例化結構體](https://rust-lang.tw/book-tw/ch05-01-defining-structs.html)、[5.3 方法語法](https://rust-lang.tw/book-tw/ch05-03-method-syntax.html)
- [Rust by Example：Structures](https://doc.rust-lang.org/rust-by-example/custom_types/structs.html)
