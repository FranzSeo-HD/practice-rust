# 컬렉션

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
