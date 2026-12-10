# 배포

Rust는 실행 파일 하나로 빌드된다. **운영 서버에는 Rust나 JVM 같은 런타임을 설치하지 않아도 된다.**

```
cargo build --release     # target/release/<패키지 이름>
```

## 어디서 빌드할까

Windows나 macOS에서 만든 실행 파일은 Linux에서 실행되지 않는다. CI 서버나 컨테이너(Linux)에서 빌드하는 것이 간단하다.

주의: 최신 배포판에서 빌드한 파일은 glibc가 더 낮은 서버에서 실행되지 않을 수 있다. 운영 서버와 같거나 더 오래된 배포판에서 빌드한다.

## Linux 빌드 서버 설정

1. 빌드 도구 설치

```bash
# Ubuntu, Debian
sudo apt update && sudo apt install -y build-essential curl

# RHEL, Rocky, Alma
sudo dnf groupinstall -y "Development Tools"
sudo dnf install -y openssl-devel pkgconf-pkg-config   # OpenSSL을 쓰는 크레이트용

# Fedora (41 이상)
sudo dnf group install -y development-tools
sudo dnf install -y openssl-devel pkgconf-pkg-config
```

> Rocky 등을 **Minimal**로 설치하면 `gcc`가 없다. 설치 후 `gcc --version`으로 확인한다.
> 그룹 이름으로 설치가 안 되면 그룹 ID를 쓴다: `sudo dnf group install -y development`
>
> RHEL 9 계열은 `curl-minimal`이 기본 설치돼 있어 `curl`을 따로 설치하면 패키지 충돌이 날 수 있다.
>
> RHEL 7의 `devtoolset`(이후 `gcc-toolset`)은 **더 최신 GCC**가 필요할 때 쓰는 별도 패키지다.

2. rustup 설치와 환경변수 적용

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
cargo --version
```

## 컨테이너 이미지

```dockerfile
FROM rust:1-trixie AS build
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:trixie-slim
COPY --from=build /app/target/release/practice-rust /usr/local/bin/app
CMD ["app"]
```

빌드 이미지와 실행 이미지의 배포판 버전을 맞춘다. `.dockerignore`에 `target`을 넣는다.

## 정적 링크 (musl)

glibc 버전에 영향받지 않는 실행 파일이 필요할 때 쓴다. C 라이브러리를 쓰는 크레이트는 추가 설정이 필요할 수 있다.

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```
