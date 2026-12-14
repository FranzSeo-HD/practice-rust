# 열거형과 패턴 매칭

## enum

`enum`은 "여러 모양 중 하나"인 값을 표현한다. 각 모양을 **variant**라고 하며, variant마다 담는 데이터가 다를 수 있다.

```rust
#[derive(Debug)]
enum Direction { Up, Down }              // 데이터 없음

enum Status {
    Active(i32),                         // tuple 형태 데이터
    Inactive,                            // 데이터 없음
}

enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },             // named field 형태 데이터
}

impl Status {                            // enum에도 method를 붙인다
    fn check(&self) {
        match self {
            Status::Active(id) => println!("활성화 (ID: {})", id),
            Status::Inactive => println!("비활성화"),
        }
    }
}

fn main() {
    let mut dir = Direction::Up;
    dir = Direction::Down;               // mut 변수는 다른 variant로 교체 가능
    println!("{:?}", dir);               // Down

    let s = Status::Active(200);
    s.check();                           // 활성화 (ID: 200)
    let s = Status::Inactive;            // shadowing
    s.check();                           // 비활성화

    let _c = Shape::Circle(1.0);
    let _r = Shape::Rect { w: 2.0, h: 3.0 };
}
```

variant에 숫자를 붙일 수도 있다. `enum Level { Low = 1, High = 2 }`, `Level::Low as i32`는 `1`이다.

### 상속이 아니다

Rust에는 상속이 없다. `Status::Active`는 `Status`의 자식이 아니라 `Status`가 가질 수 있는 **모양 중 하나**다. `impl`은 상속이 아니라 타입에 기능을 **붙이는** 문법이다.

| 코드 | 의미 |
|---|---|
| `impl Status { ... }` | `Status`의 method 모음 |
| `impl Display for Status { ... }` | `Status`가 `Display` trait을 구현 (Java의 interface 구현) |
| `Status::Active(200)` | `Status`의 variant 중 하나 |

Java로 비교하면 `sealed interface` + `record`로 표현하던 구조를 enum 하나로 쓴다.

```java
sealed interface Status permits Active, Inactive {}
record Active(int id) implements Status {}
record Inactive() implements Status {}
```

`match`로 variant를 구분해서 데이터를 꺼내며, 모든 variant를 처리하지 않으면 컴파일 에러가 난다.

## Option

Java의 `Optional`에 해당하는 enum. Rust에는 `null`이 없어서 "값이 없을 수 있음"은 `Option<T>`(`Some(값)` 또는 `None`)로 표현한다.

```rust
let x: Option<i32> = Some(5);

match x {                  // None을 빠뜨리면 컴파일 에러
    Some(n) => println!("{}", n + 1),
    None => println!("값 없음"),
}

if let Some(n) = x {       // 값이 있을 때만
    println!("{n}");
}

let z = x.unwrap_or(0);    // 없으면 0
```

## match와 if let
