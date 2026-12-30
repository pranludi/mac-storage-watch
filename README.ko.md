# Mac Storage Watch

[English](README.md) · **한국어**

Mac의 저장 공간이 어디에 쓰이고, 지난번 확인한 뒤 무엇이 늘었는지 살펴보는 로컬 도구입니다. Rust로 파일 메타데이터를 집계하고, 터미널이나 macOS 앱에서 실행해 앱 창이나 브라우저에서 결과를 봅니다.

**현재 단계는 수동 스캔과 로컬 기록입니다.** 검사 대상의 파일을 수정하거나 삭제하지 않습니다. 스캔 결과는 이 Mac에만 저장합니다. 별도 서버, 계정, 외부 Rust 패키지, npm 설치가 필요하지 않습니다.

## 다운로드 및 첫 실행

**[Mac Storage Watch v0.5.0 다운로드](https://github.com/pranludi/mac-storage-watch/releases/download/v0.5.0/Mac-Storage-Watch-v0.5.0-arm64.zip)** · Apple Silicon(M 시리즈) · macOS 13 이상

1. ZIP 파일을 다운로드합니다. 별도 개발 도구는 필요 없습니다.
2. 압축을 풀고 **Mac Storage Watch.app**을 **응용 프로그램** 폴더로 옮긴 뒤 더블클릭합니다.
3. 앱이 열리면 **빠른 스캔 → 스캔 시작 → 보고서 열기**를 선택합니다.

<details>
<summary><strong>macOS에서 앱을 열지 못하게 할 때 · 스크린샷 4장 보기</strong></summary>

v0.5.0은 임시 서명한 빌드로 Apple 공증을 받지 않았습니다. 공식 배포본이 맞고 출처를 신뢰할 때만 진행하세요. 악성 코드가 감지됐거나 파일이 손상됐다는 경고가 나오면 열지 마세요.

**1. 첫 경고에서 ‘완료’를 누릅니다.**

![Apple이 앱의 안전성을 확인할 수 없다는 첫 경고와 하단의 완료 버튼](docs/first-launch/blocked.png)

다운로드한 ZIP이 그대로 있다면 터미널에서 아래 명령을 실행해 [공식 SHA-256 값](https://github.com/pranludi/mac-storage-watch/releases/download/v0.5.0/SHA256SUMS.txt)과 대조하세요. 값이 다르면 중단하세요.

```sh
shasum -a 256 ~/Downloads/Mac-Storage-Watch-v0.5.0-arm64.zip
```

**2. 시스템 설정 → 개인정보 보호 및 보안 → 보안**에서 Mac Storage Watch 옆의 **그래도 열기**를 누릅니다. 위쪽의 앱 허용 범위는 그대로 두세요.

![보안 영역에서 차단된 Mac Storage Watch 옆의 그래도 열기 버튼](docs/first-launch/privacy-security.png)

**3. 확인 창**에서 앱 이름을 다시 확인하고 **그래도 열기**를 누릅니다.

![Mac Storage Watch를 열지 묻는 확인 창 가운데 그래도 열기 버튼](docs/first-launch/confirm.png)

**4. macOS가 인증을 요청하면** Touch ID를 사용하거나 **암호 사용…**을 눌러 시스템 창에서 관리자 인증을 마칩니다.

![Touch ID 또는 관리자 암호를 요청하는 macOS 인증 창](docs/first-launch/authenticate.png)

macOS 버전에 따라 문구와 인증 순서가 달라질 수 있습니다. [Apple의 앱 열기 안내](https://support.apple.com/ko-kr/102445)를 참고하세요.

</details>

## 출발점

빌드 캐시와 개발 도구가 커졌을 때 디스크의 남은 용량만으로는 어느 폴더를 먼저 확인해야 할지 알기 어렵습니다. 이 프로젝트는 한 폴더를 직접 재고, 할당량과 논리 크기를 구분하고, 같은 범위의 두 기록을 비교하는 데서 시작했습니다.

예를 들어 아래에서 프로젝트에 맞는 명령 하나를 골라 빌드 전후에 실행하면 산출물이 차지하는 공간의 변화를 확인할 수 있습니다. 먼저 아래 소스 빌드 절차로 도구를 빌드하고 경로는 자신의 홈 디렉터리를 기준으로 바꾸세요.

```sh
target/release/storage-cli watch Projects/example/target
target/release/storage-cli watch Projects/example/node_modules
```

증감은 직전 기록과 범위가 같을 때만 계산합니다. 같은 폴더의 변화를 보려면 해당 폴더를 연속으로 측정하세요.

## 소스에서 빌드하기

앱과 보고서의 화면 언어는 현재 한국어입니다.

Apple Silicon macOS에서 개발하고 검증하고 있습니다. Rust stable과 macOS Command Line Tools가 필요합니다. 앱은 macOS 13 이상을 대상으로 하며 Swift 컴파일러와 AppKit, 로컬 서명 도구를 사용합니다.

```sh
git clone https://github.com/pranludi/mac-storage-watch.git
cd mac-storage-watch
./desktop/build.sh
open "target/release/Mac Storage Watch.app"
```

1. **빠른 스캔**, **폴더 지정**(홈 상대 경로), **홈 전체 심층 스캔**(추가 확인) 중 하나를 선택합니다. 필요하면 홈 기준 제외 경로를 입력하고 **스캔 시작**을 누릅니다.
2. 전체 항목 수는 탐색이 끝나야 알 수 있어 실제 확인한 항목 수와 경과 시간을 표시합니다. 저장이 시작되기 전에 **취소**를 누르면 새 기록을 남기지 않습니다. 진행 중인 파일시스템 작업이 끝날 때까지 기다릴 수 있습니다.
3. **›** 표시가 있는 폴더를 더블클릭하거나 **폴더 열기**를 누릅니다. 한 쪽에 최대 100개씩 표시합니다. **이전**과 **다음**으로 이동하거나 번호를 입력하고 **쪽 이동**을 누르세요. **상위 폴더**를 누르면 이전 폴더의 원래 쪽으로 돌아갑니다.
4. 측정한 항목을 선택하고 **Finder에서 보기**를 누르면 Finder가 해당 항목을 선택합니다. 파일을 실행하지 않습니다. 경로가 바뀌었다면 다시 스캔하세요.
5. **최근 기록**으로 마지막 스캔을 불러옵니다. **보고서 열기**로 브라우저에서 검색, 정렬, 크기 필터와 이력 비교를 사용합니다. 상세 파일이 없는 구버전 기록은 HTML로 볼 수 있습니다. 더 오래된 보고서는 CLI에서 엽니다.

앱은 로컬 임시 서명으로 빌드합니다. 공증된 설치 파일은 제공하지 않습니다. 명령 한 번으로 앱의 빠른 스캔을 직접 실행하려면 아래와 같이 호출합니다. 환경 변수는 해당 실행에만 전달합니다.

```sh
open -n --env MSW_MANUAL_ACTION=quick "target/release/Mac Storage Watch.app"
```

## CLI

```sh
cargo build --release --offline --locked -p storage-cli
target/release/storage-cli doctor
target/release/storage-cli scan quick
target/release/storage-cli watch .cargo/registry
target/release/storage-cli scan Projects/example Projects/example/target
target/release/storage-cli status
target/release/storage-cli report 0
```

| 명령 | 동작 |
| --- | --- |
| `doctor` | 기본 범위, 제외 목록, 홈 볼륨과 저장 위치 확인 |
| `scan [범위] [제외 경로 ...]` | 파일을 변경하지 않고 측정한 뒤 기록과 HTML 생성 |
| `watch [범위] [제외 경로 ...]` | 한 번 스캔하고 결과를 브라우저에서 열기 |
| `status` | 최근 순으로 로컬 기록 번호 조회 |
| `report [번호]` | 저장된 기록 열기. 기본값은 가장 최근인 0 |

`quick`은 Cargo 캐시, Rust 툴체인, npm 캐시 및 Xcode DerivedData를 확인합니다. `home`은 홈 전체를 탐색합니다. 그 외에는 홈 기준 상대 경로를 지정합니다. CLI 스캔 중에는 Ctrl+C로 취소할 수 있습니다.

## Phase 2 · 읽기 전용 진단

진단 범위를 고르고 **스캔 시작**을 누르면 완료 후 로컬 보고서가 열립니다. 상태 버튼과 검색창으로 결과를 좁힐 수 있습니다. 앱 창에서는 폴더 탐색과 Finder 위치 확인을 계속 사용할 수 있습니다.

| 앱 메뉴 | CLI 범위 | 측정 대상 |
| --- | --- | --- |
| 통합 진단 | `diagnose` | 앱 데이터와 개발·AI 경로를 중복 루트 없이 함께 측정 |
| 앱 잔여물 | `apps` | 설치 앱 목록과 사용자 Library의 8개 영역 |
| 앱 컨테이너 | `containers` | Containers와 Group Containers. macOS 접근 요청 가능성이 있어 별도로 선택 |
| 개발·AI | `dev-ai` | 툴체인, 캐시, 가상 디스크, IDE, 로컬 모델, 세션, 작업 트리, 백업 |
| 프로젝트 빌드 | `project:PATH` | 지정한 홈 상대 프로젝트의 `target`과 `node_modules`만 측정 |

```sh
open -n --env MSW_MANUAL_ACTION=diagnose "target/release/Mac Storage Watch.app"
target/release/storage-cli watch apps
target/release/storage-cli watch dev-ai
target/release/storage-cli watch project:Projects/example
```

**미확인 후보**는 번들 ID처럼 보이는 이름과 일치하는 앱을 찾지 못했다는 의미입니다. 도우미, CLI 또는 다른 위치의 앱이 사용할 수 있습니다. **설치 목록에서 사라짐**은 비교 가능한 두 목록 사이에 ID가 사라졌다는 의미입니다. 두 상태 모두 삭제 가능성을 보장하지 않습니다. 근거와 확신도, 보호 사유, 수정 시각을 확인하세요. 앱에 정리 기능은 없습니다.

Docker 희소 이미지의 할당량과 논리 크기를 구분합니다. 선택적으로 조회하는 로컬 Docker 요약은 디스크 집계와 별도로 표시합니다. IDE 버전 등 하위 행은 상위 합계에 이미 포함됩니다. 진단에서 존재하지 않는 선택 경로는 건너뛰며 크기는 미측정으로 남습니다. [진단 규칙](ARCHITECTURE.ko.md)과 [개인정보 보호 범위](SECURITY.ko.md)를 참고하세요.

## Phase 3 · 저장 공간 변화 추적

앱에서 **변화 추적**을 누르면 기존 기록만 읽어 로컬 보고서를 엽니다. 스캔을 새로 시작하지 않습니다. 명령줄에서도 실행할 수 있습니다.

```sh
open -n --env MSW_MANUAL_ACTION=trends "target/release/Mac Storage Watch.app"
target/release/storage-cli trends
target/release/storage-cli trends --no-open
```

1. 측정 범위를 고릅니다. 기기, 범위, 측정 방식이나 제외 규칙이 다르면 별도 목록으로 표시됩니다.
2. 일별·주별·월별 또는 스캔별을 선택합니다. 브라우저 현지 시간으로 각 기간의 마지막 기록을 사용합니다. 주는 월요일에 시작합니다. 하루치 기록만 있으면 처음에 스캔별로 열립니다.
3. 할당량이나 논리 크기를 고르고 급증 기준을 조절합니다. 기본값은 직전 기간 대비 1,024 MiB 이상 증가입니다. 중간에 기록이 없거나 다른 조건으로만 측정했다면 해당 기간을 건너뛰어 비교하지 않습니다.
4. 행을 눌러 증가한 공통 경로와 하위 항목을 확인합니다. 부분 측정은 전체 급증 판정을 보류합니다. 개별 경로의 증가는 원인 조사에 참고할 단서입니다.

스캔은 수동입니다. 여러 날짜의 추세를 보려면 같은 조건으로 기록을 쌓으세요. `--no-open`은 브라우저를 열지 않고 보고서만 만듭니다.

## Phase 4 · 정리 후보 검토

앱에서 **정리 후보 검토**를 누르고 분석할 스냅샷을 선택합니다. 통합 진단은 여러 도구를 함께 검토할 때, 프로젝트 빌드는 특정 프로젝트의 산출물을 검토할 때 유용합니다. 새 스캔 없이 기존 기록으로 계산합니다.

```sh
open -n --env MSW_MANUAL_ACTION=review "target/release/Mac Storage Watch.app"
target/release/storage-cli review
target/release/storage-cli review --no-open
```

- **후보**에서 재다운로드, 재빌드, 오프라인 사용 위험을 읽고 직접 선택하세요. **선택**에서 검색 필터에 가려진 항목도 확인할 수 있습니다. 검색어를 지우면 전체 선택 목록이 보입니다.
- **보류**는 측정이나 소유자 확인이 더 필요한 항목입니다. **보호**에는 모델, 세션, 가상 디스크, 백업 등 보존할 데이터가 포함됩니다. 두 목록은 합계에서 제외합니다.
- **예상 확보 용량**은 0부터 선택한 경로의 중복을 제거한 할당량까지의 참고 범위입니다. 논리 크기는 별도로 표시합니다. 공유 블록, 스냅샷, 캐시 재생성으로 실제 확보량은 달라질 수 있습니다.
- **선택 초기화**를 누르거나 다른 기록을 선택하면 선택이 해제됩니다. 삭제나 정리 명령은 제공하지 않습니다.

### 파일 검토와 AI 에이전트 활용

v0.4.0을 사용 중이라면 **정리 후보 검토**에서 도구 종류, 대략적인 할당량, 위험도만 아래 요청문에 붙여 넣으세요. 원본 보고서와 경로는 개인용입니다.

```text
제공한 요약만 읽기 전용으로 분석해 주세요. 명령 실행, 파일 접근·변경, 외부 전송은 하지 마세요.
각 후보를 검토 가능, 확인 필요, 보존으로 분류하고 근거와 위험을 표로 작성하세요.
활성 작업, 오프라인 사용, 재다운로드 가능성을 확인할 질문과 도구 자체의 관리 방법을 알려 주세요.
근거가 부족하면 보류하고 삭제 명령은 제안하지 마세요. 할당량은 실제 확보량과 다를 수 있습니다.
예시 | 빌드 캐시 | 500 MiB | 중간
```

**v0.5.0에서 추가된 기능** · 새 **통합 진단** 또는 **개발·AI** 스캔 후 **정리 후보 검토**에서 다음을 확인하세요.

1. **패키지 파일 검토**를 펼치면 오류와 제외가 없는 Gradle 의존성 캐시의 JAR 및 Cargo의 crates.io 캐시 아카이브를 각각 할당량 상위 20개까지 표시합니다. 링크 수가 1인 일반 파일만 포함합니다. 이 용량은 이미 상위 합계에 포함됩니다.
2. 후보를 선택하고 **AI 에이전트 검토 요청 → 요청문 전체 선택 → ⌘C**로 요약을 복사하세요. 경로와 파일명은 빠지지만 도구와 용량도 민감할 수 있으니 공유 전에 검토하세요. 앱은 AI 서비스에 접속하지 않습니다.

파일 크기나 수정 시각만으로 미사용 여부를 확인할 수 없습니다. 개별 의존성 파일은 직접 지우지 말고 도구의 캐시 관리 정책을 먼저 확인하세요.

## v0.6.0 소스 빌드 · JetBrains 정밀 진단

1. **JetBrains 정밀 진단 → 스캔 시작**으로 새 기록을 만드세요. 통합 진단, 앱 잔여물, 개발·AI 스캔도 같은 위치를 방문하면 정밀 분석합니다. 과거 기록에는 새 근거가 없습니다.
2. **정리 후보 검토 → 플러그인**에서 버전별 용량, 설치·실행 근거와 최신 파일 수정 시각을 확인하세요. **JetBrains** 탭에서는 설정, 작업 기록, 드라이버와 공유 구성요소도 확인할 수 있습니다.
3. 진단과 정리 검토의 **이전 / 페이지 / 다음**은 목록 위에 있습니다. 한 페이지의 항목은 모두 펼쳐지며 별도의 목록 스크롤은 없습니다. **페이지당 → 전체**를 선택하면 검색 결과 전체를 한 페이지에서 볼 수 있습니다. 긴 목록은 웹페이지를 내려서 확인하세요.
4. **AI 검토만**은 판정 보류 사유를 요청문에 추가합니다. 예상 확보량은 늘지 않습니다. 요청문에서 도구 유형, 용량, 미변경 기간과 설치 근거를 검토한 뒤 필요한 경우에만 복사하세요.

동일 버전이 설치돼 있거나 관련 실행 흔적이 있으면 보호합니다. 설치 목록이 불완전하거나 확인에 실패하면 보류합니다. 측정이 완전하고 설치 및 실행 근거를 대조한 결과 동일 버전을 찾지 못한 경우에만 90일 이상 미변경 플러그인을 검토 후보로 표시합니다. 직접 만든 플러그인과 설정은 복구하기 어려울 수 있습니다. 삭제 기능은 없습니다.

```sh
open -n --env MSW_MANUAL_ACTION=jetbrains "target/release/Mac Storage Watch.app"
target/release/storage-cli watch jetbrains
target/release/storage-cli review
```

## 읽을 때 주의할 점

- **미측정**은 0바이트와 다릅니다. 필수 경로 부재나 접근 거부가 있으면 부분 결과로 표시합니다.
- **할당량**은 파일시스템이 보고한 블록 기반 추정치입니다. APFS의 복제, 공유 블록과 스냅샷 때문에 실제 회수 가능량과 다를 수 있습니다.
- **목록 생략**은 HTML 요약에서 일부 상세 행을 생략했다는 뜻입니다. 측정된 크기는 합계에 반영됩니다. 앱에서 최근 기록을 열면 전체 목록을 볼 수 있습니다.
- **개인정보**가 포함될 수 있는 JSON, HTML과 상세 파일은 `~/Library/Application Support/MacStorageWatch-Rust/`에 저장합니다. 원본 보고서와 화면 캡처를 공개 이슈에 첨부하지 마세요.

## 최종 목표

저장 공간이 늘어난 시점과 원인을 장기간 추적하고, 여러 기기의 변화를 최소한의 정보로 비교하며, 사용자가 근거를 보고 안전하게 관리할 수 있도록 하는 것이 목표입니다. 자동 정리나 원격 명령 실행은 현재 제공하지 않습니다.

[개발 단계와 완료 기준](ROADMAP.ko.md) · [구현 구조](ARCHITECTURE.ko.md) · [보안과 개인정보](SECURITY.ko.md) · [검증 방법](docs/verification.ko.md)

## 변경 사항 제출

작업 브랜치에서 `main`을 대상으로 Pull Request를 엽니다. 예시와 검증 결과에는 합성 데이터를 사용하세요.
