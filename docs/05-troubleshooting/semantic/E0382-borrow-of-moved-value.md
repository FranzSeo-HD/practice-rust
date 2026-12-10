# E0382: move된 값을 다시 사용

## 에러 메시지

```
error[E0382]: borrow of moved value: `a`
```

## 문제가 된 코드

```rust
fn main() {
    let a = String::from("hello");
    let b = a; // ownership이 b로 move
    println!("{a} {b}");
}
```

## 원인

`String`은 대입하면 값이 복사되지 않고 ownership이 move된다. move한 뒤의 `a`는 쓸 수 없다.

## 해결 방법

```rust
let b = &a;        // borrow (보통 이 방법을 먼저 고려)
let b = a.clone(); // 데이터를 복제
```
