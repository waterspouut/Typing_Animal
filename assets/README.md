# Runtime Assets

이 폴더는 `TypingPet.exe` 실행 위치 기준으로 함께 배포되는 런타임 에셋 폴더입니다.

동물 애니메이션 PNG는 아래 위치에 저장합니다.

```text
assets/
  cat/
    idle.png
    press_left.png
    press_right.png
    nod_off_1.png
    nod_off_2.png
    sleep_1.png
    sleep_2.png
  dog/
    idle.png
    press_left.png
    press_right.png
    nod_off_1.png
    nod_off_2.png
    sleep_1.png
    sleep_2.png
  hedgehog/
    idle.png
    press_left.png
    press_right.png
    nod_off_1.png
    nod_off_2.png
    sleep_1.png
    sleep_2.png
  user/
    idle.png
    press_left.png
    press_right.png
    nod_off_1.png
    nod_off_2.png
    sleep_1.png
    sleep_2.png
```

규칙:

- 모든 PNG 원본은 512x512이어야 합니다.
- 앱은 512x512 원본 PNG를 128x128 본체 창 안에 맞춰 표시합니다.
- 배경은 투명해야 합니다.
- 픽셀 그래픽 스타일을 유지합니다.
- 파일명은 위 목록과 정확히 일치해야 합니다.
- `assets/user/`는 AI 생성 또는 사용자 커스텀 에셋 저장 위치입니다.

앱 아이콘은 이 폴더가 아니라 `resources/app.ico`에 저장합니다.
