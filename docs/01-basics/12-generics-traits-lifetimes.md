# 제네릭, 트레이트, 라이프타임

## 제네릭

타입을 parameter로 받는 문법이다. `<T>`로 선언하고 Java의 `<T>`와 같은 방식으로 쓴다.

```rust
// function
fn largest<T: PartialOrd + Copy>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// struct
struct Wrapper<T> {
    value: T,
}

// impl: impl 뒤에도 <T>를 선언해야 한다
impl<T> Wrapper<T> {
    fn new(value: T) -> Self {
        Self { value }
    }
    fn get(&self) -> &T {
        &self.value
    }
}

// enum: Option, Result가 이 형태
enum MyOption<T> {
    Some(T),
    None,
}

fn main() {
    println!("{}", largest(3, 7));          // 7
    println!("{}", largest(1.5, 0.5));       // 1.5

    let w = Wrapper::new(String::from("hi"));
    println!("{}", w.get());                 // hi

    let n: Wrapper<i32> = Wrapper::new(10);  // 타입을 직접 지정
    println!("{}", n.get());                 // 10

    let _o: MyOption<i32> = MyOption::Some(1);
}
```

### trait bound

`T`에 아무 제약이 없으면 `T`로 할 수 있는 일이 없다. 비교(`>`)하려면 "`T`는 비교할 수 있어야 한다"고 알려야 하며, 이를 **trait bound**라고 한다. Java의 `<T extends Comparable<T>>`에 해당한다.

```rust
fn largest<T: PartialOrd + Copy>(a: T, b: T) -> T { ... }   // 한 줄 형태

fn largest<T>(a: T, b: T) -> T                               // where 형태 (길어질 때)
where
    T: PartialOrd + Copy,
{ ... }
```

bound 없이 `a > b`를 쓰면 `E0369`(binary operation `>` cannot be applied to type `T`)가 발생한다.

### Java와의 차이

| | Java | Rust |
|---|---|---|
| 방식 | type erasure (실행 시 `Object`) | monomorphization (compile 시 타입별 코드 생성) |
| 원시 타입 | `List<int>` 불가, `Integer` 사용 | `Vec<i32>` 가능 |
| 실행 비용 | boxing 발생 | 없음 (타입마다 코드가 따로 생성됨) |
| 단점 | | 타입이 많으면 binary 크기 증가 |

`Vec<i32>`, `Option<String>`, `HashMap<K, V>`가 모두 generic이다.

## 트레이트

`trait`은 타입이 가져야 할 기능의 약속이다. Java의 `interface`에 해당하며 default method도 가질 수 있다.

```rust
trait Animal {
    fn name(&self) -> String;                       // 구현해야 하는 method
    fn speak(&self) {                               // default method
        println!("{}: ...", self.name());
    }
}

struct Dog;
struct Cat;

impl Animal for Dog {
    fn name(&self) -> String { String::from("dog") }
    fn speak(&self) { println!("dog: 멍멍"); }      // 재정의
}
impl Animal for Cat {
    fn name(&self) -> String { String::from("cat") }   // speak는 default 사용
}

fn main() {
    let list: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];
    for a in &list {
        a.speak();                                  // 실행 시점에 맞는 method 호출
    }
}
```

`Box<dyn Animal>`은 "`Animal`을 구현한 어떤 타입이든" 담는다는 뜻이며, 상속 없이도 다형성을 얻는다.

### 상속이 필요한 경우의 대안

Rust는 OOP를 완전히 버린 것이 아니라 **구현 상속만 뺀** 것이다.

| OOP 요소 | Rust |
|---|---|
| 캡슐화 | 지원 (`pub`, private field) |
| 다형성 | 지원 (`trait` + `dyn`, generic) |
| 인터페이스 상속 | 지원 (`trait Dog: Animal`) |
| 구현 상속 (`extends`) | **없음** |

| 상속을 쓰던 목적 | Rust의 방법 |
|---|---|
| 코드 재사용 | composition (field로 포함), trait의 default method |
| 다형성 | `trait` + `dyn Trait` 또는 generic |
| 공통 기능 | trait 구현 (`derive` 포함) |

```rust
struct Engine { hp: u32 }
struct Car { engine: Engine }          // 상속(Car extends Engine)이 아니라 포함
```

Java에서도 "상속보다 composition을 사용하라"는 원칙이 있는데, Rust는 이를 언어 차원에서 강제하는 셈이다.

## 라이프타임
