# Day 14｜集合：Vec、HashMap、BTreeMap、HashSet

[← Day 13](../day13/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 15 →](../day15/README.md)

> 第二週：用型別說話　·　預計 1 小時

## 今天的目標

- 會用四種最常見的集合：`Vec`、`HashMap`、`BTreeMap`、`HashSet`，並知道什麼時候該用哪一種。
- 用 `entry(k).or_default()` 一次完成「有就拿出來、沒有就新增」。
- 讀懂 Yarncat 貓咪日記的資料結構，寫出它的核心函式。

## 生活小故事：小明家的四種清單

小明家裡有四種記事的方法，各有各的用途。

冰箱門上貼著購物清單：「貓砂、罐頭、貓草」，想到什麼就往最後面加一行，買到了就劃掉。清單有先後順序，第一行通常是最急的。

手機裡有一本電話簿：輸入「獸醫」就跳出診所電話，輸入「貓保母」就跳出小美的號碼。小明從來不在乎聯絡人排成什麼順序，他只在乎「用名字查得到號碼」，而且要快。

書桌上放著毛球的日記，每一頁的標題是日期，從舊到新排好。日記本只有 30 頁，寫滿了，小明就把最舊的那頁撕掉，騰出位置給今天。

上個月小明參加貓咪咖啡廳的認養活動，門口有一張簽到表。有人簽了兩次，工作人員算人數時只算一次：簽到表在乎的是「誰來過」，不是「簽了幾次」。

每天晚上寫日記，小明都有同一個習慣：先翻到今天那頁，如果還沒有今天這頁，就先新增一頁空白的，再在「摸了幾次」那欄加上今天的次數。

| 故事裡 | Rust 裡 |
| --- | --- |
| 冰箱上的購物清單 | `Vec<T>`：有順序、可以一直往後加 |
| 用名字查電話 | `HashMap<K, V>`：用 key 快速查 value，不保證順序 |
| 照日期排好的日記本 | `BTreeMap<K, V>`：key 自動排序 |
| 撕掉最舊的那頁 | `pop_first()`：拿掉最小的 key |
| 簽兩次只算一次 | `HashSet<T>`：不重複的集合 |
| 先找今天那頁，沒有就新增 | `entry(k).or_default()` |

## 原理

### 1. `Vec<T>`：可以變長的清單

```rust
let mut list: Vec<&str> = Vec::new();   // 空的
let mut v = vec![3, 1, 2];              // 用 vec! 直接給初始值

list.push("貓砂");          // 加到最後面
v.sort();                   // [1, 2, 3]
v.get(1);                   // Some(2)
v.get(9);                   // None：超出範圍不會 panic
v[1];                       // 2：超出範圍會 panic
v.pop();                    // Some(3)，v 變成 [1, 2]
v.len();                    // 2
v.contains(&2);             // true

for x in &v { println!("{x}"); }      // 借來讀
for x in &mut v { *x *= 10; }         // 借來改
```

`Vec` 跟陣列很像，差別在長度可以改變。資料放在堆積上，空間不夠時會自動換一塊更大的（第 8 天看過）。需要「一排東西」時，九成都用 `Vec`。

### 2. `HashMap<K, V>`：用 key 查 value

```rust
use std::collections::HashMap;   // 要先 use 才能用

let mut phone: HashMap<String, String> = HashMap::new();
phone.insert(String::from("獸醫"), String::from("02-1234-5678"));

phone.get("獸醫");           // Some(&"02-1234-5678")：回傳參照
phone.get("貓保母");          // None
phone.contains_key("獸醫");   // true
phone.remove("獸醫");         // 拿掉，回傳 Some(舊的值)
```

- 查詢平均非常快，跟裡面有多少筆資料幾乎無關。
- **走訪的順序不固定**，每次執行都可能不同。需要固定順序就用 `BTreeMap`。
- `map[key]` 找不到會 panic；不確定有沒有，就用 `get`。
- `insert` 會把 key 和 value 的所有權拿走。

### 3. `entry`：有就拿出來，沒有就新增

```rust
let mut counts: HashMap<String, u32> = HashMap::new();
for w in "喵 呼嚕 喵".split_whitespace() {
    *counts.entry(w.to_string()).or_insert(0) += 1;
}
// {"喵": 2, "呼嚕": 1}
```

- `entry(key)` 找到 key 的「位置」。
- `or_insert(0)`：位置是空的就先放 0；`or_default()`：放這個型別的預設值（數字是 0，`String` 是空字串，集合是空集合）。
- 兩者都回傳那個值的**可變參照**，所以 `*... += 1` 可以直接改。

不用 `entry` 的話，得先 `get` 看有沒有、再決定 `insert` 新的還是修改舊的，要查兩次，也比較容易寫錯。

### 4. `BTreeMap<K, V>`：照 key 排好

```rust
use std::collections::BTreeMap;

let mut diary = BTreeMap::new();
diary.insert("2026-12-04", 3);
diary.insert("2026-11-30", 5);
diary.insert("2026-12-01", 1);

println!("{diary:?}");          // {"2026-11-30": 5, "2026-12-01": 1, "2026-12-04": 3}
diary.first_key_value();        // Some(("2026-11-30", 5))：最小的 key
diary.last_key_value();         // Some(("2026-12-04", 3))：最大的 key
diary.pop_first();              // 拿掉最小的那筆
```

用法跟 `HashMap` 幾乎一樣，差別在 key 永遠排好順序：走訪、印出來都照 key 由小到大。查詢稍微慢一點點，但對一般程式來說感覺不出差別。

### 5. `HashSet<T>`：不重複的集合

```rust
use std::collections::HashSet;

let mut visitors = HashSet::new();
visitors.insert("小美");   // true：第一次放進去
visitors.insert("小美");   // false：已經有了，不會重複
visitors.len();            // 1
visitors.contains("小美"); // true
```

只在乎「有沒有」、不在乎「幾個」時使用。也有照順序排好的 `BTreeSet`。

### 6. 該用哪一種？

| 需要 | 用 |
| --- | --- |
| 一排東西，照放進去的順序 | `Vec<T>` |
| 用名字（key）快速查資料，不在乎順序 | `HashMap<K, V>` |
| 用 key 查資料，而且要照 key 排好 | `BTreeMap<K, V>` |
| 不重複的一群東西 | `HashSet<T>`（要排序就用 `BTreeSet<T>`） |

## 對照 Yarncat

貓咪日記（`main.rs` 第 633–685 行）的資料結構：

```rust
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Diary {
    version: u32,
    /// 日期（YYYY-MM-DD，本地時間）→ 欄位 → 次數或秒數
    days: BTreeMap<String, BTreeMap<String, u64>>,
}
```

外層是「日期 → 那一天的紀錄」，內層是「欄位名稱 → 次數或秒數」，存成 JSON 就像這樣：

```json
{ "version": 1, "days": { "2026-10-23": { "pets": 12, "purr_sec": 95, "toy_laser_sec": 340 } } }
```

`diary_add`（第 660–694 行）每分鐘把前端送來的數字加進今天：

```rust
let today = diary.days.entry(day).or_default();
for (k, v) in add {
    let n = today.entry(k).or_default();
    *n = n.saturating_add(v);
}
while diary.days.len() > DIARY_DAYS {
    diary.days.pop_first();
}
```

- 外層用 `entry(day).or_default()`：今天還沒有紀錄，就先放一個空的內層 `BTreeMap`。
- 內層再用一次 `entry(k).or_default()`：這個欄位還沒有，就從 0 開始。
- 為什麼用 `BTreeMap`？日期字串 `YYYY-MM-DD` 照字母排序剛好就是照時間排序，所以 `pop_first()` 拿掉的一定是最舊的那天，只留最近 30 天。存成 JSON 時順序固定，打開檔案也好讀。

家具設定 `type Furniture = BTreeMap<String, bool>`（第 460 行）也用 `BTreeMap`：設定檔每次存檔，家具的順序都一樣，不會因為 `HashMap` 的隨機順序讓檔案內容一直跳來跳去。

`link.rs` 則用了另外兩種：

- `Inner` 的 `found: HashMap<String, Found>`（第 110 行）用電腦代號查「找到的電腦」，不需要排序，只要查得快。
- `beacon_all`（第 372–386 行）用 `HashSet<IpAddr>` 收集要廣播的 IP：手動輸入的、之前找到的、每張網卡的廣播位址，可能有重複，放進 `HashSet` 就自動去掉重複，同一個 IP 不會送兩次。

## 常見錯誤

### 忘了 `use`

```text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:21
  |
2 |     let mut phone = HashMap::new();
  |                     ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
  |
```

`Vec` 和 `String` 預設就能用，`HashMap`、`BTreeMap`、`HashSet` 要先 `use std::collections::...`。

### 走訪的時候修改同一個集合

```text
error[E0502]: cannot borrow `count` as mutable because it is also borrowed as immutable
 --> src/main.rs:7:9
  |
6 |       for (k, _) in &count {
  |       -             ------
  |       |             |
  |       |             immutable borrow occurs here
  |  _____|             immutable borrow later used here
  | |
7 | |         count.insert(format!("{k}{k}"), 2);
  | |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
8 | |     }
  | |_____- this for loop borrows `count` immutably, preventing mutation within its body
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection
```

`for` 正在借用 `count`，裡面又要修改它。這跟第 8 天的 `push` 是同一件事：一邊走訪、一邊插入，可能讓集合整個搬家。照 `help:` 的建議，先把要新增的東西收集到另一個 `Vec`，走訪完再加回去。

### 用 `[]` 取不存在的 key

```text
thread 'main' (1340) panicked at src/main.rs:7:25:
no entry found for key
```

不確定 key 在不在，就用 `get`，它回傳 `Option`。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰，本週複習） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：每個叫聲出現幾次

用 `HashMap<String, u32>` 統計一段文字裡每個詞出現幾次。練習檔裡的文字是毛球一天的叫聲：`"喵 呼嚕 喵 哈氣 喵 呼嚕 喵"`。

提示：`split_whitespace()` 一個詞一個詞拿出來；`*counts.entry(w.to_string()).or_insert(0) += 1;`。直接走訪 `HashMap` 印出來，順序每次都可能不同；參考解答用 `HashSet` 照「第一次出現的順序」印。

參考解答的輸出：

```text
一共 3 種叫聲
喵：4 次
呼嚕：2 次
哈氣：1 次
汪：None
```

### 題 2：只留 30 天的日記

用 `BTreeMap<String, u64>` 模擬日記：加入 35 天的資料，只保留最新 30 天，印出最舊和最新的日期。

提示：`format!("2026-11-{d:02}")` 會把 3 變成 `2026-11-03`；`pop_first()` 拿掉最舊的一天。

參考解答的輸出：

```text
一共加了 35 天，留下 30 天
最舊：2026-11-06（摸了 6 次）
最新：2026-12-05（摸了 35 次）
```

### 題 3（挑戰，本週複習）：`diary_add`

寫 `fn diary_add(diary: &mut BTreeMap<String, BTreeMap<String, u64>>, day: &str, add: &HashMap<String, u64>) -> Result<(), String>`，包含日期檢查、欄位名稱檢查（小寫英數與底線）和 30 天修剪。練習檔的註解列了完整規則。這就是第 29 天專題的核心。

參考解答的輸出：

```text
Ok(())
Ok(())
{"2026-12-04": {"pets": 6, "toy_laser_sec": 80}}
Err("日期不對：2026/12/04")
Err("欄位不對：Pets!")
Err("欄位不對：pets")
剩下 30 天，從 Some("2027-01-06") 到 Some("2027-02-04")
```

想一想：參考解答為什麼先把所有檢查做完，才開始修改 `diary`？

## 小結

- `Vec` 是有順序的清單；`HashMap` 用 key 快速查詢但不保證順序；`BTreeMap` 讓 key 永遠排好；`HashSet` 只記「有沒有」。
- `entry(k).or_default()` 一次完成「有就拿、沒有就建」，回傳可變參照可以直接修改。
- 需要固定順序（印出來、存成檔案、剪掉最舊的）就選 `BTree` 系列。

## 延伸閱讀

- 《Rust 程式設計語言》[第 8 章 常見集合](https://rust-lang.tw/book-tw/ch08-00-common-collections.html)
- [標準函式庫文件：`std::collections`](https://doc.rust-lang.org/std/collections/index.html)，最前面有一段「該用哪種集合」的說明
