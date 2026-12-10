# 시작하기

Rust는 `rustup`(설치·버전 관리 도구)으로 설치한다. `rustc`(컴파일러)와 `cargo`(빌드 도구)가 함께 설치된다.

개발 PC는 Windows와 macOS 기준이다. Linux 서버 빌드와 배포는 [배포](../06-architecture/04-deployment.md) 참고.

## 설치: Windows

1. C++ 빌드 도구 설치: [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)에서 **"C++를 사용한 데스크톱 개발"** 선택 (링커가 필요)
2. rustup 설치 (둘 중 하나)
   - PowerShell: `winget install Rustlang.Rustup`
   - [rustup.rs](https://rustup.rs)에서 `rustup-init.exe` 다운로드 후 실행
3. 터미널(VSCode 포함)을 껐다가 다시 연다.

## 설치: macOS

1. 빌드 도구 설치: `xcode-select --install`
2. rustup 설치

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

3. 현재 터미널에 환경변수 적용

```bash
. "$HOME/.cargo/env"
```

## 설치 확인

```
rustc --version
cargo --version
rustup --version
```

## 환경변수 확인

`PATH`에 cargo의 `bin` 폴더가 있어야 한다.

| | Windows | macOS |
|---|---|---|
| bin 폴더 | `%USERPROFILE%\.cargo\bin` | `$HOME/.cargo/bin` |
| `CARGO_HOME` 기본값 | `%USERPROFILE%\.cargo` | `$HOME/.cargo` |
| `RUSTUP_HOME` 기본값 | `%USERPROFILE%\.rustup` | `$HOME/.rustup` |

`CARGO_HOME`, `RUSTUP_HOME`은 설치 위치를 바꿀 때만 설정한다. 비어 있으면 기본값을 쓴다.

Windows (PowerShell)

```powershell
$env:Path -split ';' | Select-String cargo   # PATH에 있는지
Get-Command rustc, cargo, rustup             # 실행 파일 위치
echo $env:CARGO_HOME $env:RUSTUP_HOME
```

macOS

```bash
echo "$PATH" | tr ':' '\n' | grep cargo
which rustc cargo rustup
echo "$CARGO_HOME" "$RUSTUP_HOME"
```

PATH에 없으면

- Windows: "시스템 환경 변수 편집" → 사용자 변수 `Path`에 `%USERPROFILE%\.cargo\bin` 추가 후 터미널 재시작
- macOS: `~/.zshrc`에 `. "$HOME/.cargo/env"` 추가

## 회사 네트워크 (프록시)

다운로드가 실패하면 프록시를 설정한다. 주소는 사내 값으로 바꾼다.

```powershell
$env:HTTPS_PROXY = "http://proxy.example.com:8080"   # Windows
```

```bash
export HTTPS_PROXY="http://proxy.example.com:8080"   # macOS
```

## 업데이트와 삭제

```
rustup update
rustup self uninstall
```

## 첫 프로젝트

```
cargo new hello
cd hello
cargo run
```

## main 함수와 println!

### main 함수

프로그램은 `main` 함수에서 시작한다. Java와 달리 클래스로 감싸지 않는다.

```rust
fn main() {
    println!("Hello, world!");
}
```

| | Java | Rust |
|---|---|---|
| 진입점 | `public static void main(String[] args)` | `fn main()` |
| 출력 | `System.out.println(...)` | `println!(...)` |
| 파일 | `Main.java` | `src/main.rs` |

- 함수는 `fn`으로 선언한다.
- 문장 끝에는 `;`를 붙인다.
- 실행 인자는 매개변수가 아니라 `std::env::args()`로 받는다.

### println!

`println!`처럼 끝에 `!`가 붙으면 function이 아니라 **macro**다.

```rust
fn main() {
    let name = "Kim";
    let age = 20;

    println!("{name}님은 {age}살");        // 변수 이름을 바로 넣기
    println!("{}님은 {}살", name, age);    // 순서대로 넣기
    println!("내년에는 {}살", age + 1);    // 계산식은 뒤에 따로
    println!("{:?}", (name, age));         // 디버그 출력: ("Kim", 20)
    println!("{:.2}", 3.14159);            // 소수점 2자리: 3.14
    println!("{:05}", 42);                 // 0으로 채우기: 00042
}
```

`{age + 1}`처럼 중괄호 안에 계산식은 쓸 수 없다.

| macro | 동작 |
|---|---|
| `println!` | 출력 후 줄바꿈 (stdout) |
| `print!` | 줄바꿈 없이 출력 |
| `eprintln!` | 에러 출력 (stderr) |
| `format!` | 출력하지 않고 `String`을 만듦 |
