# 로컬 검증

[English](verification.md) · **한국어** · [한국어 안내서](../README.ko.md)

저장소 최상위에서 실행합니다. Node.js는 보고서의 자바스크립트 테스트에만 사용하며 별도 모듈 설치는 없습니다.

```sh
cargo fmt --check
cargo clippy --workspace --offline --all-targets -- -D warnings
cargo test --workspace --offline --locked
node desktop/test.mjs
./desktop/build.sh
codesign --verify --deep --strict "target/release/Mac Storage Watch.app"
```

Rust 테스트는 희소 파일, 하드링크, 심볼릭 링크, 공백과 유니코드, 권한 거부, 누락된 경로, 취소, 동시 실행 잠금, 이력과 문자열 이스케이프를 검사합니다. 마운트 판정은 모의 장치 번호로 검사합니다.

## 실제 앱 확인

1. 앱을 열고 빠른 스캔을 선택합니다. 명령으로 동일한 경로를 확인할 때는 README의 수동 실행 옵션을 사용합니다.
2. 브라우저에 열린 파일의 디렉터리와 CLI `status`의 최신 기록 ID가 일치하는지 확인합니다.
3. `snapshot.json`의 `total`과 화면에 표시된 할당량, 논리 크기, 파일 수 및 오류 수를 비교합니다. 볼륨 여유 공간은 스캔 시점의 값입니다.
4. 폴더를 세 단계 이상 열고 상위 폴더와 전체 보기로 복귀합니다. 경로 부재는 미측정으로 나타나야 합니다.
5. 동일한 폴더를 연속으로 두 번 측정하고 비교 값을 확인합니다. 범위가 달라지거나 오류가 발생하면 비교할 수 없어야 합니다.
6. 앱을 닫은 뒤 최근 보고서를 열어 결과가 남아 있는지 확인합니다.

실제 경로와 측정값은 저장소에 기록하지 않습니다.
