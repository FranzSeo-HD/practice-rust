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

### `impl<T>`와 메서드

위 `Wrapper`처럼 generic struct에 메서드를 붙일 때 `impl<T> 타입<T>` 형태를 쓴다.

```rust
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

fn main() {
    let i = Point { x: 5, y: 10 };       // Point<i32>
    let f = Point { x: 1.1, y: 1.5 };    // Point<f64>
    println!("{} {}", i.x(), f.x());     // 5 1.1
}
```

| 부분 | 의미 |
|---|---|
| `impl<T>` | `T`를 타입 parameter로 **선언**한다. 없으면 `T`를 알 수 없어 에러가 난다. |
| `Point<T>` | 어떤 타입의 구현인지 **사용**한다. 그래서 `T`가 두 번 나온다. |
| `&self` | 호출한 값을 빌려서 읽는다. `p.x()`로 호출한다. (Java의 `this`) |
| `-> &T` | 값을 복사하지 않고 참조로 돌려준다. `T`가 무엇이든 같은 코드다. |

- `&self`가 첫 parameter로 있으면 **메서드**(`p.x()`), 없으면 **연관 함수**(`Point::new(..)`)다. generic 여부와는 무관하다.
- `Point`를 한 번만 정의해도 `Point<i32>`, `Point<f64>` 모두에 같은 메서드가 생긴다.
- 특정 타입에만 메서드를 주려면 `impl Point<f64> { ... }`처럼 쓴다. 이때는 `<T>`를 선언하지 않는다.
- field를 `{:?}`로만 출력하면 "never read" 경고가 난다. `derive(Debug)`는 읽은 것으로 치지 않는다.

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

### override와 overload

Java의 두 개념을 나눠서 본다. **trait의 default method만 override할 수 있고, overload는 없다.**

| | Java | Rust |
|---|---|---|
| override (부모 method 재정의) | `extends` 후 `@Override` | trait의 default method를 `impl Trait for 타입`에서 재정의 |
| overload (같은 이름, 다른 parameter) | 가능 | **불가능** (이름 하나에 method 하나) |
| class 상속 | 가능 | 없음 |

#### 가능한 것: default method override

```rust
trait Speak {
    fn hello(&self) -> String { String::from("hi") }       // default
}
struct Dog;
struct Cat;
impl Speak for Dog {}                                      // default 사용
impl Speak for Cat {
    fn hello(&self) -> String { String::from("meow") }     // override
}

fn main() {
    println!("{} {}", Dog.hello(), Cat.hello());           // hi meow
    let v: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Cat)];
    for s in &v { println!("{}", s.hello()); }             // hi, meow (실행 시점에 결정)
}
```

override한 method에서 default 구현을 `super.hello()`처럼 호출하는 문법은 없다. 필요하면 default 로직을 별도 함수로 빼서 둘 다 호출한다.

#### 불가능한 것 1: overload (E0592)

```rust
struct Calc;
impl Calc {
    fn add(&self, a: i32) -> i32 { a }
    fn add(&self, a: i32, b: i32) -> i32 { a + b }   // E0592 duplicate definitions with name `add`
}
```

한 타입에 같은 이름의 method를 둘 수 없다. parameter 개수나 타입이 달라도 마찬가지다. `add_two`처럼 이름을 나누거나, 선택값은 `Option`으로 받는다.

#### 불가능한 것 2: generic impl과 구체 타입 impl의 이름 충돌 (E0592)

```rust
struct Point<T> { x: T, y: T }
impl<T> Point<T> {
    fn x(&self) -> &T { &self.x }
}
impl Point<f64> {
    fn x(&self) -> &f64 { &self.x }     // E0592 duplicate definitions with name `x`
}
```

`impl<T> Point<T>`는 `Point<f64>`도 포함한다. 그래서 `impl Point<f64>`는 "더 구체적인 버전으로 덮어쓰기"가 되지 않고 **같은 이름이 두 번 정의된 것**이 된다. 호출 쪽에서는 E0034(multiple applicable items)도 난다. 구체 타입 전용 method는 `distance_from_origin`처럼 **다른 이름**으로 만든다.

#### 불가능한 것 3: struct 상속 (문법 에러)

```rust
struct Animal { name: String }
struct Dog: Animal { }     // error: expected `where`, `{`, `(`, or `;` after struct name, found `:`
```

`:`는 `trait Dog: Animal`(trait끼리의 상속)에만 쓴다. struct는 field로 포함(composition)해야 한다.

#### 불가능한 것 4: override 시 시그니처 변경 (E0050)

```rust
trait Speak {
    fn hello(&self) -> String { String::from("hi") }
}
struct Cat;
impl Speak for Cat {
    fn hello(&self, times: i32) -> String { "meow".repeat(times as usize) }
    // E0050 method `hello` has 2 parameters but the declaration in trait has 1
}
```

override는 trait에 선언된 시그니처와 **완전히 같아야** 한다. parameter 개수가 다르면 E0050, 타입이 다르면 E0053이다.

#### 불가능한 것 5: 구현해야 하는 method를 빠뜨림 (E0046)

```rust
trait Speak {
    fn hello(&self) -> String;            // default 없음 → 반드시 구현
}
struct Dog;
impl Speak for Dog {}                     // E0046 not all trait items implemented, missing: `hello`
```

#### 주의: 두 trait의 같은 이름 (E0034)

```rust
trait A { fn name(&self) -> String { "A".into() } }
trait B { fn name(&self) -> String { "B".into() } }
struct S;
impl A for S {}
impl B for S {}

fn main() {
    // S.name();                          // E0034 multiple applicable items in scope
    println!("{} {}", A::name(&S), <S as B>::name(&S));   // A B (trait를 직접 지정)
}
```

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
