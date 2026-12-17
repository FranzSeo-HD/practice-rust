# 컬렉션

## 컬렉션 한눈에 보기

모두 표준 라이브러리(`std::collections`)에 있다. `Vec`만 prelude라서 `use` 없이 쓴다.

| 용도 | Rust | Java | `use` |
|---|---|---|---|
| 순서 있는 목록 | `Vec<T>` | `ArrayList` | 불필요 |
| 양쪽 끝 추가, 삭제 (큐, 덱) | `VecDeque<T>` | `ArrayDeque` | 필요 |
| key-value | `HashMap<K, V>` | `HashMap` | 필요 |
| key 정렬된 key-value | `BTreeMap<K, V>` | `TreeMap` | 필요 |
| 중복 없는 집합 | `HashSet<T>` | `HashSet` | 필요 |
| 정렬된 집합 | `BTreeSet<T>` | `TreeSet` | 필요 |
| 우선순위 큐 | `BinaryHeap<T>` | `PriorityQueue` | 필요 |
| 연결 리스트 | `LinkedList<T>` | `LinkedList` | 필요 |

Java와 다른 점:

- `interface`(`List`, `Map`, `Set`)로 통일하지 않고 **구체 타입**을 바로 쓴다. 공통 기능은 `trait`(`Iterator` 등)로 맞춘다.
- 요소를 **소유**한다. `Vec<String>`에 넣은 `String`은 Vec이 owner이고, Vec이 해제되면 같이 해제된다.
- `null`을 넣을 수 없고, 없는 값은 `Option`으로 돌려준다 (`v.get(9)` → `None`).
- 대부분의 `LinkedList` 용도는 `Vec`이나 `VecDeque`가 더 빠르다. 거의 쓰지 않는다.

## Vec

길이를 늘리고 줄일 수 있는 목록 (Java의 `ArrayList`). 요소는 heap에 저장된다. `vec!`은 `Vec`을 만드는 macro다.

### 초기화

```rust
fn main() {
    let a: Vec<i32> = Vec::new();               // 빈 Vec (타입 필요)
    let b = vec![1, 2, 3];                      // 값으로
    let c = vec![0; 5];                         // [0, 0, 0, 0, 0]
    let d = vec!["kim", "lee"];                 // Vec<&str>
    let e = vec![String::new(); 3];             // 빈 String 3개
    let f: Vec<i32> = (1..=5).collect();        // 범위에서
    let g = Vec::<i32>::with_capacity(100);     // 공간을 미리 확보 (길이는 0)

    println!("{a:?} {b:?} {c:?} {d:?}");
    println!("{e:?} {f:?} {}", g.len());
}
```

### 추가, 삭제, 읽기

```rust
fn main() {
    let mut v = vec![10, 20, 30];               // 수정하려면 mut

    v.push(40);                                 // 끝에 추가
    v.insert(1, 15);                            // 인덱스 1에 삽입
    println!("{v:?}");                          // [10, 15, 20, 30, 40]

    println!("{:?}", v.pop());                  // Some(40): 끝에서 꺼냄
    println!("{}", v.remove(0));                // 10: 인덱스로 삭제
    v.retain(|x| *x > 15);                      // 조건에 맞는 것만 남김
    println!("{v:?}");                          // [20, 30]

    println!("{} {:?}", v[0], v.get(9));        // 20 None
    println!("{} {}", v.len(), v.is_empty());   // 2 false
}
```

### 반복과 borrow

```rust
fn main() {
    let mut v = vec![1, 2, 3];

    for x in &v {            // 읽기
        println!("{x}");
    }
    for x in &mut v {        // 수정
        *x *= 10;
    }
    println!("{v:?}");       // [10, 20, 30]

    for x in v {             // ownership move: 이후 v는 사용 불가
        println!("{x}");
    }
}
```

요소를 참조하는 동안에는 `push` 할 수 없다. 공간이 부족하면 요소가 다른 위치로 옮겨질 수 있기 때문이다.

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];
v.push(4);              // 에러 E0502
println!("{first}");
```


## HashMap

Java의 `HashMap`. key로 value를 찾는다. key 타입은 `Hash`와 `Eq`를 구현해야 한다 (`String`, 정수, `char`, `bool` 등).

### 초기화, 추가, 읽기

```rust
use std::collections::HashMap;

fn main() {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert(String::from("kim"), 90);          // 추가 (같은 key면 덮어씀)
    m.insert(String::from("lee"), 80);

    println!("{:?}", m.get("kim"));             // Some(90)
    println!("{:?}", m.get("park"));            // None
    println!("{}", m["kim"]);                   // 90 (없으면 panic)
    println!("{}", m.contains_key("lee"));      // true
    println!("{}", m.len());                    // 2

    m.remove("lee");                            // 삭제
    println!("{:?}", m);                        // {"kim": 90}

    let n = HashMap::from([("a", 1), ("b", 2)]);        // 배열에서 만들기
    let o: HashMap<_, _> = vec![("x", 1), ("y", 2)].into_iter().collect();
    println!("{} {}", n.len(), o.len());        // 2 2
}
```

### 반복

```rust
use std::collections::HashMap;

fn main() {
    let m = HashMap::from([("a", 1), ("b", 2)]);

    for (k, v) in &m {                          // 순서는 보장되지 않는다
        println!("{k}={v}");
    }
    for k in m.keys() { println!("{k}"); }
    for v in m.values() { println!("{v}"); }
}
```

`HashMap`의 순서는 실행할 때마다 달라질 수 있다. 순서가 필요하면 `BTreeMap`을 사용한다.

### entry: 없으면 넣고, 있으면 수정

Java의 `computeIfAbsent`, `merge`에 해당한다. 단어 세기에 자주 쓴다.

```rust
use std::collections::HashMap;

fn main() {
    let mut count: HashMap<char, i32> = HashMap::new();
    for c in "hello".chars() {
        *count.entry(c).or_insert(0) += 1;      // 없으면 0, 그 뒤 +1
    }
    println!("{:?}", count.get(&'l'));          // Some(2)

    let mut m: HashMap<&str, i32> = HashMap::new();
    m.entry("a").or_insert(1);                  // 없을 때만 넣음
    m.entry("a").or_insert(99);                 // 이미 있어서 무시
    println!("{:?}", m.get("a"));               // Some(1)
}
```

### ownership

`insert`하면 key와 value의 ownership이 map으로 move된다.

```rust
let mut m = HashMap::new();
let key = String::from("kim");
m.insert(key, 1);
println!("{key}");          // 에러 E0382: key는 move됨
```

`&str`이나 정수처럼 `Copy`인 타입은 복사되므로 문제없다. 필요하면 `key.clone()`을 넘긴다.

## HashSet

중복 없는 집합. Java의 `HashSet`.

```rust
use std::collections::HashSet;

fn main() {
    let mut s = HashSet::new();
    println!("{}", s.insert(1));        // true (새로 추가)
    println!("{}", s.insert(1));        // false (이미 있음)
    s.insert(2);
    println!("{} {}", s.contains(&1), s.len());   // true 2

    let a = HashSet::from([1, 2, 3]);
    let b = HashSet::from([2, 3, 4]);
    let mut i: Vec<_> = a.intersection(&b).collect();   // 교집합
    i.sort();
    println!("{i:?}");                  // [2, 3]
}
```

## 나머지 컬렉션

```rust
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

fn main() {
    let mut q = VecDeque::new();                // 양쪽 끝
    q.push_back(1);
    q.push_back(2);
    q.push_front(0);
    println!("{:?} {:?}", q.pop_front(), q);    // Some(0) [1, 2]

    let mut t = BTreeMap::new();                // key 순서대로 정렬
    t.insert(3, "c");
    t.insert(1, "a");
    println!("{:?}", t);                        // {1: "a", 3: "c"}

    let mut h = BinaryHeap::new();              // 큰 값부터 꺼냄
    h.push(3);
    h.push(9);
    h.push(5);
    println!("{:?}", h.pop());                  // Some(9)
}
```

`BinaryHeap`은 Java의 `PriorityQueue`와 달리 **최대 힙**이다.

## 어떤 걸 쓸까

| 상황 | 선택 |
|---|---|
| 기본 목록 | `Vec` |
| 큐(먼저 넣은 것부터 처리) | `VecDeque` |
| key로 찾기 | `HashMap` |
| key 순서 필요 | `BTreeMap` |
| 중복 제거, 포함 여부 | `HashSet` |
| 우선순위 처리 | `BinaryHeap` |
