# 함수

## 매개변수와 반환값

`fn`으로 선언하고 이름은 `snake_case`를 쓴다. 매개변수 타입은 생략할 수 없다. 선언 순서와 상관없이 호출할 수 있다.

```rust
fn main() {
    greet("Kim");
    println!("{}", add(1, 2));      // 3
}

fn greet(name: &str) {              // 반환값 없음
    println!("hello {name}");
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

### 반환 타입 `->`

`->`는 arrow(thin arrow)라고 부르며 뒤에는 **타입**을 쓴다. 생략하면 `()`(unit)이고, Java의 `void`에 해당한다.

| 반환 타입 | 의미 |
|---|---|
| `-> i32` | 정수 |
| `-> (u32, String)` | 튜플 |
| `-> [i32; 3]` | 배열 |
| `-> Vec<String>` | 목록 |
| `-> Option<User>` | 없을 수 있음 |
| `-> Result<User, String>` | 실패할 수 있음 |

### 여러 값 반환과 중간 반환

```rust
fn user() -> (u32, &'static str) {
    (1, "kim")
}

fn abs(n: i32) -> i32 {
    if n < 0 {
        return -n;      // 중간에 빠져나갈 때는 return
    }
    n                   // 마지막 값은 return 없이
}

fn main() {
    let (id, name) = user();
    println!("{id} {name} {}", abs(-5));   // 1 kim 5
}
```

값이 많아지면 튜플보다 `struct`를 반환하는 것이 읽기 좋다.

### 기본값과 오버로딩

Rust에는 매개변수 기본값과 함수 오버로딩이 없다. 이름을 다르게 짓거나 `Option<T>`를 받는다.

## statement와 expression

| | 설명 | 예 |
|---|---|---|
| statement | 동작만 하고 값을 돌려주지 않음 | `let x = 5;` |
| expression | 값을 만들어 냄 | `a + b`, `if`, `match`, `{ }` 블록 |

expression 끝에 `;`를 붙이면 statement가 되어 값이 버려진다.

```rust
fn main() {
    let y = {
        let x = 3;
        x + 1                       // ; 없음: 블록의 값
    };
    let size = if y > 3 { "big" } else { "small" };
    println!("{y} {size}");         // 4 big
}
```

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b;              // 에러 E0308: 값이 버려져 ()가 반환됨
}
```
