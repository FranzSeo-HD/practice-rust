# 기호와 예약어

## 괄호

| 기호 | 쓰는 곳 | 예 |
|---|---|---|
| `()` | 함수 호출·매개변수 | `add(1, 2)` |
| `()` | 튜플, 빈 값(unit) | `(1, "a")`, `()` |
| `[]` | 배열 | `[1, 2, 3]`, `[0; 5]` (0이 5개) |
| `[]` | 인덱스, 슬라이스 | `a[0]`, `&a[1..3]` |
| `{}` | 코드 블록(범위) | `fn main() { }` |
| `{}` | 구조체 필드 | `User { age: 20 }` |
| `{}` | 서식 문자열의 빈칸 | `println!("{}", x)` |
| `<>` | 제네릭 타입 | `Vec<i32>`, `Option<String>` |
| `\|\|` | 클로저 매개변수 | `\|a, b\| a + b` |

## 자주 보는 기호

| 기호 | 의미 | 예 |
|---|---|---|
| `&`, `&mut` | borrow (읽기, 수정) | `&x`, `&mut x` |
| `*` | 참조가 가리키는 값, 곱셈 | `*r = 10` |
| `!` | macro 호출, 논리 부정 | `println!`, `!true` |
| `?` | `Err`/`None`이면 바로 반환 | `s.parse()?` |
| `::` | 경로 | `String::from`, `User::new` |
| `.` | 필드, 메서드 | `u.age`, `s.len()` |
| `:` | 타입 지정 | `let x: i32` |
| `->` | 반환 타입 | `fn f() -> i32` |
| `=>` | `match`의 갈래 | `Some(n) => n` |
| `..`, `..=` | 범위 (끝 제외, 끝 포함) | `1..5`, `1..=5` |
| `_` | 무시, 나머지 전부 | `_ => 0` |
| `'a` | 라이프타임 | `&'a str` |
| `#[]` | attribute | `#[derive(Debug)]` |
| `//` | 주석 | `// 설명` |

### `::`와 `.`의 차이

`::`는 **"~ 안에 있는"** 이라는 뜻의 경로 구분자다. 왼쪽은 이름(module, 타입, enum)이고, 오른쪽은 그 안에 속한 항목이다.

| 코드 | 의미 |
|---|---|
| `std::fmt` | `std` crate 안의 `fmt` module |
| `String::from("a")` | `String` 타입 안의 `from` function |
| `i32::MAX` | `i32` 타입 안의 상수 |
| `Option::Some(1)` | `Option` enum 안의 `Some` |

`.`은 **값**에 대해 사용하고, `::`는 **이름**에 대해 사용한다.

```rust
fn main() {
    let s = String::from("hi");      // 타입::function (아직 값이 없음)
    println!("{}", s.len());         // 값.method
}
```

Java는 둘 다 `.`을 사용한다(`java.util.List`, `Integer.MAX_VALUE`, `s.length()`).

## 서식 문자열

| 표기 | 의미 |
|---|---|
| `{}` | 일반 출력 (`Display`) |
| `{:?}` | 디버그 출력 (`Debug`) |
| `{:#?}` | 디버그 출력을 여러 줄로 |
| `{{`, `}}` | 중괄호 글자 자체 |

### `{}`와 `{:?}`의 차이

`{}`는 사용자에게 보여줄 모양(`Display`), `{:?}`는 개발자가 확인할 모양(`Debug`)이다.

| 값 | `{}` | `{:?}` |
|---|---|---|
| `5` | `5` | `5` |
| `"kim"` | `kim` | `"kim"` |
| `[1, 2]`, `Vec` | 에러 | `[1, 2]` |
| `Some(5)` | 에러 | `Some(5)` |
| 직접 만든 `struct` | `Display` 구현 필요 | `#[derive(Debug)]` 필요 |

```rust
use std::fmt;

#[derive(Debug)]
struct User {
    name: String,
}

impl fmt::Display for User {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}님", self.name)
    }
}

fn main() {
    let u = User { name: "Kim".to_string() };
    println!("{u}");   // Kim님
    println!("{u:?}"); // User { name: "Kim" }
}
```

## 예제

```rust
#[derive(Debug)]
struct User {
    age: u32,
}

fn main() {
    let a = [1, 2, 3, 4];
    let part = &a[1..3];
    let add = |x: i32, y: i32| x + y;
    let u = User { age: 20 };

    println!("{:?} {}", part, add(a[0], a[3])); // [2, 3] 5
    println!("{u:?} {}", u.age);                // User { age: 20 } 20
    println!("{{{}}}", u.age);                  // {20}
}
```

## 예약어

변수나 함수 이름으로 쓸 수 없다.

| 분류 | 예약어 |
|---|---|
| 선언 | `let` `const` `static` `fn` `struct` `enum` `trait` `impl` `type` `mod` `use` `crate` `extern` |
| 흐름 | `if` `else` `match` `loop` `while` `for` `in` `break` `continue` `return` |
| ownership·visibility | `mut` `ref` `move` `pub` |
| 타입·자신 | `self` `Self` `super` `dyn` `where` `as` |
| 비동기·안전 | `async` `await` `unsafe` |
| 값 | `true` `false` |
| 나중을 위해 예약 | `abstract` `become` `box` `do` `final` `gen` `macro` `override` `priv` `try` `typeof` `unsized` `virtual` `yield` |

꼭 이름으로 써야 하면 `r#`를 붙인다: `let r#type = 1;`
