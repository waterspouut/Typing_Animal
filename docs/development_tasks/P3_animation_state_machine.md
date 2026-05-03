# P3. 애니메이션 상태 머신

## 목표

키 입력 이벤트를 받아 동물이 `typing`, `idle`, `nod_off`, `sleep` 상태를 자연스럽게 오가게 만듭니다. 이 단계에서 앱의 귀여움이 처음으로 살아납니다.

## 반드시 지켜야 할 조건

- 필수 상태는 `typing`, `idle`, `nod_off`, `sleep`입니다.
- `typing`은 `press_left.png`, `press_right.png`를 교차 재생합니다.
- `idle`은 700ms 이상 입력이 없을 때 적용합니다.
- `nod_off`는 20초 이상 입력이 없을 때 적용합니다.
- `sleep`은 40초 이상 입력이 없을 때 적용합니다.
- 입력이 다시 발생하면 즉시 `typing`으로 복귀합니다.
- 빠른 타이핑 특수 연출은 후순위입니다.

## 현재 프로토타입 반영 상태

- 상태 enum은 `Frame::Idle`, `PressLeft`, `PressRight`, `NodLeft`, `NodRight`, `SleepIn`, `SleepOut`으로 구현되어 있습니다.
- `typing`, `idle`, `nod_off`, `sleep` 전환은 `lastTypedAt` 기준으로 동작합니다.
- 키 입력 1회당 `press_left` 또는 `press_right` 중 하나의 눌림 프레임만 짧게 표시합니다.
- PNG 로딩은 Windows GDI+로 구현했습니다.
- 투명 처리는 색상키가 아니라 `UpdateLayeredWindow`의 per-pixel alpha 방식으로 처리합니다.
- 현재 선택 동물의 7장 PNG가 모두 정상일 때 해당 세트를 사용하고, 없으면 `cat -> dog -> hedgehog` 순서로 정상 세트를 찾습니다.
- 현재 저장된 실제 에셋 세트는 `assets/dog/`입니다.
- 512x512가 아니거나 손상된 PNG가 있으면 해당 동물 세트를 사용하지 않고 다음 fallback으로 넘어갑니다.
- 정상 에셋 세트가 하나도 없으면 기존 코드 placeholder를 표시해 빈 창이 되지 않게 합니다.

## 구현 순서

1. 애니메이션 상태 enum을 정의합니다.
2. 필수 에셋 경로 모델을 정의합니다.
3. 현재 상태와 현재 프레임을 관리하는 상태 머신을 만듭니다.
4. P2의 입력 이벤트를 받아 `typing`으로 전환합니다.
5. 마지막 입력 시각 기준으로 `idle`, `nod_off`, `sleep` 전환을 구현합니다.
6. 각 상태별 프레임 반복 규칙을 구현합니다.
7. 에셋 누락 시 fallback을 구현합니다.
8. 기본 고양이 에셋으로 전체 상태 전환을 테스트합니다.

## 상태 모델

```text
AnimationState
  typing
  idle
  nod_off
  sleep
```

선택적으로 내부 플래그:

```text
is_fast_typing: boolean
recent_count_2s: number
current_frame_index: number
last_frame_changed_at_ms: number
```

## 상태 전환

```mermaid
stateDiagram-v2
    [*] --> idle
    idle --> typing: key_pulse
    nod_off --> typing: key_pulse
    sleep --> typing: key_pulse
    typing --> typing: key_pulse
    typing --> idle: now - lastTypedAt >= 700ms
    idle --> nod_off: now - lastTypedAt >= 20s
    nod_off --> sleep: now - lastTypedAt >= 40s
```

## 작업 패키지

### P3-01. 에셋 경로 모델

각 동물은 같은 파일명을 가져야 합니다.

```text
AnimalAssetSet
  idle
  press_left
  press_right
  nod_off_1
  nod_off_2
  sleep_1
  sleep_2
```

완료 기준:

- 동물 이름만 바꾸면 같은 파일명 규칙으로 에셋을 로드할 수 있습니다.
- `cat`, `dog`, `hedgehog`, `user` 경로를 같은 방식으로 처리할 수 있습니다.

### P3-02. 프레임 로더

- PNG 파일을 메모리에 로드합니다.
- 512x512인지 확인합니다.
- 투명 PNG인지 확인합니다.
- 1:1이 아닌 원본은 비율을 깨서 늘리지 않고, 투명 512x512 캔버스에 contain 방식으로 정규화합니다.
- 직접 만든 에셋은 `tools/normalize-assets.ps1`로 미리 정규화할 수 있습니다.
- 렌더링 시 512x512 원본을 128x128 본체 창에 맞춰 표시합니다.
- 축소 표시 후에도 픽셀 그래픽 느낌과 핵심 실루엣이 유지되는지 확인합니다.
- 누락/손상 파일이 있으면 기본 동물로 fallback합니다.

완료 기준:

- 정상 에셋은 로드됩니다.
- 가로/세로가 다른 누끼 PNG를 넣어도 찌그러지지 않습니다.
- 누락 에셋이 있어도 앱이 크래시하지 않습니다.

### P3-03. typing 애니메이션

- 입력 발생 시 즉시 `typing` 상태로 전환합니다.
- `press_left`와 `press_right`를 번갈아 표시합니다.
- 입력 속도가 빠르면 프레임 전환 간격을 줄입니다.
- 기본 전환 간격은 체감상 귀여운 속도로 조정합니다.

권장 초기값:

```text
normal_typing_frame_ms: 120
fast_typing_frame_ms: 70
```

완료 기준:

- 키를 누를 때 양발이 번갈아 움직이는 것처럼 보입니다.
- 빠르게 입력하면 더 부산스럽게 움직입니다.

### P3-04. idle 전환

- 마지막 입력 후 700ms가 지나면 `idle`로 전환합니다.
- `idle`에서는 `idle.png`를 고정 표시합니다.
- 입력이 다시 들어오면 즉시 `typing`으로 전환합니다.

완료 기준:

- 입력을 멈추면 1초 이내에 앉아있는 상태로 돌아갑니다.

### P3-05. nod_off 전환

- 마지막 입력 후 20초가 지나면 `nod_off`로 전환합니다.
- `nod_off_1`, `nod_off_2`를 천천히 반복합니다.
- 너무 빠르면 귀엽기보다 산만하므로 느린 주기를 사용합니다.

권장 초기값:

```text
nod_off_frame_ms: 800
```

완료 기준:

- 20초 이상 입력이 없으면 고개를 좌우로 까딱이는 느낌이 납니다.

### P3-06. sleep 전환

- 마지막 입력 후 40초가 지나면 `sleep`로 전환합니다.
- `sleep_1`, `sleep_2`를 반복합니다.
- 호흡처럼 느리게 반복합니다.

권장 초기값:

```text
sleep_frame_ms: 1000
```

완료 기준:

- 40초 이상 입력이 없으면 자는 상태로 보입니다.
- 다시 입력하면 즉시 깨어 타이핑합니다.

### P3-07. fallback 처리

fallback 우선순위:

1. 현재 선택 동물의 정상 에셋
2. 같은 상태의 기본 고양이 에셋
3. `idle.png`
4. 내장 placeholder

완료 기준:

- 일부 파일이 없어도 창이 빈칸이 되지 않습니다.
- 사용자 에셋이 깨져도 기본 에셋으로 복구됩니다.

## 테스트 체크리스트

- 앱 시작 시 `idle.png`가 보이는가
- 키 입력 시 `press_left.png`와 `press_right.png`가 교차하는가
- 입력을 멈추면 700ms 이후 `idle.png`가 보이는가
- 20초 후 `nod_off_1/2`가 반복되는가
- 40초 후 `sleep_1/2`가 반복되는가
- `sleep` 상태에서 키 입력 시 즉시 `typing`으로 돌아오는가
- 에셋 하나를 일부러 제거해도 앱이 크래시하지 않는가
- 빠른 입력 시 프레임 전환 속도가 올라가는가

## 주의할 리스크

- 프레임 전환이 키 입력 이벤트에만 묶이면 입력이 없을 때 nod/sleep 반복이 멈출 수 있습니다.
- 타이머가 너무 많으면 CPU를 낭비할 수 있습니다.
- 픽셀 이미지 보간 설정이 잘못되면 흐릿해질 수 있습니다.
- fallback이 조용히 동작해서 에셋 누락을 개발자가 놓칠 수 있습니다. 개발 빌드에서는 경고를 표시하는 것이 좋습니다.

## 완료 선언 기준

기본 고양이 에셋 7장만으로 `typing`, `idle`, `nod_off`, `sleep` 전환이 안정적으로 동작하고, 입력 재개 시 즉시 typing으로 돌아오면 P3은 완료입니다.
