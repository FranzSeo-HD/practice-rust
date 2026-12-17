# 에러 처리

Rust에는 `try-catch`가 없다. 복구할 수 있는 실패는 `Result`, 복구할 수 없는 버그는 `panic!`.

## panic!

배열 범위 초과 같은 버그에서 발생한다.

## Result와 ? 연산자

실패 가능성이 반환 타입에 드러난다. `?`는 `Err`이면 그 자리에서 반환한다.

```rust
use std::num::ParseIntError;

fn double(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.parse()?;
    Ok(n * 2)
}

fn main() {
    match double("abc") {
        Ok(n) => println!("{n}"),
        Err(e) => println!("실패: {e}"),
    }
}
```

### Result의 정의

`Result`는 `Option`과 같은 generic enum이다. 성공 값과 실패 값의 타입을 각각 지정한다.

```rust
enum Result<T, E> {
    Ok(T),     // 성공: 결과 값
    Err(E),    // 실패: 에러 정보
}
```

### 예제: 나눗셈

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err("Zero Can't divide Number".to_string());   // 실패
    }
    Ok(a / b)                                                  // 성공
}

fn main() {
    match divide(20.0, 0.0) {
        Ok(r) => println!("{}", r),
        Err(m) => println!("{}", m),     // Zero Can't divide Number
    }
    match divide(20.0, 2.0) {
        Ok(r) => println!("{}", r),      // 10
        Err(m) => println!("{}", m),
    }
}
```

- 반환 타입 `Result<f64, String>`: 성공하면 `f64`, 실패하면 `String`
- `return Err(...)`: 중간에 실패를 반환 (마지막 줄이 아니므로 `return`과 `;` 사용)
- `Ok(a / b)`: 마지막 expression이므로 `return`과 `;` 없음
- `match`는 `Ok`와 `Err`를 모두 처리해야 한다. 빠뜨리면 compile 에러

### Option과 Result

| | `Option<T>` | `Result<T, E>` |
|---|---|---|
| 의미 | 값이 있거나 없음 | 성공하거나 실패 |
| variant | `Some(T)`, `None` | `Ok(T)`, `Err(E)` |
| 없는/실패한 이유 | 알 수 없음 | `E`에 담김 |
| 용도 | 검색 결과, 선택 값 | 파싱, 파일, 네트워크, 검증 |
| Java | `Optional<T>` | checked exception, 결과 객체 |

### 자주 쓰는 method

| method | 동작 | 둘 다 지원 |
|---|---|---|
| `unwrap()` | 값을 꺼냄. 없으면 panic | O |
| `expect("msg")` | `unwrap`인데 panic 메시지 지정 | O |
| `unwrap_or(기본값)` | 없으면 기본값 | O |
| `map(\|v\| ...)` | 값이 있을 때만 변환 | O |
| `is_some()` / `is_ok()` | 확인 | 각각 |
| `ok_or(에러)` | `Option` → `Result` | Option |
| `ok()` | `Result` → `Option` (에러 버림) | Result |
| `?` | 없거나 실패면 그 자리에서 반환 | O |

```rust
fn main() {
    // 위의 divide 사용
    let a = divide(10.0, 2.0).unwrap_or(0.0);          // 5
    let b = divide(10.0, 0.0).unwrap_or(0.0);          // 0
    let c = divide(10.0, 2.0).map(|v| v * 2.0);        // Ok(10.0)
    let d: Option<f64> = divide(10.0, 0.0).ok();       // None
    println!("{a} {b} {c:?} {d:?}");
}
```

`unwrap()`은 실패하면 panic이므로 연습이나 test 외에는 `match`, `unwrap_or`, `?`를 사용한다.
