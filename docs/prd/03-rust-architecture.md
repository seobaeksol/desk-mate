# Desk Mate PRD: Rust 시스템 아키텍처 및 기술 설계

- **문서 버전**: 1.0
- **상위 문서**: [00-overview.md](00-overview.md)

이 문서는 Desk Mate를 Rust로 구현하기 위한 워크스페이스 구조, 크레이트 경계, 스레드 모델, 렌더링 파이프라인, Win32 FFI 격리 전략을 정의한다.

---

## 1. 아키텍처 개요

Desk Mate는 도메인 로직과 플랫폼 종속 코드를 엄격하게 분리하는 다중 크레이트 Cargo 워크스페이스로 구성한다. 순수 로직(상태 머신, 스프링 물리, 스킨 파서, 배치 알고리즘)은 Win32 API 없이 단위 테스트할 수 있어야 한다.

```mermaid
flowchart TD
    APP["desk-mate-app\n(진입점, 이벤트 루프, 트레이·컨텍스트 메뉴, 다중 인스턴스 조율)"]
    EDITOR["desk-mate-editor\n(내장 GUI 스킨 에디터, GIF 분해, 배경 제거, 스프라이트 시트 분할·트리밍)"]
    CORE["desk-mate-core\n(상태 머신, CPS 계산, 3축 스프링 물리, 설정 스키마, 배치 알고리즘)"]
    SKIN["desk-mate-skin\n(스킨 탐색, PNG/GIF 디코딩, skin.json 파싱, 폴백, Arc/Weak SkinPool)"]
    RENDER["desk-mate-render\n(아핀 변환, 픽셀아트/고품질 보간, 프리멀티플라이 BGRA 컴포지팅)"]
    PLAT["desk-mate-platform\n(Win32 안전 래퍼: 레이어드 창, WH_KEYBOARD_LL, 트레이, 단일 인스턴스, DPI, 자동 실행)"]

    APP --> CORE
    APP --> SKIN
    APP --> RENDER
    APP --> PLAT
    APP --> EDITOR
    EDITOR --> CORE
    EDITOR --> SKIN
    EDITOR --> RENDER
    RENDER --> CORE
    RENDER --> SKIN
    SKIN --> CORE
```

---

## 2. Cargo 워크스페이스 및 크레이트 책임

| 크레이트 | 유형 | 핵심 책임 | 외부 주요 의존성 |
| --- | --- | --- | --- |
| `desk-mate-core` | lib | `Mood` 상태 머신, 1.2초 슬라이딩 윈도우 CPS 계산기, 3축 `Spring` 물리, `InstanceConfig` 및 `AppConfig`(전역 `language` 포함) 직렬화·정제, 비중첩 스폰·정렬 좌표 계산기, 타입 안전 다국어 카탈로그(`i18n`: `Locale`, `TextKey`, `ko`/`en`) | `serde`, `serde_json`, `uuid` |
| `desk-mate-skin` | lib | `skins/` 폴더 스캔, 정규식 파일명 파싱, PNG/GIF 디코딩(RGBA8 → 프리멀티플라이 BGRA8), `skin.json` 파서, 폴백 체인, 내장 스킨 임베딩, 템플릿 내보내기, `SkinPool`(`HashMap<String, Weak<LoadedSkin>>`) | `image`, `gif`, `serde`, `serde_json` |
| `desk-mate-render` | lib | 캐릭터 프레임 2D 아핀 변환(이동·회전·스케일), `NearestNeighbor` / `Bicubic(Bilinear)` 리샘플링, 사전 할당된 BGRA 픽셀 버퍼 컴포지팅 | `tiny-skia` |
| `desk-mate-editor` | lib | 온디맨드 GUI 스킨 에디터 창(Windows 한글/영문 시스템 폰트 로드, 항목별 호버 툴팁), 상태별 이미지·GIF 등록 및 프레임 타임라인, 오프라인 배경 제거(`BackgroundRemover` 트레이트: Flood-Fill·Chroma-Key·경계 페더링·선택적 로컬 ONNX), 스프라이트 시트 슬라이서·자동 트리밍·공통 BBox 정렬, 실시간 미리보기, 스킨 원자적 저장 | `egui` (또는 경량 즉시모드 GUI), `image`, `gif`, `rfd` |
| `desk-mate-platform` | lib | Win32 API `unsafe` 코드 전면 격리 및 안전 래퍼(Safe Wrapper) 제공: `LayeredWindow`, `GlobalKeyHook`, `TrayIcon`, `ContextMenu`, `SingleInstanceGuard`, `MonitorQuery`, `AutoStartRegistry`, `SystemLocaleQuery`(`GetUserDefaultUILanguage`) | `windows` (또는 `windows-sys`) |
| `desk-mate-app` | bin | 단일 인스턴스 초기화, 고해상도 타이머(`timeBeginPeriod(1)`), UI 메시지 루프, 60 FPS 틱 디스패처, 캐릭터 인스턴스·에디터 생명주기 및 메뉴 액션 조율 | 내부 크레이트 5종 |

---

## 3. 스레드 모델 및 이벤트 루프

### 3.1 스레드 구성

Desk Mate는 최소한의 스레드로 결정론적인 상태를 유지한다.

1. **메인 UI 스레드 (STA)**:
   - Win32 메시지 루프(`GetMessageW` / `PeekMessageW` + `DispatchMessageW`)를 실행한다.
   - 모든 캐릭터 창(`HWND`), 전역 키보드 훅(`WH_KEYBOARD_LL`), 시스템 트레이 아이콘, 컨텍스트 메뉴를 소유한다.
   - 약 16 ms 주기(60 FPS) 타이머로 모든 캐릭터의 `tick(now, dt)`와 렌더링을 순서대로 실행한다.
   - 모든 `CharacterInstance` 상태가 메인 스레드에만 존재하므로 별도 뮤텍스 경합이나 레이스 컨디션이 발생하지 않는다.
2. **단일 인스턴스 웨이크업 리스너 스레드 (Background)**:
   - `WaitForSingleObject(wake_event, INFINITE)`로 대기하다가 중복 실행 시그널이 도착하면 메인 스레드의 메시지 전용 창(`HWND_MESSAGE`)에 사용자 정의 메시지(`WM_APP_BRING_BACK`)를 `PostMessageW`로 전달한다.
   - 종료 시 `shutdown_event`를 시그널해 스레드를 안전하게 조인(join)한다.
3. **스킨 에디터 및 이미지 처리 워커 스레드 (On-Demand)**:
   - 사용자가 `스킨 에디터 열기`를 실행할 때만 생성하고, 에디터 창을 닫으면 즉시 종료해 모든 GUI·이미지 버퍼 메모리를 해제한다.
   - 대용량 GIF 분해, 배경 제거(Flood-Fill / Chroma-Key / 선택적 로컬 ONNX 추론), 스프라이트 시트 분할, PNG 인코딩 저장 작업은 백그라운드 워커 스레드에서 비동기 처리해 에디터 UI와 바탕화면 캐릭터의 60 FPS 틱 루프가 끊기지 않게 유지한다.
   - 에디터에서 스킨 저장을 완료하면 메인 스레드에 `WM_APP_SKIN_SAVED(skin_id)` 메시지를 보내 `SkinPool` 무효화와 실시간 새로고침을 트리거한다.

### 3.2 전역 키보드 훅 처리 흐름

```mermaid
sequenceDiagram
    participant OS as Windows 입력 서브시스템
    participant Hook as WH_KEYBOARD_LL 콜백
    participant App as AppController (메인 스레드)
    participant Char as CharacterInstance[1..N]

    OS->>Hook: WM_KEYDOWN / WM_SYSKEYDOWN (vkCode)
    Hook->>Hook: vkCode -> KeyKind(Enter | Backspace | Other) 분류
    Hook->>App: on_key(KeyKind, monotonic_now)
    loop 모든 캐릭터 인스턴스
        App->>Char: handle_key(KeyKind, now)
        Char->>Char: 타임스탬프 추가, 스프링 충격량, 상태 전이
    end
    Hook->>OS: CallNextHookEx 즉시 반환
```

- 훅 콜백 내부에서는 어떠한 파일 I/O, 메모리 대량 할당, 메시지 박스 호출도 수행하지 않는다.
- `KeyKind` 열거형(`Enter`, `Backspace`, `Other`)으로 즉시 변환해 원래 `vkCode` 값을 콜백 바깥으로 내보내지 않는다.

---

## 4. 렌더링 파이프라인 설계

### 4.1 프리멀티플라이 알파 및 DIBSection 재사용

- Win32 `UpdateLayeredWindow`(`AC_SRC_ALPHA`)는 프리멀티플라이 알파(Premultiplied Alpha)가 적용된 32bpp **BGRA** 픽셀 포맷을 요구한다.
- `desk-mate-skin`은 PNG를 디코딩하는 시점에 1회만 RGBA8 → Premultiplied RGBA8(`tiny-skia::Pixmap`)로 변환해 보관한다.
- 각 캐릭터 창(`LayeredWindow`)은 현재 창 크기 `(W, H)`에 맞는 32bpp 탑다운 `DIBSection`(`CreateDIBSection`)과 메모리 `HDC`를 미리 생성해 재사용한다. 창 크기가 바뀔 때만 `DIBSection`을 재생성해 매 프레임 GDI 객체 생성·해제 오버헤드와 핸들 누수를 원천 차단한다.

### 4.2 프레임 컴포지팅 단계

1. `DIBSection` 픽셀 버퍼를 투명(`0x00000000`)으로 초기화한다.
2. 현재 `Mood`와 `frame` 인덱스에 해당하는 스프라이트와 최종 `scale`을 계산한다.
3. 바닥 중앙 피벗 기준으로 아핀 변환 행렬을 조합한다.
   - 이동: `(W / 2.0, H - 10.0 * dpi_scale - lift.x)`
   - 회전: `-tilt.x` (라디안)
   - 비균등 스케일: `(1.0 + squash.x * 0.5, 1.0 - squash.x)`
   - 스프라이트 로컬 원점 보정: `(-draw_w / 2.0, -draw_h)`
4. `tiny-skia`로 `Pixmap`을 변환 렌더링한다(`pixel_art == true`이면 `FilterQuality::Nearest`, `false`이면 `FilterQuality::Bicubic` 또는 `Bilinear`).
5. RGBA → BGRA 채널 스왑(또는 컴포지팅 직후 SIMD 친화적 인플레이스 변환) 후 `UpdateLayeredWindow`를 호출해 화면에 반영한다.

### 4.3 유휴 프레임 스킵 최적화 (Dirty Checking)

- 캐릭터가 `Rest` 상태이고, 스프라이트가 1장뿐이며, 세 스프링의 변위와 속도가 모두 정지 임계값(`|x| < 1e-4 && |v| < 1e-3`) 이내이고, 창 크기·위치·스킨 변경이 없으면 `Draw` 및 `UpdateLayeredWindow` 호출을 건너뛴다.
- 이 최적화로 유휴 상태 CPU 점유율을 1% 미만으로 유지한다.

---

## 5. Win32 `unsafe` FFI 격리 및 안전 래퍼 전략

- `unsafe` 블록은 `desk-mate-platform` 크레이트 내부로 엄격하게 제한한다. 상위 크레이트(`desk-mate-core`, `desk-mate-skin`, `desk-mate-render`, `desk-mate-editor`, `desk-mate-app`)에는 `#![forbid(unsafe_code)]`를 선언한다.
- 모든 Win32 핸들(`HWND`, `HDC`, `HBITMAP`, `HICON`, `HHOOK`, `HANDLE`)은 `Drop` 트레이트를 구현한 RAII 래퍼 타입으로 감싸 자원 누수를 방지한다.
  - `LayeredSurface`: `Drop` 시 `SelectObject` 복원 후 `DeleteObject(HBITMAP)`, `DeleteDC(HDC)` 호출
  - `OwnedIcon`: `Drop` 시 `DestroyIcon(HICON)` 호출 (트레이 아이콘 교체 시 이전 핸들 즉시 해제)
  - `GlobalKeyHook`: `Drop` 시 `UnhookWindowsHookEx(HHOOK)` 호출
  - `SingleInstanceGuard`: `Drop` 시 `CloseHandle` 호출
  - `TimerResolutionGuard`: 생성 시 `timeBeginPeriod(1)`, `Drop` 시 `timeEndPeriod(1)` 호출
- Win32 콜백(`WndProc`, `LowLevelKeyboardProc`) 경계에서는 `std::panic::catch_unwind`로 패닉이 FFI 경계를 넘어 전파(UB)되지 않도록 차단한다.

---

## 6. 국제화(i18n) 아키텍처

- `desk-mate-core::i18n` 모듈에 `Locale`(`Ko`, `En`)과 모든 UI 문자열·호버 툴팁을 망라하는 `TextKey` 열거형을 정의한다.
- 번역 조회 함수(`tr(locale, key) -> &'static str`)는 `match (locale, key)` 전수 검사(Exhaustive Match)로 구현해 특정 언어에서 번역 키가 누락되면 컴파일 단계에서 오류를 발생시킨다.
- 매개변수가 필요한 문구(예: 캐릭터 수, 스킨 이름, 최대 개수 안내)는 전용 포맷 헬퍼로 어순 차이를 자연스럽게 처리한다.
- `desk-mate-platform`은 `GetUserDefaultUILanguage`로 OS 기본 언어를 조회하며, 사용자가 메뉴나 에디터에서 언어를 바꾸면 `AppConfig.language`를 저장하고 트레이 툴팁·동적 메뉴·열려 있는 에디터 UI를 즉시 갱신한다.

---

## 7. 의존성 및 빌드 정책

### 6.1 무네트워크 정책

- `Cargo.toml`과 `Cargo.lock`에 HTTP 클라이언트, 소켓, TLS, DNS 등 네트워크 관련 크레이트(`reqwest`, `hyper`, `ureq`, `tokio-tungstenite` 등)를 포함하지 않는다.
- CI 파이프라인에서 `cargo tree`를 검사해 금지된 네트워크 크레이트 유입을 자동 차단한다.

### 6.2 릴리스 빌드 프로파일

```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
strip = "symbols"
panic = "abort"
```

- Windows GUI 서브시스템(`#![windows_subsystem = "windows"]`)을 지정해 실행 시 콘솔 창이 뜨지 않게 한다.
- 애플리케이션 매니페스트(`app.manifest`)를 빌드 스크립트(`build.rs`)로 리소스 임베딩해 `asInvoker` 권한과 `PerMonitorV2` DPI 인식을 선언한다.
