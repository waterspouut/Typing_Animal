# P6. 패키징/품질 검증

## P6 status

In progress.

- `tools/validate-assets.ps1` validates required frame files, PNG signatures, 512x512 dimensions, and transparency support.
- `tools/build-portable.ps1` creates the portable package at `dist/TypingPet/`.
- The portable package includes `TypingPet.exe`, `assets/`, `resources/`, an empty `config/`, README files, and `LICENSE`.
- Runtime-local `config/settings.json` and `config/secret.dat` are not copied from the development workspace.
- Default assets are now present for `assets/cat/`, `assets/dog/`, and `assets/hedgehog/`.
- `.\tools\build-portable.ps1 -StrictAssets` passes the 21-frame asset gate.
- Remaining P6 work is manual runtime QA: offline launch, settings persistence, DPI/multi-monitor checks, privacy check, and memory/long-run stability measurement.

Commands:

```powershell
.\tools\build-portable.ps1
.\tools\validate-assets.ps1
.\tools\validate-assets.ps1 -Strict
```

## 목표

P1부터 P5까지 구현된 오프라인 코어 앱을 실제 배포 가능한 MVP 상태로 검증합니다. 이 단계의 목표는 "인터넷 없이 실행해서 바로 귀여운 타이핑 반응을 경험할 수 있는가"입니다.

## 반드시 지켜야 할 조건

- 기본 앱은 인터넷 없이 실행되어야 합니다.
- Windows 포터블 `.exe` 또는 포터블 폴더 형태를 유지합니다.
- 기본 동물 3종이 포함되어야 합니다.
- RAM 사용량 목표는 최대 250MB입니다.
- 입력 내용은 저장되지 않아야 합니다.
- 실행 파일 위치 기준 저장 원칙을 유지해야 합니다.

## 구현 순서

1. 배포 산출물 구조를 정합니다.
2. 기본 에셋 포함 방식을 정합니다.
3. 빌드 스크립트를 만듭니다.
4. 실행 파일/리소스 경로를 점검합니다.
5. 깨끗한 폴더에서 첫 실행 테스트를 합니다.
6. 인터넷 연결 없이 실행 테스트를 합니다.
7. 메모리/CPU 사용량을 측정합니다.
8. 장시간 실행 안정성을 검증합니다.
9. 다중 모니터/DPI 환경을 검증합니다.
10. 개인정보 저장 여부를 점검합니다.

## 권장 배포 구조

```text
TypingAnimal/
  TypingPet.exe
  assets/
    cat/
    dog/
    hedgehog/
    user/
  config/
    settings.json
```

`config/secret.dat`는 사용자가 API 키를 저장한 뒤 생성됩니다.

## 작업 패키지

### P6-01. 빌드 산출물 정의

- 단일 `.exe`만 배포할지, 포터블 폴더로 배포할지 결정합니다.
- 기본 에셋이 외부 파일인지, 앱 리소스에 내장되는지 결정합니다.
- 외부 에셋 방식이면 폴더 누락에 강한 오류 처리를 둡니다.

완료 기준:

- 새 컴퓨터/새 폴더에서 어떤 파일을 실행해야 하는지 명확합니다.

### P6-02. 기본 에셋 포함 검증

- cat/dog/hedgehog 각각 7장 에셋이 있는지 검사합니다.
- 각 PNG가 512x512 투명 원본 에셋인지 검사합니다.
- 128x128 본체 창에 표시했을 때 형태가 선명한지 확인합니다.
- 앱 시작 시 필수 에셋 누락을 감지합니다.
- 누락 시 사용자에게 짧게 안내합니다.

완료 기준:

- 기본 3종 동물로 모든 상태가 동작합니다.

### P6-03. 오프라인 실행 테스트

- 네트워크를 끈 상태에서 실행합니다.
- 앱 시작/동물 선택/애니메이션/설정 저장이 모두 동작해야 합니다.
- AI 생성 관련 버튼은 네트워크 필요 안내만 표시해야 합니다.

완료 기준:

- 인터넷 없이도 코어 앱이 완전히 동작합니다.

### P6-04. 메모리/CPU 측정

측정 시나리오:

- 앱 시작 직후
- 5분 idle
- 5분 typing
- 40초 이상 sleep 상태
- 설정 창 열림 상태
- 30분 장시간 실행

완료 기준:

- RAM 사용량이 250MB 이하를 목표로 유지됩니다.
- CPU 사용량이 idle 상태에서 과도하지 않습니다.

### P6-05. 장시간 안정성

- 최소 30분 실행합니다.
- idle/nod_off/sleep 전환을 반복합니다.
- 빠르게 타이핑했다가 멈추는 동작을 반복합니다.
- 설정 창을 열고 닫는 동작을 반복합니다.

완료 기준:

- 크래시가 없습니다.
- 메모리가 계속 증가하지 않습니다.

### P6-06. DPI/멀티모니터 테스트

검증할 환경:

- DPI 100%
- DPI 125%
- DPI 150%
- 단일 모니터
- 다중 모니터
- 모니터 연결 해제 후 재실행

완료 기준:

- 창이 너무 커지거나 흐릿해지지 않습니다.
- 저장된 위치가 사라진 모니터에 있을 경우 보정됩니다.

### P6-07. 개인정보 점검

점검할 파일:

- `settings.json`
- `secret.dat`
- 로그 파일이 있다면 로그
- 앱 실행 폴더 전체

확인할 것:

- 입력한 문자열이 남지 않는가
- 키 이름이 남지 않는가
- API 키가 평문으로 남지 않는가
- 사용자 사진이 AI 없이 생성되지 않는가

완료 기준:

- 키 입력 내용은 어디에도 없습니다.

### P6-08. 수동 QA 시나리오

1. 새 폴더에 앱을 둡니다.
2. 앱을 실행합니다.
3. 창을 드래그합니다.
4. 메모장에서 타이핑합니다.
5. 1초 멈춥니다.
6. 20초 기다립니다.
7. 40초 기다립니다.
8. 다시 타이핑합니다.
9. 설정 창을 엽니다.
10. 강아지로 바꿉니다.
11. 앱을 종료합니다.
12. 다시 실행합니다.

기대 결과:

- 위치가 유지됩니다.
- 강아지가 유지됩니다.
- 상태 전환이 정상입니다.

## 테스트 체크리스트

- 새 폴더에서 실행되는가
- 인터넷 없이 실행되는가
- 기본 동물 3종이 동작하는가
- 설정 저장이 동작하는가
- RAM 250MB 이하인가
- CPU가 과도하지 않은가
- 30분 이상 실행 안정적인가
- DPI 환경에서 128x128 의도가 유지되는가
- 512x512 원본 에셋이 128x128 창에 올바르게 표시되는가
- 다중 모니터에서 위치 복원이 안전한가
- 키 입력 내용이 저장되지 않는가

## 주의할 리스크

- 개발 환경에서는 되지만 배포 폴더에서 리소스 경로가 깨질 수 있습니다.
- 외부 에셋 누락 시 앱이 시작부터 크래시할 수 있습니다.
- DPI 스케일링으로 픽셀 그래픽이 흐려질 수 있습니다.
- 장시간 타이머/이미지 교체에서 메모리 누수가 생길 수 있습니다.

## 완료 선언 기준

인터넷 없이 포터블 폴더에서 실행되고, 기본 동물 3종이 모든 상태로 반응하며, 30분 이상 안정적으로 동작하고, 입력 내용이 저장되지 않으면 P6는 완료입니다.
