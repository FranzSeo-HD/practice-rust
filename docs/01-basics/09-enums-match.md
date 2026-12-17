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

### Java의 sealed interface와 비교

Java 17~21에 추가된 세 기능을 합치면 Rust의 `enum` + `match`와 같은 구조가 된다.

| 기능 | 역할 | 버전 |
|---|---|---|
| `record` | 데이터만 담는 불변 class | 16 |
| `sealed` | 구현할 수 있는 타입을 `permits`로 제한 | 17 |
| `switch` 패턴 매칭 | 타입별 분기 | 21 |

```java
sealed interface Shape permits Circle, Rect {}
record Circle(double r) implements Shape {}
record Rect(double w, double h) implements Shape {}

double area(Shape s) {
    return switch (s) {
        case Circle(double r)         -> Math.PI * r * r;   // record 분해 (21)
        case Rect(double w, double h) -> w * h;
    };                                                      // default 불필요
}
```

```rust
enum Shape {
    Circle(f64),
    Rect(f64, f64),
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => 3.14 * r * r,
        Shape::Rect(w, h) => w * h,
    }
}
```

| Java | Rust |
|---|---|
| `sealed interface` + `record`들 | `enum` + variant |
| `permits`로 구현체 제한 | enum 정의 자체가 제한 |
| `switch` 패턴 매칭 | `match` |
| 모든 경우를 다루면 `default` 불필요 | 모든 variant를 다루지 않으면 컴파일 에러 |
| 새 구현체를 추가하면 `switch`가 컴파일 에러 | 새 variant를 추가하면 `match`가 컴파일 에러 |

일반 `interface`는 누구나 구현체를 추가할 수 있어서 `switch`에 `default`가 필수다. `sealed`는 가능한 경우를 컴파일러가 알기 때문에 **빠짐없이 처리했는지(exhaustive check)** 검사할 수 있다.

### 여러 종류를 한 목록에 담기

Java의 `List<Object>`는 무엇이든 담을 수 있지만 꺼낼 때 캐스팅이 필요하고, 틀리면 실행 중에 `ClassCastException`이 발생한다. Rust에는 공통 부모가 없으므로 담을 종류를 `enum`으로 정한다.

```rust
enum Value {
    Int(i32),
    Text(String),
}

fn main() {
    let v = vec![Value::Int(1), Value::Text("hi".to_string())];
    for x in &v {
        match x {                          // 모든 종류를 처리해야 한다
            Value::Int(n) => println!("{n}"),
            Value::Text(s) => println!("{s}"),
        }
    }
}
```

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
