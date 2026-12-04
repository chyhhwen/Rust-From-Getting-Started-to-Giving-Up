# Day 8｜借用與參照

[← Day 7](../day07/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 9 →](../day09/README.md)

> 第二週：用型別說話　·　預計 1 小時

## 今天的目標

- 用 `&` 把值借出去，不必交出所有權。
- 用 `&mut` 可變地借出去，讓函式能修改你的資料。
- 記住借用的兩條規則，看得懂 E0502、E0499 這兩個最常見的借用錯誤。

## 生活小故事：圖書館的參考書

週末，小明到市立圖書館查資料，想弄清楚毛球最近為什麼不愛吃飯。他在參考書區找到一本《貓的營養學》，旁邊已經有兩個人在翻同一本：一個抄筆記，一個拍照。三個人同時看同一本書完全沒問題，因為大家都只是在「讀」，書不會因為多一個人看就少一頁。

小明想在書上畫重點，館員立刻制止：「要畫線請辦借出，帶回家畫。」而且借出有一條規定：書被借走的這段期間，其他人都不能看。小明想想也合理，要是他一邊畫線、別人一邊照著抄，抄到的可能是畫到一半的內容。

館員還提醒一條鐵律：書一定要在圖書館閉館前還回來。小明開玩笑問：「如果圖書館先倒了呢？」館員笑說：「那我們一開始就不會借你。」借書證永遠不會比書活得更久。

離開前，小明看到館員準備把整排書搬到更大的新書架上。有位讀者的書籤還夾在舊書架的位置，館員請他先把書籤收走才開始搬，不然書搬走之後，那個書籤指著的就只是一個空位。

| 故事裡 | Rust 裡 |
| --- | --- |
| 很多人同時在館內翻同一本書 | 共享參照 `&T`：可以同時有很多個，都只能讀 |
| 要畫重點就得辦借出 | 可變參照 `&mut T`：要修改就得借到獨占的權利 |
| 借出期間別人不能看 | 有 `&mut` 的時候，不能同時有其他參照 |
| 借書證不會比書活得久 | 參照不能活得比它指向的值更久 |
| 搬書架前要先收走書籤 | 還有人拿著參照時，不能修改原本的資料（例如 `push`） |

## 原理

### 1. `&`：借出去，不交出所有權

昨天的 `take(name)` 會把 `name` 整個拿走。如果函式只是要「看」，就讓它借：

```rust
fn peek(s: &String) {          // 參數型別前面的 & 表示「借來的」
    println!("看一眼：{s}");
}

let name = String::from("毛球");
peek(&name);                   // 呼叫時也要寫 &，表示「借出去」
println!("{name}");            // name 還是主人，照樣能用
```

`&name` 叫做 `name` 的**參照**（reference），建立參照的動作叫**借用**（borrow）。參照就像一張寫著「書在哪個書架」的紙條：拿到紙條的人可以去看書，但書還是圖書館的。借用的人離開時，紙條丟掉就好，不會把書一起丟掉。

### 2. `&mut`：可變地借出去

```rust
fn add_cat(names: &mut Vec<String>, n: &str) {
    names.push(n.to_string());   // 透過可變參照修改呼叫者的清單
}

let mut names = Vec::new();      // 變數本身要是 mut，才能可變地借出去
add_cat(&mut names, "毛球");
println!("{names:?}");           // ["毛球"]
```

三個地方都要寫 `mut`：變數宣告、參數型別、呼叫時。看起來囉唆，但讀程式的人一眼就知道「這個函式會改我的資料」。

### 3. 借用的兩條規則

1. 同一時間，**要嘛**有任意多個 `&T`，**要嘛**只有一個 `&mut T`，不能兩者同時存在。
2. 參照一定要指向有效的值：參照不能活得比它指向的值更久。

第一條就是圖書館的規矩：大家同時讀沒問題；有人要改，就得獨占。這條規則在編譯時就排除了「一邊讀、一邊被別人改」的情況，多執行緒程式最難抓的「資料競爭」（data race）也因此不會發生。

### 4. 借用在「最後一次使用」就結束

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];
println!("{first}");   // first 最後一次被使用，借用到這裡結束
v.push(4);             // OK：已經沒有人借著 v 了
```

編譯器看的是參照**最後一次被使用**的位置，而不是大括號的結尾。所以遇到借用衝突時，常常只要調整一下順序，先把參照用完再修改就好。

### 5. 為什麼不能「拿著參照又修改」？

```rust
let mut v = vec![String::from("毛球")];
let first = &v[0];
v.push(String::from("橘子"));   // ← 編譯錯誤
println!("{first}");
```

`Vec` 會預先留一些空位（容量，capacity）。空位用完時，`push` 會向電腦要一塊更大的記憶體，把所有元素搬過去，再把舊的那塊還回去。這時 `first` 如果還指著舊位置，就變成指向已釋放記憶體的「懸空參照」。在 C／C++ 裡這是很常見、也很難查的 bug；在 Rust 裡，它根本編譯不過。

### 6. 方法呼叫會自動借用

```rust
let name = String::from("毛球");
let n = name.len();   // 其實是 String::len(&name)，自動幫你借用
```

呼叫方法時，Rust 會依照方法需要 `&self` 還是 `&mut self`，自動幫你加上 `&` 或 `&mut`。第 10 天寫自己的方法時會再看到。

## 對照 Yarncat

```rust
fn apply_rect(win: &WebviewWindow, r: Rect) -> tauri::Result<()> {   // 第 232 行
    win.set_position(PhysicalPosition::new(r.0, r.1))?;
    win.set_size(PhysicalSize::new(r.2, r.3))?;
    Ok(())
}

impl Placer {
    fn check(&mut self, win: &WebviewWindow) {   // 第 253 行
        // ……
        self.retries += 1;
        // ……
    }
}
```

- `apply_rect` 只需要「用」視窗、呼叫它的方法，不需要擁有它，所以參數是 `&WebviewWindow`。呼叫完，視窗還是呼叫者的，可以繼續用。
- `r: Rect` 沒有 `&`，因為 `Rect` 是四個整數，有 `Copy`，直接複製一份比借用還省事。
- `Placer::check` 要修改自己的 `want`、`retries`，所以第一個參數是 `&mut self`；視窗只要看，所以是 `&WebviewWindow`。

在 `watch_cursor` 裡，同一個視窗 `win` 被借給很多函式：`placer.check(&win)`、`actual_rect(&win)`、`cursor_in_strip(&win, ...)`。大家都只是共享借用，可以一個接一個借，不需要把視窗複製好幾份。

## 常見錯誤

### 拿著共享參照又要修改

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(String::from("橘子"));
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

三個標記說明了整件事：第 3 行共享借用、第 4 行要可變借用、第 5 行還在用第 3 行借到的東西。修法：把第 5 行移到第 4 行之前，或把 `first` 改成 `v[0].clone()`。

### 同時有兩個可變參照

```text
error[E0499]: cannot borrow `names` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut names;
  |             ---------- first mutable borrow occurs here
4 |     let b = &mut names;
  |             ^^^^^^^^^^ second mutable borrow occurs here
5 |     a.push(String::from("橘子"));
  |     - first borrow later used here
```

可變參照同一時間只能有一個。

### 變數沒有 `mut` 卻要可變地借出去

```text
error[E0596]: cannot borrow `names` as mutable, as it is not declared as mutable
 --> src/main.rs:7:13
  |
7 |     add_cat(&mut names, "毛球");
  |             ^^^^^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
6 |     let mut names = Vec::new();
  |         +++
```

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：借來算總長度

寫 `fn total_len(names: &Vec<String>) -> usize` 算出所有名字的總長度，呼叫後確認 `names` 還能用。

提示：用 `for n in names` 走過清單，把每個 `n.len()` 加起來。

參考解答的輸出：

```text
總長度：18 個位元組
呼叫完 names 還能用：["毛球", "橘子", "黑糖"]
```

三個兩字的名字，為什麼是 18？明天就會知道。

### 題 2：把新名字加進清單

寫 `fn add_cat(names: &mut Vec<String>, n: &str)`，把新名字推進清單。

參考解答的輸出：

```text
一開始：[]
加完之後：["毛球", "橘子"]
一共 2 隻
```

### 題 3（挑戰）：拿著參照又 `push`

寫出 `let first = &v[0]; v.push(x); println!("{first}");`，讀懂錯誤，並解釋為什麼 `push` 可能讓 `first` 指到無效記憶體。

提示：在 `push` 前後印出 `v.capacity()`（目前預留了幾格）。

參考解答的輸出：

```text
push 前：長度 1，容量 1
push 後：長度 2，容量 4
修法一：第一隻是 毛球
修法一：清單是 ["毛球", "橘子"]
修法二：第一隻是 毛球，清單是 ["毛球", "橘子"]
```

容量從 1 變成 4，代表 `Vec` 換了一塊更大的記憶體，舊的那塊已經還回去了。

## 小結

- `&` 借出去讀、`&mut` 借出去改，借用不會交出所有權。
- 規則：同一時間要嘛很多個 `&`，要嘛只有一個 `&mut`；參照不能比值活得久。
- 借用在最後一次使用時結束，遇到借用衝突，先試著調整順序。
- 這些規則在編譯時就排除了懸空參照和資料競爭。

## 延伸閱讀

- 《Rust 程式設計語言》[4.2 參考與借用](https://rust-lang.tw/book-tw/ch04-02-references-and-borrowing.html)
- [Rust by Example：Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html)
