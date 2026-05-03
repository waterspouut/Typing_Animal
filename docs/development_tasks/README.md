# 상세 개발 작업 목록

이 디렉토리는 `DEVELOPMENT_FLOW.md`의 P1부터 P8까지를 실제 구현 가능한 작은 작업 단위로 쪼갠 문서 모음입니다.

개발 전에는 반드시 루트의 `AGENTS.md`를 먼저 읽어야 합니다. 이 디렉토리의 문서와 `AGENTS.md`가 충돌하면 `AGENTS.md`를 우선합니다.

## 문서 목록

| 단계 | 문서 | 목표 |
| --- | --- | --- |
| P1 | [Windows 앱 셸](./P1_windows_app_shell.md) | 128x128 투명 최상단 창, 작업표시줄, hover 버튼, 드래그 이동 |
| P2 | [전역 키보드 입력 감지](./P2_global_keyboard_input.md) | 키 입력 내용 저장 없이 시간/횟수만 감지 |
| P3 | [애니메이션 상태 머신](./P3_animation_state_machine.md) | typing, idle, nod_off, sleep 상태 전환 |
| P4 | [로컬 저장/설정 기반](./P4_local_storage_settings.md) | 실행 파일 위치 기준 assets/config 저장 구조 |
| P5 | [설정 UI](./P5_settings_ui.md) | 360x480 최상단 설정창, 동물 선택, API 키 관리 |
| P6 | [패키징/품질 검증](./P6_packaging_quality.md) | 오프라인 MVP 배포 가능 상태 검증 |
| P7 | [AI 에셋 생성](./P7_ai_asset_generation.md) | 사용자 사진 기반 7장 PNG 생성 |
| P8 | [후순위 연출/확장](./P8_future_extensions.md) | 빠른 타이핑 특수 연출, 동물 추가, 공유 기능 |

## 선행 조건

P1을 시작하기 전에 P0 기술 검증이 끝나 있어야 합니다.

P0에서 확인해야 할 것:

- 128x128 투명 창을 만들 수 있음
- always-on-top이 안정적으로 동작함
- 작업표시줄 아이콘을 표시할 수 있음
- 다른 앱에서 발생한 키 입력을 감지할 수 있음
- 키 입력 내용 없이 시간/횟수만 다룰 수 있음
- 5분 실행 기준 RAM 250MB 이하 가능성이 있음

## 전체 의존성

```mermaid
flowchart TD
    P0["P0. 기술 검증"] --> P1["P1. Windows 앱 셸"]
    P1 --> P2["P2. 전역 키보드 입력 감지"]
    P2 --> P3["P3. 애니메이션 상태 머신"]
    P3 --> P4["P4. 로컬 저장/설정 기반"]
    P4 --> P5["P5. 설정 UI"]
    P5 --> P6["P6. 패키징/품질 검증"]
    P6 --> P7["P7. AI 에셋 생성"]
    P7 --> P8["P8. 후순위 연출/확장"]
```

## 개발 원칙

- AI 기능보다 오프라인 코어 앱을 먼저 완성합니다.
- 각 단계는 독립적으로 검증 가능한 완료 기준을 가져야 합니다.
- 입력 내용은 어떤 단계에서도 저장하거나 출력하지 않습니다.
- 실행 파일 위치 기준 저장 원칙을 유지합니다.
- 시스템 폴더로 몰래 fallback 저장하지 않습니다.
- 본체 앱의 가벼움과 오프라인 동작을 AI 기능 때문에 희생하지 않습니다.

## 추천 브랜치/커밋 단위

처음 개발할 때는 아래 정도의 단위로 나누면 좋습니다.

1. `p1-window-shell`
2. `p2-keyboard-input`
3. `p3-animation-state-machine`
4. `p4-local-storage`
5. `p5-settings-ui`
6. `p6-packaging`
7. `p7-ai-assets`
8. `p8-polish`

각 브랜치 또는 커밋은 "실행 가능한 상태"를 유지하는 것이 좋습니다.

## 단계별 산출물

| 단계 | 주요 산출물 |
| --- | --- |
| P1 | 투명 최상단 본체 창, 작업표시줄 아이콘, hover 버튼 |
| P2 | 전역 키보드 입력 이벤트 카운터, 개인정보 안전 입력 모델 |
| P3 | 상태 머신, 프레임 교체 애니메이션, fallback 에셋 처리 |
| P4 | `assets/`, `config/`, `settings.json`, 쓰기 권한 검사 |
| P5 | 설정 창, 동물 선택, 사용자 에셋 선택, API 키 암호화 저장 UI |
| P6 | 배포 구조, 수동 QA 체크리스트, 메모리/안정성 검증 |
| P7 | API Provider 추상화, Replicate 연동, AI 생성 파이프라인 |
| P8 | 특수 연출, 추가 동물, 프리셋 공유, 다국어 앱 UI |
