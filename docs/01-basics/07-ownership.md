# ownership

## ownership 규칙과 move

1. 모든 값에는 owner가 있다.
2. owner는 한 번에 하나다.
3. owner가 범위를 벗어나면 값이 해제(drop)된다. GC는 없다.

```rust
{
    let a = String::from("hello"); // 힙 할당
    let b = a;                     // owner가 a → b
}                                  // b가 사라지며 해제
```

파일, DB 연결도 같은 방식으로 자동으로 닫힌다. `Rc`는 마지막 owner가 사라질 때 해제되며, 순환 참조가 생기면 누수된다.

## reference와 borrow

함수에 값을 어떻게 넘길지 코드에 적는다.

```rust
fn take(v: Vec<i32>) {}                      // ownership move
fn read(v: &Vec<i32>) {}                     // borrow: 읽기만
fn change(v: &mut Vec<i32>) { v.push(1); }   // borrow: 수정 가능

fn main() {
    let mut list = Vec::new();
    read(&list);
    change(&mut list);
    take(list);
    // read(&list); // 에러 E0382: 이미 넘겼음
}
```

`i32`처럼 `Copy`인 타입은 복사돼서 원본을 계속 쓸 수 있다.

참고: Java는 항상 Call by Value이고, 객체는 참조값이 복사된다.

## 해제 시점

범위(`{ }`)가 끝나면 자동 해제된다. 더 일찍 해제하려면 `drop(값)`. 닫을 때 할 일은 `Drop` 트레이트로 정한다.

```rust
struct Conn;

impl Drop for Conn {
    fn drop(&mut self) {
        println!("연결 닫음");
    }
}
```

라이프타임은 해제 시점을 정하는 것이 아니라, 참조가 원본보다 오래 살지 않는지 검사하는 것이다.

```rust
let r;
{
    let x = 5;
    r = &x;
}
println!("{r}"); // 에러 E0597
```

### 할당과 해제 시점 확인

`Drop`을 구현하면 해제되는 순간을 출력할 수 있다. 할당은 값을 만드는 줄에서, 해제는 owner의 scope가 끝나는 곳에서 일어난다.

```rust
struct Data(String);

impl Drop for Data {
    fn drop(&mut self) {
        println!("  해제: {}", self.0);
    }
}

fn make(name: &str) -> Data {
    println!("  할당: {name}");
    Data(String::from(name))
}

fn consume(d: Data) {
    println!("  consume이 받음: {}", d.0);
}                                    // 여기서 해제

fn main() {
    println!("1. scope");
    {
        let _a = make("a");
        println!("  블록 안");
    }                                // a 해제

    println!("2. move");
    let b = make("b");
    let c = b;                       // 할당도 해제도 없음. owner만 변경

    println!("3. function에 넘기기");
    let d = make("d");
    consume(d);
    println!("  consume 끝");

    println!("4. 값 교체");
    let mut e = make("e1");
    e = make("e2");                  // e1 해제

    println!("5. 직접 해제");
    drop(c);                         // b에서 받은 값 해제

    println!("6. main 끝");
    println!("  마지막 값: {}", e.0);
}                                    // e2 해제
```

실행 결과:

```text
1. scope
  할당: a
  블록 안
  해제: a
2. move
  할당: b
3. function에 넘기기
  할당: d
  consume이 받음: d
  해제: d
  consume 끝
4. 값 교체
  할당: e1
  할당: e2
  해제: e1
5. 직접 해제
  해제: b
6. main 끝
  마지막 값: e2
  해제: e2
```

## 값을 오래 살리기

오래 살아야 하는 값은 반환하거나, 오래 사는 저장소에 ownership을 넘긴다.

```rust
use std::collections::HashMap;

struct Session {
    user: String,
}

fn login(store: &mut HashMap<u32, Session>) {
    let s = Session { user: "Kim".to_string() };
    store.insert(1, s); // owner가 s → store
}

fn main() {
    let mut store = HashMap::new(); // 프로그램 내내 사는 저장소

    login(&mut store);
    println!("{}", store[&1].user); // Kim: 세션 유지 중

    store.remove(&1); // 로그아웃: 이때 해제
}
```

## 슬라이스
