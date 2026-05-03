# 기술 선택 문서

## 목적

Typing Animal의 기술 스택을 선택할 때 기준과 1차 권장안을 명확히 합니다. 이 문서는 구현 전에 "어떤 기술로 시작할지"를 결정하기 위한 문서입니다.

## 프로젝트 제약

- Windows 전용 데스크톱 앱
- 설치 없이 실행 가능한 포터블 `.exe`
- 기본 앱은 인터넷 없이 동작
- 본체 창은 128x128 고정
- 에셋 원본은 512x512 투명 PNG이며 128x128 창에 맞춰 표시
- always-on-top 투명 오버레이
- 작업표시줄 아이콘 필요
- 전역 키보드 입력 감지 필요
- 키 입력 내용은 절대 저장하지 않음
- RAM 사용량 최대 250MB 목표
- AI 모델은 본체 앱에 내장하지 않음

## 1차 권장안

확정 기술은 `Rust + Win32 API`입니다.

이유:

- 포터블 실행 파일과 가벼운 메모리 사용 목표에 잘 맞습니다.
- Windows 투명 창, always-on-top, low-level input hook 같은 OS 기능을 직접 다루기 좋습니다.
- Electron보다 훨씬 가볍습니다.
- 앱 본체를 작게 유지하고 AI 기능을 외부 API/로컬 서버 모듈로 분리하기 좋습니다.

## 후보 비교

| 후보 | 장점 | 단점 | 판단 |
| --- | --- | --- | --- |
| Rust + Win32 API | 가볍고 빠름, 포터블 `.exe`에 적합, Win32 기능 직접 제어 가능 | 초기 구현 난도가 높음, UI 생산성이 낮을 수 있음 | 1순위 |
| C# WPF | Windows 데스크톱 UI 생산성이 좋음, 설정창 구현 쉬움 | self-contained 배포 크기가 커질 수 있음, 메모리 사용량 확인 필요 | 2순위 |
| C# WinUI | 현대적인 Windows UI, 생산성 좋음 | 포터블/런타임/배포 제약 확인 필요 | 검토 후보 |
| Tauri | Rust 기반, 웹 UI 활용 가능 | 128x128 투명 오버레이와 전역 입력 구현은 추가 검증 필요 | 보류 |
| Electron | UI 생산성 좋음 | RAM 250MB 목표와 충돌 가능성 큼 | 기본 선택 금지 |

## 권장 아키텍처

```mermaid
flowchart TD
    A["App Entry"] --> B["Main Window"]
    A --> C["Global Keyboard Input"]
    A --> D["Settings Store"]
    B --> E["Renderer"]
    C --> F["Animation State Machine"]
    F --> E
    D --> B
    D --> F
    G["Settings Window"] --> D
    G --> H["Secret Store"]
    I["AI Asset Module"] --> J["Provider: Replicate"]
    I --> K["Provider: Hugging Face"]
    I --> L["Provider: ComfyUI Local"]
```

핵심 모듈:

- `main_window`: 128x128 투명 always-on-top 창
- `asset_renderer`: 512x512 원본 PNG를 128x128 창에 표시
- `input`: 전역 키보드 입력 감지
- `animation`: 상태 머신과 프레임 전환
- `assets`: 에셋 로딩/fallback/검증
- `settings`: `settings.json` 읽기/쓰기
- `secret`: DPAPI 또는 Credential Manager 기반 API 키 저장
- `settings_window`: 360x480 설정 UI
- `ai`: P7 이후 붙이는 선택형 온라인 생성 모듈

## Rust 선택 시 검증할 항목

- 투명 창 구현 난도
- 작업표시줄 아이콘 표시
- hover hit-test
- 마우스 드래그 이동
- 전역 키보드 hook 안정성
- DPI 스케일링 대응
- PNG 렌더링 품질
- Windows DPAPI 연동
- self-contained 빌드 크기
- 30분 실행 메모리 안정성

## C# 선택 시 검증할 항목

- self-contained 배포 크기
- 실제 RAM 사용량
- 투명 always-on-top 창 구현 안정성
- 전역 키보드 hook 구현
- DPI 스케일링 대응
- 작업표시줄 아이콘 클릭 동작
- DPAPI/Credential Manager 연동

## 선택을 바꿔야 하는 경우

다음 중 하나라도 Rust에서 지나치게 어려우면 C# WPF로 전환을 검토합니다.

- 투명 창과 hover 클릭 처리가 지나치게 불안정함
- 설정 UI 구현 비용이 과도하게 커짐
- DPI/다중 모니터 대응이 너무 오래 걸림
- 개발 속도가 MVP 검증을 방해함

단, Electron으로 전환하려면 RAM 250MB 목표와 AGENTS.md 불변 조건을 다시 검토해야 하므로 사용자 확인이 필요합니다.

## 최종 결정

```text
Decision: Rust + Win32 API로 진행한다.
Fallback: P0에서 핵심 UI 구현 리스크가 크면 C# WPF self-contained를 비교 검증한다.
Rejected by default: Electron.
```

## 완료 기준

P0 기술 검증에서 Rust 기반 프로토타입이 다음을 만족하면 Rust로 P1 구현에 들어갑니다.

- 128x128 투명 always-on-top 창 표시
- 작업표시줄 아이콘 표시
- hover 버튼 표시
- 드래그 이동
- 전역 키보드 입력 감지
- 키 입력 내용 미저장
- 5분 실행 RAM 250MB 이하
