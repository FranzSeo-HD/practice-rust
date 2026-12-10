# E0382: 이동한 값을 다시 사용

## 에러 메시지

```
error[E0382]: borrow of moved value: `a`
```

## 문제가 된 코드

```rust
fn main() {
    let a = String::from("hello");
    let b = a; // 소유권이 b로 이동
    println!("{a} {b}");
}
```

## 원인

`String`은 대입하면 값이 복사되지 않고 소유권이 이동한다. 이동한 뒤의 `a`는 쓸 수 없다.

## 해결 방법

```rust
let b = &a;        // 빌려오기 (보통 이 방법을 먼저 고려)
let b = a.clone(); // 데이터를 복제
```
