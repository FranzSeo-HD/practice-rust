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
