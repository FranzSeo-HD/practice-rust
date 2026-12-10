# 클로저와 이터레이터

## 클로저

## 이터레이터

Java의 Stream에 해당한다. `.iter()`로 시작해 `filter`, `map`을 연결하고 `collect`로 모은다.

```rust
fn main() {
    let names = vec!["kim", "lee", "park"];

    // 향상된 for
    for name in &names {
        println!("{name}");
    }

    // Java Stream 스타일
    let result: Vec<String> = names
        .iter()
        .filter(|n| n.len() > 3)
        .map(|n| n.to_uppercase())
        .collect();
    println!("{result:?}"); // ["PARK"]

    // forEach, 인덱스 포함
    names.iter().enumerate().for_each(|(i, n)| println!("{i}: {n}"));
}
```
