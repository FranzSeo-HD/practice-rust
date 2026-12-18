// 문제: impl<T>와 메서드 (docs/01-basics/12-generics-traits-lifetimes.md 참고)
// 실행: cargo run --example generics_impl
// 정답: examples/generics_impl_solution.rs

#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// 문제 1) 연관 함수 new를 만드세요. (&self 없음)
// impl<T> Point<T> {
//     fn new(...) -> Self { ... }
// }

// 문제 2) f64 전용으로 원점까지의 거리를 구하는 distance_from_origin을 만드세요.
//         힌트: (x² + y²)의 제곱근. f64의 powi, sqrt 사용
// impl Point<f64> {
// }

fn main() {
    // 문제 1) new로 만들기: Point { x: 1, y: 2 }가 출력되어야 합니다.
    // let p = Point::new(1, 2);
    // println!("{:?}", p);

    // 문제 2) 5가 출력되어야 합니다.
    // let f = Point::new(3.0, 4.0);
    // println!("{}", f.distance_from_origin());

    // 문제 3) 아래 주석을 하나씩 풀어서 어떤 에러가 나는지 읽고, 왜 그런지 설명해 보세요.
    // (a) Point<i32>에서 f64 전용 method 호출
    //     Point::new(3, 4).distance_from_origin();
    // (b) impl<T> 블록에 같은 이름 method를 두 번 정의 (E0592)
    // (c) impl<T> 에서 <T>를 지우고 impl Point<T> 로 쓰기

    let _ = Point { x: 0, y: 0 }; // 문제를 다 풀면 지우세요
}
