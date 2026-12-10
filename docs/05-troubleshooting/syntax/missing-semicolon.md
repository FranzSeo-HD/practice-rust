# 세미콜론 누락

## 에러 메시지

```
error: expected `;`, found `println`
```

## 문제가 된 코드

```rust
fn main() {
    let x = 5
    println!("{x}");
}
```

## 원인

`let` 문장 끝에는 `;`가 필요하다.

## 해결 방법

```rust
let x = 5;
```
