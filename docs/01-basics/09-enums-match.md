# 열거형과 패턴 매칭

## enum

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
