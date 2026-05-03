# AI 에셋 생성 프롬프트

## 목적

사용자 반려동물 사진을 바탕으로 Typing Animal용 7장 PNG 에셋을 생성하기 위한 프롬프트와 품질 기준을 정리합니다.

## 기본 방향

1차 추천 조합:

- 생성/편집: `FLUX.2-klein-4B`
- 배경 제거: `BiRefNet`
- API Provider: Replicate

중요:

- AI 기능은 온라인 기능입니다.
- 기본 앱 `.exe`에 모델을 내장하지 않습니다.
- 생성 실패 시 기존 사용자 에셋을 삭제하지 않습니다.
- 결과가 7장 모두 통과할 때만 `assets/user/`로 교체합니다.

## 입력 이미지

최소 입력:

- 얼굴 정면 사진
- 얼굴 측면 사진
- 전체 신체 사진

권장 입력:

- 얼굴 정면 사진
- 얼굴 좌측 사진
- 얼굴 우측 사진
- 전체 신체 사진

입력 이미지 조건:

- 동물이 선명해야 합니다.
- 얼굴과 몸이 잘리지 않아야 합니다.
- 너무 어두운 사진은 피합니다.
- 배경이 복잡해도 되지만 동물 경계가 보이면 좋습니다.

## 공통 시스템 프롬프트

아래 문장은 모든 포즈 생성 프롬프트에 공통으로 붙입니다.

```text
Create a cute 512x512 pixel art desktop pet sprite based on the reference pet photos.
Preserve the same animal identity, fur color, face shape, ears, body shape, and distinctive markings.
Use a transparent background.
The pet is in front of a tiny cute keyboard object with two large soft buttons, one on the left and one on the right.
The pet and keyboard must be integrated into one sprite frame, not separate layers.
Keep the body center and keyboard position consistent across all frames.
For typing poses, make one of the two large keyboard buttons look slightly compressed.
Use a clean readable pixel art style, not realistic, not painterly, not 3D.
The sprite must fit inside a 512x512 canvas with no cropped body parts.
The final app displays this sprite inside a 128x128 window, so the silhouette must remain readable after 25% downscaling.
```

## 공통 네거티브 프롬프트

```text
realistic photo, 3d render, blurry, anti-aliased painting, large background,
scene, room, desk, human hands, extra animals, duplicate body, cropped head,
cropped paws, distorted face, unreadable tiny details, text, watermark,
logo, frame border, non-transparent background, oversized keyboard
```

## 포즈별 프롬프트

### `idle.png`

```text
Pose: idle sitting.
The pet is sitting calmly behind a tiny keyboard.
Both front paws are near the keyboard but not pressing hard.
Eyes are open or softly relaxed.
Cute neutral expression.
Keep the body centered.
```

품질 기준:

- 앉아있는 상태로 보여야 합니다.
- typing 상태와 구분되어야 합니다.
- 키보드 위치가 기준 프레임 역할을 해야 합니다.

### `press_left.png`

```text
Pose: typing with left paw.
The pet presses the tiny keyboard with its left front paw.
The right paw stays slightly raised or resting.
Make the left paw motion clear but keep the body center fixed.
The keyboard remains in the exact same position as the idle frame.
The keyboard is part of the same sprite frame; make the left large keyboard button look pressed, lower, and slightly darker.
```

품질 기준:

- 왼발이 누르는 것이 보여야 합니다.
- 몸통과 키보드 위치는 idle과 크게 달라지면 안 됩니다.

### `press_right.png`

```text
Pose: typing with right paw.
The pet presses the tiny keyboard with its right front paw.
The left paw stays slightly raised or resting.
Make the right paw motion clear but keep the body center fixed.
The keyboard remains in the exact same position as the idle frame.
The keyboard is part of the same sprite frame; make the right large keyboard button look pressed, lower, and slightly darker.
```

품질 기준:

- 오른발이 누르는 것이 보여야 합니다.
- `press_left.png`와 교차 재생했을 때 꾹꾹이처럼 보여야 합니다.

### `nod_off_1.png`

```text
Pose: nodding off, head leaning left.
The pet is sleepy while sitting behind the tiny keyboard.
Eyes are closed or half-closed.
The head leans slightly to the left.
The body and keyboard remain fixed.
The mood is drowsy and cute.
```

품질 기준:

- 고개가 왼쪽으로 기울어야 합니다.
- 몸통 중심은 유지되어야 합니다.

### `nod_off_2.png`

```text
Pose: nodding off, head leaning right.
The pet is sleepy while sitting behind the tiny keyboard.
Eyes are closed or half-closed.
The head leans slightly to the right.
The body and keyboard remain fixed.
The mood is drowsy and cute.
```

품질 기준:

- 고개가 오른쪽으로 기울어야 합니다.
- `nod_off_1.png`와 반복했을 때 졸고 있는 느낌이 나야 합니다.

### `sleep_1.png`

```text
Pose: sleeping inhale.
The pet is lying down asleep in front of or partly over the tiny keyboard.
Small snot bubble near the nose.
Mouth is slightly open.
The body looks gently expanded as if inhaling.
Keep the body anchor stable.
Cute peaceful sleeping expression.
```

품질 기준:

- 엎드려 자는 상태여야 합니다.
- 콧물이 작아야 합니다.
- 입이 살짝 벌어진 느낌이어야 합니다.

### `sleep_2.png`

```text
Pose: sleeping exhale.
The pet is lying down asleep in front of or partly over the tiny keyboard.
Large snot bubble near the nose.
Mouth is smaller than in the inhale frame.
The body looks gently relaxed as if exhaling.
Keep the body anchor stable.
Cute peaceful sleeping expression.
```

품질 기준:

- `sleep_1.png`와 같은 자세여야 합니다.
- 콧물이 더 커야 합니다.
- 날숨 느낌이 나야 합니다.

## 동물별 보강 프롬프트

### 고양이

```text
Emphasize triangular cat ears, small whiskers, a curved tail, and soft paw tapping.
```

### 강아지

```text
Emphasize a cute dog nose, rounded or floppy ears, and soft round front paws.
```

### 고슴도치

```text
Emphasize a round hedgehog body, small face, tiny paws, and a spiky back silhouette.
```

## 생성 전략

권장 흐름:

1. 참조 사진 배경 제거
2. `idle.png` 먼저 생성
3. idle을 기준 이미지로 삼아 나머지 6개 생성
4. `press_left`/`press_right`를 한 세트로 검수
5. `nod_off_1`/`nod_off_2`를 한 세트로 검수
6. `sleep_1`/`sleep_2`를 한 세트로 검수
7. 배경 제거
8. 512x512 투명 PNG 후처리
9. 기준점 보정
10. 7장 전체 통과 시 저장

## 자동 검수 기준

가능하면 코드로 검사할 것:

- 파일이 7장 모두 있는가
- 파일명이 정확한가
- PNG인가
- 512x512인가
- 128x128 표시 크기로 줄여도 형태가 읽히는가
- 알파 채널이 있는가
- 완전히 빈 이미지가 아닌가
- 파일 크기가 비정상적으로 작지 않은가

사람이 확인할 것:

- 같은 동물처럼 보이는가
- 포즈가 맞는가
- 키보드 위치가 안정적인가
- 눈/입/콧물 표현이 의도와 맞는가
- 2프레임 반복 시 흔들림이 과하지 않은가

## 실패 시 재시도 정책

재시도 가능한 경우:

- 일부 포즈만 실패
- 배경 제거 실패
- 기준점이 크게 흔들림
- 투명 PNG 변환 실패

재시도보다 중단해야 하는 경우:

- API 키 오류
- 네트워크 없음
- Provider 장애
- 사용량 한도 초과
- 입력 이미지가 부족하거나 손상됨

## 사용자 안내 문구 초안

생성 전:

```text
반려동물 사진을 바탕으로 7개의 타이핑 에셋을 생성합니다.
생성에는 인터넷 연결과 사용자의 API 키가 필요합니다.
원본 사진은 생성이 끝나면 로컬 임시 폴더에서 삭제됩니다.
```

실패 시:

```text
에셋 생성에 실패했습니다.
기존 에셋은 변경되지 않았고, 기본 동물로 계속 사용할 수 있습니다.
```

성공 시:

```text
내 반려동물 에셋이 생성되었습니다.
이제 인터넷 연결 없이도 생성된 에셋을 사용할 수 있습니다.
```
