<div align="center">

<img src="crates/desk-mate-skin/assets/default_skin/type.gif" alt="Desk Mate 마스코트 타이핑 애니메이션" width="220" />

# Desk Mate

**Rust로 작성한 Windows용 경량·프라이버시 우선 데스크톱 타이핑 컴패니언**  
키보드 타이핑에 맞춰 스프링 물리 효과로 실시간 반응하며, 최대 12마리 멀티 캐릭터와 내장 GUI 스킨 에디터를 제공한다.

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D6?logo=windows&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2021%20Edition-DEA584?logo=rust&logoColor=black)
![License: MIT](https://img.shields.io/badge/license-MIT-2EA043)
![Privacy: Zero Network](https://img.shields.io/badge/network-0%20crates-6F42C1)
![i18n: EN / KO](https://img.shields.io/badge/UI-English%20%7C%20한국어-1F6FEB)

[English](README.md) | **한국어**

</div>

---

## 기본 스킨 애니메이션 미리보기

내장 기본 스킨은 5가지 동작 GIF를 포함하며, 공통 바운딩 박스로 여백을 균일하게 트리밍해 선명한 크기 조절과 흔들림 없는 전환을 지원한다.

| 휴식 (`rest`) | 일반 타이핑 (`type`) | 빠른 타이핑 (`fast`) | 백스페이스 (`back`) | 엔터 (`enter`) |
| :---: | :---: | :---: | :---: | :---: |
| <img src="crates/desk-mate-skin/assets/default_skin/rest.gif" width="120" alt="휴식 애니메이션" /> | <img src="crates/desk-mate-skin/assets/default_skin/type.gif" width="120" alt="일반 타이핑 애니메이션" /> | <img src="crates/desk-mate-skin/assets/default_skin/fast.gif" width="120" alt="빠른 타이핑 애니메이션" /> | <img src="crates/desk-mate-skin/assets/default_skin/back.gif" width="120" alt="백스페이스 애니메이션" /> | <img src="crates/desk-mate-skin/assets/default_skin/enter.gif" width="120" alt="엔터 애니메이션" /> |
| 입력 대기 상태 | 보통 속도 타이핑 | 높은 초당 타수(CPS) | 글자 삭제 시 | 입력 확정 시 |

---

## 커스텀 스킨 & 멀티 캐릭터 미리보기

내장 애니메이션, 손그림 일러스트, 선명한 도트 아트를 한 화면에 함께 띄울 수 있다. 원본 해상도와 비율이 달라도 크기를 자동으로 균형 있게 맞추고, 모든 캐릭터가 타이핑에 맞춰 동시에 반응한다.

<div align="center">
  <img src="docs/assets/showcase_multi_character.gif" width="600" alt="멀티 캐릭터 커스텀 스킨 미리보기: Pixel Frog, Mochi Pup, 기본 로봇" />
</div>

| Pixel Frog (샘플 스킨) | Mochi Pup (샘플 스킨) | 기본 로봇 (내장) |
| :---: | :---: | :---: |
| 32×32 도트 아트 (`pixelArt` + `autoFit`) | 일러스트 PNG (`autoFit`) | 내장 애니메이션 GIF |

> **바로 체험하기**: 첫 실행 시 오리지널 샘플 스킨(`Mochi Pup`, `Pixel Frog`)이 자동으로 준비되어 우클릭 → **`스킨 보관함 열기 (미리보기)...`**에서 썸네일을 보고 한 번에 적용할 수 있다. [`examples/skins/`](examples/skins/README.md)의 `.zip` 파일이나 **`.dmskin` 패키지, 압축을 푼 폴더, PNG/GIF/JPG/WebP 이미지**를 실행 중인 캐릭터 위로 끌어다 놓아도 즉시 설치·적용된다. 저장소의 모든 쇼케이스·샘플 리소스는 MIT 라이선스를 따르는 오리지널 제작물이다.

---

## 스킨 보관함 (Skin Gallery) & 원클릭 적용

우클릭 → **`스킨 보관함 열기 (미리보기)...`**를 열면 72×72 썸네일 카드로 스킨을 보고 클릭 한 번으로 적용·추가·편집·공유(`.dmskin`)·삭제할 수 있다. 첫 실행 시 샘플 스킨(`Mochi Pup`, `Pixel Frog`)이 자동으로 준비되며, 창 안이나 캐릭터 위로 `.dmskin`, `.zip`, 압축을 푼 폴더, PNG/GIF 이미지를 끌어다 놓으면 즉시 설치·적용된다.

<div align="center">
  <img src="docs/assets/showcase_skin_gallery.png" width="740" alt="Desk Mate 스킨 보관함 화면: 썸네일 카드, 드래그 앤 드롭 영역, 체험용 샘플 스킨" />
</div>

---

## 원하는 이미지·GIF를 바로 스킨으로

직접 그린 일러스트, 스프라이트 시트, 애니메이션 GIF가 있다면 내장 **스킨 에디터**에 끌어다 놓고 배경을 자동으로 지울 수 있다. **`선화 틈새 막기`** 기능이 외곽선이 살짝 끊긴 흰색·밝은 캐릭터의 안쪽 색을 지우지 않고 배경만 분리한다.

<div align="center">
  <img src="docs/assets/showcase_bg_removal.png" width="740" alt="내장 스킨 에디터 자동 배경 제거 전후 비교" />
</div>

| 적용 전 | 적용 후 |
| :---: | :---: |
| 흰색 배경 원본 일러스트 | 내장 스킨 에디터 자동 배경 제거 결과 |

---

## 주요 기능

- **실시간 타이핑 반응 & 3축 스프링 물리**
  - 최근 1.2초 슬라이딩 윈도우 기반 초당 타수(CPS) 측정과 히스테리시스로 `휴식`·`일반 타이핑`·`빠른 타이핑`·`백스페이스`·`엔터` 5가지 상태를 전환한다.
  - 찌그러짐(`squash`), 기울기(`tilt`), 점프(`lift`) 3축 감쇠 스프링과 타수 연동 프레임 속도를 적용한다.
- **멀티 캐릭터 지원 (최대 12마리)**
  - 캐릭터마다 스킨, 크기, 쉬는 타이밍, 항상 맨 위, 위치 고정, 화면 좌표를 개별 저장한다.
  - 추가 시 기존 캐릭터와 겹치지 않는 위치를 자동 탐색하며, 트레이 메뉴에서 `모두 제자리로 모으기`·`모두 보이기`·`모두 숨기기`를 실행할 수 있다.
  - `SkinPool`(`Arc`/`Weak`)로 동일 스킨을 쓰는 캐릭터 간 디코딩된 픽셀 버퍼를 공유한다.
  - **시각적 스킨 보관함 (Skin Gallery) & 원클릭 적용**
    - 72×72 썸네일 카드로 설치된 스킨과 샘플 스킨(`Mochi Pup`, `Pixel Frog`)을 한눈에 보고 클릭 한 번으로 `적용`·`추가`·`편집`·`공유(.dmskin)`·2단계 확인 `삭제`를 수행한다.
    - `.dmskin` 패키지, `.zip`, 압축을 푼 폴더(2중 래퍼 자동 제거), 낱장 이미지(PNG/GIF/JPG/WebP/BMP) 드래그 앤 드롭을 모두 지원하며, 동일 이름 스킨 충돌 시 `덮어쓰기 / 새 이름으로 유지 / 취소`를 선택할 수 있다.
  - **`.dmskin` 더블클릭 설치 & 앱 아이콘**
    - 스킨 에디터/보관함에서 `공유 파일 저장 (.dmskin)`으로 패키지를 내보낼 수 있으며, Windows MSI 설치 시 `.dmskin` 파일을 더블클릭하면 실행 중인 인스턴스로 전달되어 즉시 설치·적용된다.
    - 멀티 해상도(`16×16`~`256×256`) Desk Mate 마스코트 아이콘을 EXE 리소스, 에디터 창, 시작 메뉴, MSI 설치 파일에 내장한다.
- **내장 GUI 스킨 에디터 (온디맨드 실행)**
  - 필요할 때만 별도 창으로 열리고, 닫으면 GUI·GPU 메모리를 즉시 해제한다.
  - PNG, JPG, WebP, BMP, 애니메이션 GIF(프레임 자동 분해 및 FPS 제안)를 드래그 앤 드롭이나 파일 선택으로 등록한다.
  - **`선화 틈새 막기` 배경 제거**(Chamfer 거리 변환 + 지오데식 확장)로 외곽선이 살짝 끊긴 흰색·밝은 캐릭터도 몸통 손실 없이 분리하며, 120 ms 디바운스 자동 미리보기, `클릭 구역 지우기`, 지우개/복원 브러시(반경 커서 표시), 테두리 다듬기 옵션을 제공한다.
  - 스프라이트 시트 칸 분할·자동 분리, 바닥 중앙 기준 여백 자르기 및 정렬, 48×48 썸네일 필름스트립, 동작 간 복사, 최대 25단계 되돌리기/다시 실행(`Ctrl+Z`/`Ctrl+Y`), `이 동작 비우기`·`모두 비우기`·`원본 복구`를 지원한다.
  - 원자적 저장 후 실행 중인 바탕화면 캐릭터에 IPC로 즉시 반영(Hot Reload)한다.
- **프라이버시 우선 설계**
  - `Cargo.lock`에 네트워크 크레이트를 일절 포함하지 않는다(CI에서 자동 검증).
  - 전역 키보드 훅(`WH_KEYBOARD_LL`)은 콜백 안에서 입력 신호를 `Enter`/`Backspace`/`Other`로만 분류하며, 입력한 텍스트를 저장·로깅·전송하지 않는다.
- **다국어 지원(한국어·영어)과 쉬운 UI**
  - OS 언어 자동 감지와 앱 재시작 없는 `한국어`/`English` 실시간 전환을 지원한다.
  - 그래픽 전문 용어 대신 쉬운 표현을 기본 라벨로 쓰고, 300 ms 호버 툴팁으로 각 항목을 설명한다.
- **Windows 데스크톱 편의 기능**
  - 포커스를 빼앗지 않고 작업표시줄에 나타나지 않는 투명 레이어드 창(`UpdateLayeredWindow`, `WS_EX_NOACTIVATE`, `WS_EX_TOOLWINDOW`).
  - PerMonitorV2 DPI 인식, 멀티 모니터 이탈 복귀, 단일 인스턴스 실행, `DIBSection` 재사용, 유휴 프레임 스킵, Windows 시작 시 자동 실행 등록/해제.

---

## 설치 방법

GitHub Releases 페이지에서 원하는 방식을 선택해 내려받는다.

- **Windows 설치 파일 (권장)**: `desk-mate-v1.3.0-x64.msi` — 관리자 권한 팝업 없이 사용자 영역(`%LOCALAPPDATA%\Programs\Desk Mate\`)에 설치되며, 안내 마법사·설치 완료 후 바로 실행·바탕화면/시작 메뉴 바로가기·`.dmskin` 더블클릭 파일 연결·앱 아이콘·새 버전 자동 업그레이드를 지원한다.
- **포터블 압축 파일**: `desk-mate-v1.3.0-win64.zip` — 원하는 폴더에 압축을 풀고 `desk-mate.exe`를 바로 실행한다.

> **안내**: 코드 서명이 없는 오픈소스 배포 파일이므로 처음 실행 시 Windows SmartScreen 경고가 뜰 수 있다. **추가 정보 → 실행**을 누르면 정상 실행된다.

## 빠른 시작

1. `desk-mate.exe`를 실행한다(별도 런타임 설치 불필요).
2. 캐릭터를 마우스로 드래그해 원하는 위치로 옮긴다.
3. 캐릭터 또는 작업표시줄 트레이 아이콘(`^`)을 오른쪽 클릭한다.
   - **새 캐릭터 추가**: 내장 기본 캐릭터 또는 `skins/` 폴더의 스킨 선택
   - **스킨 보관함 열기 (미리보기)...**: 썸네일 카드로 설치된 스킨과 샘플 스킨을 보고 클릭 한 번으로 적용·추가·삭제·공유(`.dmskin` 내보내기)
   - **새 스킨 불러오기 (.dmskin / .zip)...**: 공유받은 `.dmskin` 또는 `.zip` 파일을 한 번에 설치·적용 (MSI 설치 시 **`.dmskin` 더블클릭**만으로 설치되며, 캐릭터 위에 `.dmskin`/`.zip`/폴더/이미지를 끌어다 놓아도 적용됨)
   - **스킨 에디터 열기**: GUI에서 직접 스킨 제작·편집 및 `.dmskin` 공유 파일 내보내기
   - **크기**(5단계: `40%`–`180%`, 캐릭터 위 `Ctrl + 마우스 휠` 미세 조절), **휴식 전환 시간**(`0.5초`/`0.8초`/`1.5초`/`3초`), **항상 맨 위에 보이기**, **위치 잠금** 조절
   - **언어 / Language** 실시간 전환(`시스템 기본값`, `한국어`, `English`)
   - **업데이트 확인 (GitHub)...** 메뉴로 최신 릴리스 페이지 바로 열기 (네트워크 크레이트 0개 프라이버시 유지)

> **개발자**: `seobaeksol` · [GitHub](https://github.com/seobaeksol/desk-mate) · `seobaeksol@gmail.com`

---

## 커스텀 스킨 만들기

내장 **스킨 에디터**(권장)로 만들거나, 실행 파일 옆 `skins/<스킨이름>/` 폴더에 이미지와 `skin.json`을 직접 배치할 수 있다.

바로 가져와 체험할 수 있는 오리지널 샘플 스킨(`mochi_pup.zip`, `pixel_frog.zip`)은 [`examples/skins/`](examples/skins/README.md)에 준비되어 있다.  
에디터 사용법, 스킨 보관함, PNG/GIF 파일명 규칙, 폴백 규칙, `skin.json` 전체 옵션은 [커스텀 스킨 가이드 (docs/SKIN_GUIDE.ko.md)](docs/SKIN_GUIDE.ko.md)를 참고한다.

---

## 소스에서 빌드 및 패키징

### 요구 사항

- Windows 10 또는 11 (x86_64)
- Rust stable 툴체인 (`x86_64-pc-windows-msvc`)

### 명령어

```powershell
# 전체 단위·통합 테스트 실행
cargo test --workspace

# 최적화된 릴리스 바이너리 빌드
cargo build --release

# 내장 자체 검증 실행
.\target\release\desk-mate.exe --self-test

# 배포용 ZIP 패키지 생성 (dist/desk-mate-v1.3.0-win64.zip)
pwsh -File scripts/package.ps1

# Windows MSI 설치 파일 생성 (WiX 5 CLI 필요)
pwsh -File scripts/build-msi.ps1
```

---

## 아키텍처

6개 크레이트로 구성한 Cargo 워크스페이스다. `desk-mate-platform`을 제외한 모든 크레이트는 `#![forbid(unsafe_code)]`를 선언한다.

| 크레이트 | 역할 |
| --- | --- |
| `desk-mate-core` | 상태 머신, 1.2초 CPS 윈도우, 3축 스프링 물리, 설정 스키마, 배치 알고리즘, 컴파일 타임 전수 검사 `i18n`(`ko`/`en`) |
| `desk-mate-skin` | `skins/` 탐색, `.dmskin`/`.zip`/폴더/낱장 이미지 스마트 가져오기·내보내기, 썸네일 디코더, 내장 기본·샘플 스킨, `Arc`/`Weak` `SkinPool` |
| `desk-mate-render` | `tiny-skia` 아핀 변환, `Nearest`/`Bicubic` 보간, 프리멀티플라이 BGRA 컴포지팅 |
| `desk-mate-editor` | 온디맨드 `egui`/`wgpu`/`winit` 스킨 보관함(갤러리)·에디터, 틈새 막기 배경 제거, 클릭 구역 지우기, 시트 분할·정렬, 되돌리기/다시 실행, 실시간 미리보기 |
| `desk-mate-platform` | Win32 `unsafe` FFI 격리 및 RAII 안전 래퍼(`LayeredWindow`, `GlobalKeyHook`, `TrayIcon`, `SingleInstanceGuard`, `MessageHost`, 다중 드롭, IPC) |
| `desk-mate-app` | 메인 실행 파일(`desk-mate`, 마스코트 EXE 아이콘 내장), 멀티 캐릭터 조율, 동적 메뉴, `.dmskin` CLI/IPC 처리, `--skin-editor` 및 `--self-test` 모드 |

전체 설계 문서는 [docs/prd/00-overview.md](docs/prd/00-overview.md)에서 확인할 수 있다.

---

## 기여 및 보안

- PR을 열기 전 [CONTRIBUTING.md](CONTRIBUTING.md)를 확인한다.
- 개인정보 보호 원칙과 취약점 제보 절차는 [SECURITY.md](SECURITY.md)에 정리되어 있다.
- 변경 이력은 [CHANGELOG.md](CHANGELOG.md)에서 확인한다.

---

## 라이선스

[MIT License](LICENSE)를 따른다.
