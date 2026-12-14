# 구조체

Java의 `class`는 없고 `struct`(데이터) + `impl`(메서드)로 나눠 쓴다. `interface`는 `trait`, 상속은 없다.

## 정의와 메서드(impl)

`&self`는 읽기, `&mut self`는 변경. 생성자 대신 보통 `new` 함수를 만든다.

```rust
struct User {
    name: String,
    age: u32,
}

impl User {
    fn new(name: &str, age: u32) -> Self {
        Self { name: name.to_string(), age }
    }

    fn greet(&self) {
        println!("{} ({})", self.name, self.age);
    }

    fn birthday(&mut self) {
        self.age += 1;
    }
}

fn main() {
    let mut u = User::new("Kim", 20);
    u.birthday();
    u.greet(); // Kim (21)
}
```

## self와 Self

| | 종류 | 의미 | Java |
|---|---|---|---|
| `self` | 값 (method의 첫 parameter) | 지금 method를 호출한 인스턴스 | `this` |
| `Self` | 타입 | `impl` 대상 타입의 별칭 | 현재 class 이름 |

```rust
struct Point { x: i32, y: i32 }

impl Point {
    fn new(x: i32, y: i32) -> Self {      // Self = Point
        Self { x, y }                     // Point { x, y }
    }

    fn sum(&self) -> i32 {                // &self = self: &Point
        self.x + self.y
    }

    fn into_x(self) -> i32 {              // self = self: Point (ownership을 받음)
        self.x
    }
}

fn main() {
    let p = Point::new(1, 2);
    println!("{}", p.sum());              // 3
    println!("{}", p.into_x());           // 1, 이후 p는 사용 불가 (move)
}
```

method의 첫 parameter 형태에 따라 호출 후 상태가 달라진다.

| 형태 | 의미 | 호출 후 |
|---|---|---|
| `&self` | 읽기용 borrow | 원본 계속 사용 |
| `&mut self` | 수정용 borrow | 원본 계속 사용 |
| `self` | ownership을 받음 | 원본 사용 불가 |
| (없음) | 인스턴스 없음, `Point::new` 같은 형태 | |

`Self`를 쓰면 타입 이름이 바뀌어도 `impl` 안쪽을 고치지 않아도 된다.

### 연관 함수(associated function)

`impl` 블록 안에 정의한 function을 모두 **associated function**이라 한다. 그중 첫 parameter가 `self`인 것만 **method**라고 부른다.

| | 첫 parameter | 호출 | Java |
|---|---|---|---|
| method | `self`, `&self`, `&mut self` | `p.sum()` | instance method |
| associated function | 없음 | `Point::new(1, 2)` | static method |

```rust
impl Point {
    fn new(x: i32, y: i32) -> Self { Self { x, y } }  // associated function
    fn sum(&self) -> i32 { self.x + self.y }          // method
}
```

생성자 역할을 하는 `new`는 Rust 키워드가 아니라 관례적인 이름의 associated function이다. 호출할 때는 타입 이름 뒤에 `::`를 쓴다.

### 연관 상수(associated const)

`impl` 안에 `const`를 정의하면 타입에 속한 상수가 된다. `Type::NAME`으로 접근한다.

```rust
struct Circle { r: f64 }

impl Circle {
    const PI: f64 = 3.14159;                  // associated const
    const MAX_RADIUS: f64 = 100.0;

    fn area(&self) -> f64 {
        Self::PI * self.r * self.r            // 안에서는 Self::PI
    }
}

fn main() {
    println!("{}", Circle::MAX_RADIUS);       // 100
    println!("{}", Circle { r: 2.0 }.area()); // 12.56636
    println!("{}", i32::MAX);                 // 표준 라이브러리도 같은 방식
}
```

| | Rust | Java |
|---|---|---|
| 연관 함수 | `Circle::new()` | `static` method |
| 연관 상수 | `Circle::PI` | `static final` field |

`static` 변수는 `impl` 안에 둘 수 없고, 연관 상수는 값이 컴파일 시점에 정해진다.

## struct의 종류

문법상 형태는 세 가지다.

| 종류 | 정의 | 용도 |
|---|---|---|
| named field struct | `struct User { name: String, age: u32 }` | 가장 일반적인 형태 |
| tuple struct | `struct Point(i32, i32);` | field 이름이 필요 없을 때, 기존 타입에 새 이름을 붙일 때 |
| unit-like struct | `struct Marker;` | 데이터 없이 타입 자체가 의미일 때 (`trait` 구현용) |

```rust
struct User { name: String, age: u32 }   // 접근: u.name
struct Point(i32, i32);                  // 접근: p.0, p.1
struct Meters(f64);                      // newtype: 단일 값을 감싸 타입을 구분
struct Marker;                           // 값: Marker

fn main() {
    let u = User { name: String::from("kim"), age: 20 };
    let p = Point(3, 4);
    let m = Meters(1.5);
    let _k = Marker;
    println!("{} {} {} {} {}", u.name, u.age, p.0, p.1, m.0);  // kim 20 3 4 1.5
}
```

tuple struct에 값 하나를 감싸는 방식을 **newtype 패턴**이라 한다. `Meters(f64)`와 `Seconds(f64)`는 같은 `f64`를 감싸지만 서로 다른 타입이라 실수로 섞어 쓰면 컴파일 에러가 난다. Java의 `UserId`, `OrderId` 같은 value object에 해당한다.

종류가 아니라 **부가 기능**으로 붙는 것들:

| 기능 | 예 |
|---|---|
| generic | `struct Wrapper<T> { value: T }` |
| lifetime | `struct View<'a> { text: &'a str }` |
| 일부 field만 바꿔 복사 | `User { age: 30, ..u }` (struct update 문법) |

## 공통 조상(Object)은 없다

Java는 모든 class가 `Object`를 상속한다. Rust에는 최상위 타입도 상속도 없다. `String`은 표준 라이브러리의 독립된 `struct`다.

공통 기능은 타입마다 필요한 `trait`을 구현해서 갖춘다.

| Java `Object` | Rust `trait` |
|---|---|
| `toString()` | `Display` / `Debug` |
| `equals()` | `PartialEq` |
| `hashCode()` | `Hash` |
| `clone()` | `Clone` |

```rust
#[derive(Debug, Clone, PartialEq)]   // 자동 구현
struct User {
    name: String,
}

fn main() {
    let a = User { name: String::from("kim") };
    let b = a.clone();
    println!("{a:?} {}", a == b);    // User { name: "kim" } true
}
```

## 메모리와 "값 없음"

Rust는 값을 그 자리에 직접 담는 것이 기본이다.

| 코드 | 메모리 |
|---|---|
| `struct Empty;` | 크기 0바이트, 할당 없음 |
| `let a: Option<User> = None;` | `User`가 들어갈 자리를 잡아 두고 None 표시 |
| `let b: Option<Box<User>> = None;` | 포인터 자리만 있고 힙 할당 없음 |
| `let u: User;` | 값을 넣기 전에는 읽을 수 없음 (컴파일 에러) |

## impl 읽는 법

`impl`은 상속이 아니다. 뒤에 오는 형태로 구분한다.

| 형태 | 의미 |
|---|---|
| `impl 타입 { ... }` | 그 타입의 method, associated function 모음 |
| `impl 트레이트 for 타입 { ... }` | 타입이 trait을 구현 (Java의 interface 구현) |
