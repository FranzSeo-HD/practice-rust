# 제어 흐름

statement와 expression의 구분은 [함수](05-functions.md) 참고. `if`, `match`, `loop`, `{ }` 블록은 값을 돌려주는 expression이다.

## if

조건에 괄호가 필요 없고, 조건은 반드시 `bool`이다.

```rust
fn main() {
    let score = 85;

    if score >= 90 {
        println!("A");
    } else if score >= 80 {
        println!("B");               // B
    } else {
        println!("C");
    }

    let result = if score >= 60 { "pass" } else { "fail" }; // 삼항 연산자 역할
    println!("{result}");            // pass
}
```

값으로 쓸 때는 모든 갈래의 타입이 같아야 하고 `else`가 있어야 한다.

## match

Java의 `switch`에 해당한다. 모든 경우를 처리해야 컴파일된다.

```rust
fn main() {
    let score = 85;

    let grade = match score {
        90..=100 => "A",
        80..=89 => "B",
        70 | 75 => "C",
        _ => "F",                    // 나머지 전부
    };
    println!("{grade}");             // B
}
```

## loop, while, for

| 반복문 | 용도 |
|---|---|
| `loop` | 무한 반복, `break`로 탈출. 값을 돌려줄 수 있음 |
| `while` | 조건이 참인 동안 |
| `for` | 범위나 컬렉션 순회 (가장 많이 씀) |

```rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 3 {
            break count * 10;        // loop의 값
        }
    };
    println!("{result}");            // 30

    let mut n = 3;
    while n > 0 {
        println!("{n}");             // 3 2 1
        n -= 1;
    }

    for i in 1..4 {
        println!("{i}");             // 1 2 3
    }
    for name in ["kim", "lee"] {
        println!("{name}");
    }
    for i in (1..=3).rev() {
        println!("{i}");             // 3 2 1
    }
}
```

`++`, `--`는 없다. `+= 1`, `-= 1`을 사용한다. C 형식의 `for (i = 0; i < n; i++)`도 없다.

### range: `..`와 `..=`

| 표현 | 의미 | 포함되는 값 |
|---|---|---|
| `0..3` | 0 이상 3 **미만** | 0, 1, 2 |
| `0..=3` | 0 이상 3 **이하** | 0, 1, 2, 3 |

시작 값은 항상 포함된다. 끝 값은 `=`가 있을 때만 포함된다.

slice에서는 한쪽을 생략할 수 있다.

```rust
fn main() {
    let arr = [10, 20, 30, 40, 50];
    println!("{:?}", &arr[1..3]);    // [20, 30]
    println!("{:?}", &arr[1..=3]);   // [20, 30, 40]
    println!("{:?}", &arr[..2]);     // 처음부터: [10, 20]
    println!("{:?}", &arr[3..]);     // 끝까지: [40, 50]
    println!("{:?}", &arr[..]);      // 전체
}
```

`3..0`처럼 거꾸로 쓰면 빈 range라서 한 번도 반복하지 않는다. 역순은 `(0..3).rev()`를 사용한다.

`match`의 pattern에서는 `90..=100`처럼 값의 범위를 지정한다.

## 값을 받는 경우

일을 시키면 좌변 없이 쓰고, 값을 고르면 좌변에 받는다.

| 문법 | 받는 값 |
|---|---|
| `if` / `else`, `match` | 갈래의 마지막 값 |
| `loop` | `break 값` |
| `while`, `for` | 없음 (`()`) |

## continue, label, while let, let else

```rust
fn main() {
    // continue: 이번 회차 건너뛰기
    for i in 1..6 {
        if i % 2 == 0 {
            continue;
        }
        println!("{i}"); // 1 3 5
    }

    // label: 바깥 반복문 탈출
    'outer: for i in 1..4 {
        for j in 1..4 {
            if j == 2 {
                break 'outer;
            }
            println!("{i},{j}"); // 1,1
        }
    }

    // while let: 값이 있는 동안
    let mut v = vec![1, 2];
    while let Some(n) = v.pop() {
        println!("{n}"); // 2 1
    }

    // let else: 값이 없으면 바로 빠져나가기
    let Some(first) = [10, 20].first() else {
        return;
    };
    println!("{first}"); // 10
}
```
