# Dog Assets

강아지 기본 에셋 7장을 이 폴더에 저장합니다.

각 PNG는 512x512 투명 원본 에셋이어야 하며, 앱에서는 128x128 창 안에 맞춰 표시합니다.

원본 비율이 1:1이 아닌 누끼 이미지는 억지로 늘리지 말고, 아래 도구로 512x512 투명 캔버스에 비율 유지 정규화합니다.

```powershell
powershell -ExecutionPolicy Bypass -File tools\normalize-assets.ps1 `
  -InputDir "C:\Users\smp05\Downloads" `
  -OutputDir "assets\dog" `
  -Padding 16 `
  -Anchor BottomCenter `
  -Overwrite
```

필수 파일:

- `idle.png`
- `press_left.png`
- `press_right.png`
- `nod_off_1.png`
- `nod_off_2.png`
- `sleep_1.png`
- `sleep_2.png`
