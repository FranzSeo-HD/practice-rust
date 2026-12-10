# 변수와 상수

## let과 mut

러스트의 변수는 **기본이 immutable**이다. 한 번 넣은 값은 바꿀 수 없다.

```rust
let x = 5;
x = 6; // 에러 E0384
```

값을 바꾸려면 `mut`를 붙인다.

```rust
let mut x = 5;
println!("{x}"); // 5
x = 6;
println!("{x}"); // 6
```

- immutable이 기본인 이유: 값이 어디서 바뀌는지 신경 쓸 곳이 줄고, 실수로 바꾸는 것을 컴파일러가 막아 준다.
- `mut`는 값만 바꿀 수 있고 **타입은 못 바꾼다.**

## const

```rust
const MAX: u32 = 100;
```

| | `let` | `const` |
|---|---|---|
| `mut` | 가능 | 불가 |
| 타입 표기 | 생략 가능 | 필수 |
| 값 | 실행 중에 정해져도 됨 | 컴파일할 때 정해져야 함 |
| 선언 위치 | 함수 안 | 어디서나 (전역 가능) |
| 이름 | `snake_case` | `UPPER_SNAKE_CASE` |

```rust
const SESSION_TTL_SECS: u64 = 30 * 60; // 계산식 가능

fn main() {
    println!("{SESSION_TTL_SECS}");    // 1800
}
```

Java의 `static final` 상수에 해당한다.

타입이 필수인 이유: 타입 추론은 함수 안에서만 한다. `const`는 전역에도 두고 여러 곳에서 쓰므로 타입을 명시한다.

### const와 static

| | `const` | `static` |
|---|---|---|
| 메모리 | 고정 위치 없음 (쓰는 곳에 값이 들어감) | 데이터 영역의 고정 주소 하나 |
| 변경 | 불가 | `static mut`는 `unsafe` 필요. `Atomic`, `Mutex`를 권장 |

```rust
const MAX: u32 = 100;
static NAME: &str = "my-app";
```

## shadowing

같은 이름으로 `let`을 다시 쓰면 **새 변수**가 이전 변수를 가린다. 값을 바꾸는 것이 아니라서 `mut`가 필요 없다.

```rust
let y = 5;
let y = y + 1;          // 6
{
    let y = y * 2;      // 이 블록 안에서만 12
    println!("{y}");
}
println!("{y}");        // 6
```

새 변수라서 타입도 바꿀 수 있다.

```rust
let s = "   ";
let s = s.len(); // 3
```

| | `mut` | shadowing |
|---|---|---|
| 하는 일 | 같은 변수의 값 변경 | 같은 이름의 새 변수 |
| 타입 변경 | 불가 | 가능 |
| 이후 상태 | 계속 mutable | `mut` 없으면 immutable |

Java는 지역 변수를 같은 이름으로 다시 선언할 수 없지만 Rust는 된다.

## let과 평가 시점

Rust는 **즉시 평가(eager evaluation)** 다. `let x = calc();`의 `calc()`는 그 줄에서 바로 실행된다.

지연 평가가 필요하면 따로 표현한다.

```rust
let f = || calc();               // 클로저: f()를 호출할 때 계산
let it = (1..4).map(|n| n * 2);  // 이터레이터: 아직 계산 안 함
let v: Vec<i32> = it.collect();  // 여기서 계산
```

## Java `final`과 비교

`final`은 재할당만 막고 객체 내용은 바꿀 수 있다. Rust의 immutable 변수는 내용도 바꿀 수 없다.

```rust
let list = Vec::new();
list.push(1);       // 에러 (E0596)

let mut list = Vec::new();
list.push(1);       // 가능
```

예외: `RefCell`처럼 interior mutability를 위한 타입은 `mut` 없이도 내용을 바꿀 수 있다.
