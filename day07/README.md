# Day 7｜所有權（本週核心）

[← Day 6](../day06/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 8 →](../day08/README.md)

> 第一週：打地基　·　預計 1 小時（今天的觀念最重要，多花點時間也值得）

## 今天的目標

- 背得出所有權的三條規則，知道值什麼時候會被釋放。
- 分清楚「移動」（move）、「複製」（Copy）和「明確複製」（clone）。
- 看懂 `move` 閉包為什麼能安全地把資料交給另一個執行緒。

## 生活小故事：送出去的腳踏車

小明換了新的通勤腳踏車，決定把舊的那台送給同事阿傑。交車那天，他把車鑰匙也一起交了出去。隔天早上他習慣性地走到車棚，才想起來：車已經是阿傑的了，鑰匙不在自己身上，他不能再騎它。這不是誰小氣，而是一台車同一時間只能有一個主人，不然兩個人同一天早上都想騎走它，一定會吵起來。

如果只是「借」阿傑騎一個週末，事情就不一樣了：車還是小明的，阿傑騎完要還，小明之後照樣能騎。（這是明天的主題。）

鄰居小美聽說了，也想要一台一模一樣的車。同一台車沒辦法變成兩台，小明只好去車行再買一台同款送她。花了錢、花了時間，但兩台車從此各騎各的，互不相干。

另一方面，小明把毛球的獸醫電話抄給小美，抄完之後他手機裡的號碼還在。電話號碼又小又簡單，抄一份幾乎不花成本，所以大家都直接複製，沒有人會說「號碼送你了，所以我不能再打」。

年底阿傑調職去高雄，把那台腳踏車一起帶上火車。從此車跟著他在另一個城市生活，就算小明公司的車棚拆了，也不影響阿傑騎車。至於主人搬走後沒人要的車，管理員會統一清走回收，車棚永遠不會被廢棄的車塞滿。

| 故事裡 | Rust 裡 |
| --- | --- |
| 一台車同一時間只有一個主人 | 每個值同一時間只有一個擁有者 |
| 連鑰匙一起送出去，自己就不能再騎 | 移動（move）：賦值或傳參數之後，舊變數不能再用 |
| 只是借騎，車還是自己的 | 借用 `&`（明天的主題） |
| 再買一台一模一樣的 | `.clone()`：明確複製，成本看得見 |
| 抄電話號碼，自己的還在 | `Copy` 型別：整數、`bool` 這類小東西會自動複製 |
| 阿傑把車帶去另一個城市 | `move` 閉包：把值交給新的執行緒 |
| 主人走了，管理員統一回收 | 擁有者離開作用域，值自動被釋放（drop） |

## 原理

### 1. 為什麼需要所有權？

程式執行時要向電腦借記憶體來放資料，用完必須還回去：

- 忘了還，記憶體越用越少（記憶體洩漏）。
- 還了兩次，或還了之後又去用，程式可能當掉、資料被竄改，甚至變成資安漏洞。

很多語言用「垃圾回收器」在背景定期清理，代價是執行時多一些負擔；C／C++ 讓程式設計師自己記得什麼時候還，代價是很容易出錯。Rust 選了第三條路：用一套**編譯器會檢查的規則**決定什麼時候還，既不需要垃圾回收器，也不會還錯。這套規則就是所有權。

### 2. 三條規則

1. 每個值都有一個**擁有者**（owner），通常就是一個變數。
2. 同一時間只能有**一個**擁有者。
3. 擁有者離開作用域（scope）時，值就被**釋放**（drop）。

```rust
{
    let name = String::from("毛球"); // name 擁有這個字串
    println!("{name}");
} // ← name 在這裡離開作用域，字串的記憶體自動被還回去
```

作用域就是變數「活著」的那個大括號範圍。走出大括號，Rust 就自動幫你收拾，不用手動釋放。

### 3. 移動：把主人換掉

```rust
let a = String::from("毛球");
let b = a;            // 值的所有權從 a 移動到 b
// println!("{a}");   // ← 編譯錯誤：a 已經沒有東西了
println!("{b}");      // OK
```

`String` 的文字放在一塊叫「堆積」（heap）的記憶體裡，變數本身只記著「文字在哪裡、多長」。`let b = a;` 只是把這張「地址卡」交給 `b`，並不會複製文字本身。如果 `a` 和 `b` 都還能用，兩個變數離開作用域時就會把同一塊記憶體還兩次。所以 Rust 規定：交出去之後，`a` 就不能再用了。

把值傳進函式也是移動：

```rust
fn take(s: String) {
    println!("拿走了 {s}");
} // s 在這裡被釋放

let name = String::from("毛球");
take(name);
// println!("{name}"); // ← 編譯錯誤：name 已經被移進 take 了
```

### 4. `Copy`：小東西直接複製

```rust
let x = 5;
let y = x;            // 整數直接複製一份
println!("{x} {y}");  // 兩個都能用
```

整數、浮點數、`bool`、`char`，以及全部由這些東西組成的 tuple 和陣列，都實作了 `Copy`。它們很小、大小固定、整個放在堆疊上，複製一份跟傳一張地址卡差不多快，所以 Rust 直接複製，舊變數照樣能用。

### 5. `clone`：明確要一份複製品

```rust
let a = String::from("毛球");
let b = a.clone();    // 在堆積上再做一份完整的文字
println!("{a} {b}");  // 兩個都能用，各自擁有自己的那份
```

`clone()` 會真的複製資料，資料越大越花時間。Rust 不會偷偷幫你 clone，**要複製就得自己寫出來**，所以程式裡哪裡有成本，一眼就看得到。

### 6. 交出去，再拿回來？太麻煩了

```rust
fn shout(s: String) -> String {
    println!("{s}！");
    s // 用完再把所有權還回去
}

let name = String::from("毛球");
let name = shout(name); // 拿回來
```

如果每個函式都要「拿走再還回來」，程式會很難寫。明天的主題「借用」就是為了解決這件事：函式只借來看，不必拿走。

### 7. `move` 閉包：把值交給另一個執行緒

```rust
let names = vec![String::from("毛球"), String::from("橘子")];
let handle = std::thread::spawn(move || {
    println!("{names:?}");
});
handle.join().unwrap();
```

`|| { ... }` 是閉包（第 20 天）：一段可以晚點再執行的程式。`thread::spawn` 讓它在另一個執行緒跑。新執行緒可能比 `main` 這段程式活得還久，如果它只是借用 `names`，`main` 先結束時就會用到已經被釋放的清單。在前面加上 `move`，就是把 `names` 的所有權整個交給新執行緒，這個風險就不存在了。不寫 `move`，編譯器會直接拒絕。

## 對照 Yarncat

`main.rs` 的 `open_dir`（第 109–126 行）用檔案總管打開一個資料夾：

```rust
fn open_dir(dir: Option<PathBuf>) {
    let Some(dir) = dir else {
        return;
    };
    // ……建立資料夾、依作業系統決定 opener……
    // 等它結束才不會留下殭屍行程；放到別的執行緒等，選單才不會卡住
    thread::spawn(move || {
        let _ = Command::new(opener).arg(dir).status();
    });
}
```

`open_dir` 很快就結束了，但新執行緒還要等檔案總管關掉才會結束，可能等上好幾分鐘。`move` 把 `dir`（一個 `PathBuf`，跟 `String` 一樣擁有堆積上的資料）整個交給新執行緒。如果只是借用，`open_dir` 結束時 `dir` 就被釋放了，執行緒手上只剩一個指向已釋放記憶體的參照。Rust 在編譯時就逼你寫 `move`，把這類 bug 擋在門外。

反過來看 `Copy` 的好處。`Placer::check`（第 253–273 行）裡有這樣的片段：

```rust
self.want = Some(want);
// ……
let _ = apply_rect(win, want);
```

`want` 的型別是 `Rect`，也就是 `(i32, i32, u32, u32)`，四個整數組成的 tuple 有 `Copy`。所以 `Some(want)` 拿到的是一份複製品，後面的 `apply_rect(win, want)` 還能再用 `want`。如果 `Rect` 是 `String` 這種會被移動的型別，第二行就會編譯失敗。

## 常見錯誤

### 值被移走之後又拿來用

```text
error[E0382]: borrow of moved value: `a`
 --> src/main.rs:4:16
  |
2 |     let a = String::from("毛球");
  |         - move occurs because `a` has type `String`, which does not implement the `Copy` trait
3 |     let b = a;
  |             - value moved here
4 |     println!("{a}");
  |                ^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let b = a.clone();
  |              ++++++++
```

這是 Rust 最常見的錯誤之一，訊息把整個故事都講出來了：`a` 是 `String`，沒有 `Copy`（第 2 行）；值在第 3 行被移走；第 4 行又拿來用。修法有三種：改用借用 `&a`、在移動前 `clone()`，或調整順序，在移走之前先用完。

傳進函式之後又拿來用，編譯器還會多給一個建議：

```text
note: consider changing this parameter type in function `take` to borrow instead if owning the value isn't necessary
 --> src/main.rs:1:12
  |
1 | fn take(s: String) {
  |    ----    ^^^^^^ this parameter takes ownership of the value
```

意思是「如果函式其實不需要擁有這個值，把參數改成借用吧」，也就是把 `String` 改成 `&String` 或 `&str`。

### 執行緒的閉包沒有 `move`

```text
error[E0373]: closure may outlive the current function, but it borrows `names`, which is owned by the current function
 --> src/main.rs:5:32
  |
5 |     let handle = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `names`
6 |         for n in &names {
  |                   ----- `names` is borrowed here
  |
help: to force the closure to take ownership of `names` (and any other referenced variables), use the `move` keyword
  |
5 |     let handle = thread::spawn(move || {
  |                                ++++
```

「閉包可能比目前的函式活得更久，但它借用了函式裡的 `names`」，`help:` 直接告訴你加上 `move`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰，本週複習） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：用兩種方法修好

寫 `let a = String::from("毛球"); let b = a; println!("{a}");`，讀懂錯誤，用兩種方法修好：`clone`，或改成借用。

參考解答的輸出：

```text
方法一（clone）：a = 毛球，b = 毛球
方法二（借用）：a = 毛球，b = 毛球
整數不會被移走：x = 5，y = 5
```

### 題 2：拿走 vs. 借看

寫 `fn take(s: String)` 和 `fn peek(s: &String)`，分別呼叫後再印原本的變數，說明差異。

參考解答的輸出：

```text
peek 看了一眼 毛球
peek 之後 name 還在：毛球
take 拿走了 毛球
take 之後 name 就不能再用了（值已經被移走並釋放）
```

想一想：如果先呼叫 `take(name)` 再呼叫 `peek(&name)`，會發生什麼事？

### 題 3（挑戰，本週複習）：交給另一個執行緒

在 `main` 建立 `Vec<String>` 的貓名清單，交給 `std::thread::spawn` 的執行緒印出來，並用 `join` 等它結束。拿掉 `move` 看看編譯器怎麼說。

提示：`vec![String::from("毛球"), String::from("橘子")]` 可以建立清單；`thread::spawn` 會回傳一個 handle，`handle.join().unwrap()` 會等執行緒跑完。

參考解答的輸出：

```text
執行緒裡：毛球
執行緒裡：橘子
執行緒裡：黑糖
主執行緒：新執行緒印完了 3 隻貓
```

## 小結

- 每個值同一時間只有一個擁有者，擁有者離開作用域時值就被釋放；不需要垃圾回收，也不會重複釋放。
- `String`、`Vec` 這類擁有堆積資料的值，賦值或傳參數時會**移動**，舊變數不能再用。
- 整數、`bool` 這類小東西實作了 `Copy`，會自動複製；其他東西要複製就明確呼叫 `.clone()`。
- 要把資料交給另一個執行緒，用 `move` 閉包把所有權整個交出去。

## 延伸閱讀

- 《Rust 程式設計語言》[4.1 什麼是所有權？](https://rust-lang.tw/book-tw/ch04-01-what-is-ownership.html)
- [Rust by Example：Ownership and moves](https://doc.rust-lang.org/rust-by-example/scope/move.html)
