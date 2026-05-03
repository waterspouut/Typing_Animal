# Build Resources

이 폴더는 앱 빌드에 들어가는 리소스를 저장하는 곳입니다.

앱 아이콘은 아래 위치에 저장합니다.

```text
resources/app.ico
```

권장 원본 파일:

```text
resources/app_icon_1024.png
```

아이콘 제작 권장:

- Windows 실행 파일/작업표시줄용 최종 파일은 `app.ico`
- 원본 PNG는 1024x1024 또는 512x512 권장
- 아이콘에는 작은 크기에서도 알아볼 수 있는 동물 얼굴 또는 키보드 요소를 사용
- `.ico` 안에는 16, 24, 32, 48, 64, 128, 256 크기를 포함하면 좋음

PNG 원본에서 `app.ico`를 다시 만들 때는 아래 도구를 사용합니다.

```powershell
powershell -ExecutionPolicy Bypass -File tools\create-app-icon.ps1 `
  -InputPng "C:\Users\smp05\Downloads\appico.png" `
  -OutputIco "resources\app.ico" `
  -Overwrite
```
