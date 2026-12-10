# 소유권

## 소유권 규칙과 이동(move)

## 참조와 빌림(borrow)

함수에 값을 어떻게 넘길지 코드에 적는다.

```rust
fn take(v: Vec<i32>) {}                      // 소유권 이동 (move)
fn read(v: &Vec<i32>) {}                     // 빌림: 읽기만
fn change(v: &mut Vec<i32>) { v.push(1); }   // 빌림: 수정 가능

fn main() {
    let mut list = Vec::new();
    read(&list);
    change(&mut list);
    take(list);
    // read(&list); // 에러 E0382: 이미 넘겼음
}
```

`i32`처럼 `Copy`인 타입은 복사돼서 원본을 계속 쓸 수 있다.

참고: Java는 항상 Call by Value이고, 객체는 참조값이 복사된다.

## 슬라이스
