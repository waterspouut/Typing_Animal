# Runtime Config

이 폴더는 `TypingPet.exe` 실행 위치 기준으로 생성/사용되는 런타임 설정 폴더입니다.

앱이 사용할 파일:

```text
config/
  settings.json
  secret.dat
```

역할:

- `settings.json`: 마지막 선택 동물, 창 위치, 설정 창 위치, 사용자 에셋 사용 여부 등을 저장합니다.
- `secret.dat`: 사용자 API 키를 암호화해서 저장합니다.

주의:

- `secret.dat`는 평문 API 키 파일이 아니어야 합니다.
- API 키는 DPAPI 또는 Windows Credential Manager 기반으로 보호해야 합니다.
- 키 입력 내용은 이 폴더 어디에도 저장하면 안 됩니다.
- 앱 실행 중 생성되는 실제 `settings.json`, `secret.dat`는 로컬 런타임 데이터로 취급합니다.
