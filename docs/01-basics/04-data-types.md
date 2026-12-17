# 데이터 타입

## 스칼라 타입 (정수, 실수, bool, char)

### 정수

`i32`는 **부호 있는(signed) 32비트 정수**. 타입을 안 쓰면 정수의 기본 타입이 된다.

| 비트 | 부호 있음 (음수 가능) | 부호 없음 (0 이상) |
|---|---|---|
| 8 | `i8` | `u8` |
| 16 | `i16` | `u16` |
| 32 | `i32` | `u32` |
| 64 | `i64` | `u64` |
| 128 | `i128` | `u128` |
| 플랫폼 크기 | `isize` | `usize` |

- `i32` 범위: -2,147,483,648 ~ 2,147,483,647
- `u8` 범위: 0 ~ 255

```rust
let a = 5;       // i32 (기본)
let b: u8 = 255; // 타입 지정
let c = 10i64;   // 접미사로 지정
```

### Java와 비교

| 크기 | Java | Rust (부호 있음) | Rust (부호 없음) |
|---|---|---|---|
| 8비트 (1바이트) | `byte` | `i8` | `u8` |
| 16비트 (2바이트) | `short` | `i16` | `u16` |
| 32비트 (4바이트) | `int` | `i32` | `u32` |
| 64비트 (8바이트) | `long` | `i64` | `u64` |

오버플로: Java는 반대쪽 값으로 돌아간다. Rust는 기본 설정의 디버그 빌드에서 panic, 릴리스 빌드에서는 Java처럼 돌아간다.

### 실수

| 타입 | 크기 | Java |
|---|---|---|
| `f32` | 4바이트 | `float` |
| `f64` (기본) | 8바이트 | `double` |

```rust
let a = 3.14;       // f64
let b: f32 = 3.14;
let c = 5.0 / 2.0;  // 2.5
let d = 5 / 2;      // 2 (정수 나눗셈)
```

부동소수점(IEEE 754)이라 오차가 있다. 정밀도는 `f32` 약 7자리, `f64` 약 15~16자리.

```rust
println!("{}", 0.1 + 0.2);        // 0.30000000000000004
println!("{}", 0.1 + 0.2 == 0.3); // false
```

정확한 소수 계산이 필요하면(금액 등) 정수나 `rust_decimal` 크레이트를 사용한다 (Java `BigDecimal` 역할). 정수와 실수는 섞어서 연산할 수 없다.

### bool

`true` 또는 `false`, 1바이트. 숫자를 조건으로 쓸 수 없다.

```rust
let ok = true;
let big = 10 > 5;      // true
let n = ok as i32;     // 1
// if 1 { }            // 에러 E0308
```

### char

유니코드 한 글자, **4바이트** (Java `char`는 2바이트). 작은따옴표를 쓴다. 큰따옴표는 문자열이다.

```rust
let a = 'A';
let k = '가';
let e = '🦀';              // 이모지도 char 하나
let code = a as u32;       // 65
let ch = 66u8 as char;     // 'B'
```

## 타입 추론

타입은 생략하면 컴파일러가 추론하고, `: 타입`으로 지정할 수도 있다. 어느 쪽이든 컴파일 때 확정된다.

```rust
let x = 5;        // 추론: i32
let y: i64 = 5;   // 직접 지정
```

꼭 써야 하는 경우: 함수의 매개변수와 반환값, `const`, 하나로 정할 수 없을 때(`let n: u32 = "42".parse().unwrap();`)

함수 안에서는 추론, 함수 경계에서는 명시.

## 복합 타입 (튜플, 배열)

### 튜플

서로 다른 타입을 묶는다. 길이는 고정이다.

```rust
fn main() {
    let t = (1, "a", true);
    println!("{} {} {}", t.0, t.1, t.2);   // 1 a true

    let (id, name, active) = t;            // 나눠 담기
    println!("{id} {name} {active}");
}
```

### 배열: 초기화

**같은 타입**을 **고정 길이**로 담는다. 타입 표기는 `[타입; 길이]`.

```rust
fn main() {
    let a = [1, 2, 3];                        // 타입 추론: [i32; 3]
    let b: [i64; 3] = [1, 2, 3];              // 타입 지정
    let c = [0; 5];                           // 같은 값 반복: [0, 0, 0, 0, 0]
    let d = ["a", "b"];                       // 문자열 배열
    let e: [i32; 0] = [];                     // 빈 배열
    let f: [i32; 5] = std::array::from_fn(|i| i as i32 * 10); // 계산해서 채우기

    println!("{a:?} {b:?} {c:?} {d:?} {e:?}");
    println!("{f:?}");                        // [0, 10, 20, 30, 40]
}
```

### 배열: 문자열(&str)

```rust
fn main() {
    let a = ["kim", "lee", "park"];                 // [&str; 3]
    let b: [&str; 2] = ["a", "b"];                  // 타입 지정
    let c = [""; 3];                                // 빈 문자열 3개
    let mut d: [&str; 3] = [""; 3];                 // 나중에 채우기
    d[0] = "first";

    let e = [String::from("x"), String::from("y")]; // [String; 2]
    let f: [String; 3] = std::array::from_fn(|_| String::new()); // 빈 String 3개

    println!("{a:?} {b:?}");
    println!("{c:?} {d:?}");
    println!("{e:?} {f:?}");
    println!("{}", a.join(", "));                   // kim, lee, park
}
```

`String`은 `Copy`가 아니라서 `[String::new(); 3]`처럼 반복 초기화할 수 없다. `std::array::from_fn`을 사용한다.

### 배열: 읽기와 수정

```rust
fn main() {
    let mut a = [10, 20, 30];

    println!("{}", a[0]);          // 10 (인덱스는 0부터)
    println!("{}", a.len());       // 3
    a[1] = 25;                     // 수정하려면 mut 필요
    println!("{a:?}");             // [10, 25, 30]

    println!("{:?}", a.get(1));    // Some(25)
    println!("{:?}", a.get(10));   // None
}
```

범위를 벗어난 인덱스는 에러다. 상수 인덱스는 컴파일할 때, 실행 중에 정해지는 인덱스는 panic이 난다. 확실하지 않으면 `get()`을 사용한다.

### 배열: 반복

```rust
fn main() {
    let mut a = [10, 20, 30];

    for x in a {                               // 값
        println!("{x}");
    }
    for (i, x) in a.iter().enumerate() {       // 인덱스와 값
        println!("{i}: {x}");
    }
    for x in a.iter_mut() {                    // 값 수정
        *x *= 2;
    }
    println!("{a:?}");                         // [20, 40, 60]
}
```

### 배열: 자주 쓰는 기능

```rust
fn main() {
    let mut a = [3, 1, 2];

    a.sort();
    println!("{a:?}");                                  // [1, 2, 3]
    println!("{}", a.contains(&2));                     // true
    println!("{:?}", a.iter().max());                   // Some(3)

    let sum: i32 = a.iter().sum();
    let doubled = a.map(|x| x * 2);
    let even: Vec<i32> = a.iter().copied().filter(|x| x % 2 == 0).collect();
    println!("{sum} {doubled:?} {even:?}");             // 6 [2, 4, 6] [2]
}
```

### 배열: 함수에 넘기기와 슬라이스

길이가 타입의 일부라서 `[i32; 3]`과 `[i32; 5]`는 다른 타입이다. 함수 매개변수는 보통 **슬라이스** `&[i32]`로 받아 길이에 상관없이 처리한다.

```rust
fn total(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn main() {
    let a = [1, 2, 3];
    let b = [1, 2, 3, 4, 5];

    println!("{}", total(&a));        // 6
    println!("{}", total(&b));        // 15
    println!("{}", total(&b[1..4]));  // 9 (인덱스 1, 2, 3)
}
```

### 2차원 배열

```rust
fn main() {
    let grid = [[0; 3]; 2];           // 2행 3열
    let m = [[1, 2], [3, 4]];

    println!("{grid:?}");             // [[0, 0, 0], [0, 0, 0]]
    println!("{}", m[1][0]);          // 3
}
```

### 배열과 Vec

| | 배열 `[T; N]` | `Vec<T>` |
|---|---|---|
| 길이 | 고정 (컴파일할 때) | 늘리고 줄일 수 있음 |
| 위치 | 변수가 놓인 곳에 직접 (지역 변수면 stack) | 요소는 heap |
| 용도 | 개수가 정해진 데이터 | 대부분의 목록 |
| Java | 배열 | `ArrayList` |

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    v.push(4);
    println!("{v:?}");                // [1, 2, 3, 4]
}
```

## String과 &str

고정 문자열은 `&str`, 늘리거나 바꿀 문자열은 `String`. 한 글자는 `char`(`'1'`).

```rust
let a = "12332";                       // &str
let b = String::from("12332");         // String

let x: i32 = 12332;
let s = x.to_string();                 // 숫자 → 문자열
let t = format!("{x}번");              // 다른 글자와 합치기
let n: i32 = "12332".parse().unwrap(); // 문자열 → 숫자 (숫자가 아니면 panic)
```

자동 형변환은 없다. `let s: String = 12332;`는 에러(E0308).

### `String::from("...")`의 의미

| 부분 | 의미 |
|---|---|
| `String` | 타입 이름 |
| `::` | 타입에 속한 function을 호출 (Java의 `String.valueOf()`처럼 static method) |
| `from` | 다른 타입의 값으로 새 값을 만드는 function |

`"12332"`는 실행 파일에 들어 있는 읽기 전용 `&str`이다. `String::from`은 이 글자를 heap에 복사해 수정할 수 있는 `String`을 만든다.

`"12332".to_string()`도 결과가 같다.

### String과 &str 비교

| | `String` | `&str` |
|---|---|---|
| 정체 | `Vec<u8>`를 감싼 struct (항상 올바른 UTF-8) | 문자열 데이터를 가리키는 reference (ptr, len) |
| owner | 자기 데이터를 소유 | 남의 데이터를 borrow |
| 위치 | heap | 원본이 있는 곳 (리터럴이면 실행 파일 안) |
| 수정 | `mut`면 가능 (`push_str`) | 불가 |
| 만들기 | `String::from("hi")` | `"hi"` |
| Java | `StringBuilder`에 가까움 | `String`에 가까움 |

`String` ↔ `&str` 관계는 `Vec<T>` ↔ `&[T]`(slice) 관계와 같다. `String`은 `Vec<u8>`에 UTF-8 보장을 더한 것이고, `&str`은 `&[u8]`에 같은 보장을 더한 것이다.

```rust
fn greet(name: &str) {                 // parameter는 &str로 받는다
    println!("hi {name}");
}

fn main() {
    let a = "kim";                     // &str
    let b = String::from("lee");       // String
    let c: &str = &b;                  // String → &str: 복사 없음
    let d: String = a.to_string();     // &str → String: heap 복사

    greet(a);                          // 둘 다 넘길 수 있다
    greet(&b);
    println!("{c} {d}");
}
```

| 상황 | 선택 |
|---|---|
| 읽기만 함, function parameter | `&str` |
| 소유하고 수정, struct field에 저장 | `String` |

소문자 `string`이라는 타입은 없다. `str`은 크기를 알 수 없는 타입이라 단독으로 쓰지 못하고 항상 `&str`로 쓴다.

한글은 한 글자가 3바이트라 `len()`은 바이트 수를 돌려주고, `s[0]` 같은 인덱스 접근은 막혀 있다.

### 리터럴, 슬라이스, String

| | 설명 | 데이터 위치 |
|---|---|---|
| 문자열 리터럴 `"hi"` | 코드에 직접 쓴 문자열. 타입은 `&'static str`, 수정 불가 | 실행 파일의 데이터 영역 |
| 문자열 슬라이스 `&str` | 문자열의 일부 또는 전체를 가리키는 borrow (ptr, len) | 원본이 있는 곳 |
| `String` | 내용을 소유하고 늘릴 수 있는 문자열 | heap |

```rust
fn main() {
    let lit = "hello world";             // 리터럴: 타입은 &str
    let mut s = String::from(lit);       // String: heap에 복사본
    s.push('!');

    let part: &str = &s[0..5];           // 슬라이스: s의 일부를 borrow
    println!("{part} / {s}");            // hello / hello world!

    let k = "가나다";
    println!("{} {}", k.len(), k.chars().count()); // 9 3 (바이트 수, 글자 수)
    println!("{}", &k[0..3]);            // 가
    println!("{:?}", k.get(0..1));       // None (글자 중간)
}
```

- 인덱스는 글자가 아니라 **바이트** 기준이다(UTF-8, 한글은 3바이트). 글자 중간을 자르면 panic이 난다.
- `s[0]`처럼 글자 하나를 꺼낼 수 없다. `s.chars().nth(0)`을 사용한다.
- 함수 매개변수는 `&str`로 받으면 리터럴과 `&String`을 모두 넘길 수 있다.

## 타입 변환

문자열 → 숫자는 `parse()`. Java의 `Integer.parseInt`와 달리 예외가 아니라 `Result`를 돌려준다.

```rust
match "abc".parse::<i32>() {
    Ok(n) => println!("숫자: {n}"),
    Err(e) => println!("변환 실패: {e}"),
}
```

숫자 → 숫자

| 방법 | 예 | 특징 |
|---|---|---|
| `From` | `i64::from(x)` (`x`가 `i32`) | 항상 안전한 방향만 허용 |
| `TryFrom` | `u8::try_from(300)` | 범위를 벗어나면 `Err` |
| `as` | `300_i32 as u8` → `44` | 조용히 잘림 |

## 타입별 메모리 위치

| 코드 | stack | heap |
|---|---|---|
| `let x = 5;` | 값 | - |
| `let a = [1, 2, 3];` | 배열 전체 | - |
| `let t = (1, true);` | 튜플 전체 | - |
| `let s = String::from("hi");` | ptr, len, capacity | 글자 |
| `let v = vec![1, 2, 3];` | ptr, len, capacity | 요소들 |
| `let b = Box::new(5);` | ptr | 값 |

`static`과 문자열 literal은 실행 파일의 데이터 영역에 있다. 최적화에 따라 stack 대신 레지스터만 쓸 수 있다.
