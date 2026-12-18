// generics_impl.rs의 정답. 실행: cargo run --example generics_impl_solution

#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// 1) &self가 없으므로 Point::new(..)로 호출하는 연관 함수
impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

// 2) f64일 때만 존재하는 method. <T>를 선언하지 않는다.
//    impl<T>에 같은 이름이 없어야 충돌하지 않는다.
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    let p = Point::new(1, 2);
    println!("{:?}", p); // Point { x: 1, y: 2 }

    let f = Point::new(3.0, 4.0);
    println!("{}", f.distance_from_origin()); // 5

    // 3-a) Point::new(3, 4).distance_from_origin();
    //      error[E0599]: no method named `distance_from_origin` found for struct `Point<{integer}>`
    //      → 이 method는 impl Point<f64>에만 있다.
    // 3-b) E0592: impl<T>에 같은 이름이 두 번 있으면 중복 정의.
    // 3-c) error[E0425]: cannot find type `T` in this scope
    //      → impl 뒤에 <T>로 선언해야 T를 알 수 있다.
}
