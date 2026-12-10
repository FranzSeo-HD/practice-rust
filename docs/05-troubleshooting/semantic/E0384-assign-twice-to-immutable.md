# E0384: immutable 변수에 다시 대입

## 에러 메시지

```
error[E0384]: cannot assign twice to immutable variable `x`
```

## 문제가 된 코드

```rust
fn main() {
    let x = 5;
    x = 6;
}
```

## 원인

`let`으로 만든 변수는 기본이 immutable이다.

## 해결 방법

```rust
let mut x = 5;
x = 6;
```

## 같이 나온 경고

`value assigned to 'x' is never read`: 넣은 값을 읽는 곳이 없다는 경고. 에러가 아니며, `println!("{x}");`처럼 값을 사용하면 사라진다.

개념 정리: [변수와 상수](../../01-basics/03-variables.md)
