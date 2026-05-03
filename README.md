# Typing Animal

[한국어](./README.md) | [English](./README.en.md) | [日本語](./README.ja.md) | [中文](./README.zh-CN.md)

[개발 흐름도](./DEVELOPMENT_FLOW.md)

[상세 개발 작업 목록](./docs/development_tasks/README.md)

[개발 보조 문서](./docs/README.md)

[Rust P0 프로토타입](./src/README.md)

[개발 전 필수 규칙](./AGENTS.md)

사용자가 키보드를 입력하면 작은 반려동물이 함께 키보드를 두드리는 Windows 데스크톱 토이 앱입니다.

앱의 핵심 감정은 "계속 타이핑하고 싶어지는 귀여움"과 "내 반려동물이 내 작업을 같이 해주는 느낌"입니다. 기본 동물 에셋으로 바로 사용할 수 있고, 추후 사용자가 직접 반려동물 사진을 업로드해 자신만의 타이핑 동물 에셋을 생성할 수 있게 만드는 것을 목표로 합니다.

## 프로젝트 개요

- 이름: TypingPet
- 실행 파일명: `TypingPet.exe`
- 형태: Windows 전용 포터블 실행 파일
- 실행 방식: 설치 없이 실행 가능한 `.exe`
- 최소 지원 OS: Windows 10 이상
- 기본 동작: 인터넷 연결 없이 사용 가능
- AI 에셋 생성: 인터넷 연결 시에만 사용 가능
- 배포 방향: 비상업 무료 배포
- 계정/결제: 불필요
- 코드 라이선스: MIT

## 핵심 사용자 경험

1. 사용자가 어떤 프로그램에서든 키보드를 입력합니다.
2. 화면 위 작은 창에서 반려동물이 키 입력 속도에 맞춰 왼발/오른발을 번갈아 누릅니다.
3. 입력이 멈추면 앉아 있다가, 시간이 지나면 졸고, 더 지나면 잠듭니다.
4. 빠르게 타이핑하면 더 빠른 애니메이션으로 반응합니다.
5. 사용자는 기본 동물 또는 직접 생성한 반려동물 에셋을 선택할 수 있습니다.

## 앱 동작 명세

- 창 크기: 128x128 고정
- 에셋 원본 크기: 512x512
- 표시 방식: 512x512 원본 에셋을 128x128 창 안에 맞춰 표시
- 창 위치: 항상 최상단
- 창 이동: 마우스 드래그로 이동 가능
- 화면 형태: 전체화면 아님, 다른 작업을 방해하지 않는 작은 오버레이
- 배경: 동물과 작은 키보드 오브젝트만 표시, 나머지는 투명
- 투명 영역 클릭: 아래 앱으로 클릭이 통과되게 처리
- 작업표시줄: 아이콘 표시
- 작업표시줄 아이콘 클릭: 앱을 포커스만 합니다.
- 키 입력 감지: OS상 감지 가능한 모든 키보드 입력에 반응
- 입력 제외 옵션: 없음
- 메모리 제한: RAM 최대 250MB 목표
- 앱 시작 시 동물 선택: 마지막으로 선택한 동물을 자동 적용
- 기본 위치: 마지막 창 위치를 기억하고 다음 실행 시 복원
- 첫 실행 위치: 저장된 위치가 없으면 화면 오른쪽 아래에 표시

## Hover UI

평소에는 앱 위에 별도 버튼을 표시하지 않습니다.

마우스를 앱 위에 올리면 오른쪽 위에 20x20 크기의 버튼 2개가 나타납니다.

- 설정 버튼: `X` 버튼 왼쪽에 표시
- 종료 버튼: 오른쪽 끝에 `X` 표시

종료 방식은 다음 두 가지를 지원합니다.

- 작업표시줄에서 앱 종료
- hover 시 나타나는 `X` 버튼 클릭

## 설정 UI

설정 아이콘을 클릭하면 동물 선택과 에셋 생성을 위한 설정 UI를 표시합니다.

128x128 본체 창 안에 설정을 넣기보다는 별도 설정 창 또는 작은 패널을 여는 방향을 권장합니다.

- 설정 창 크기: 360x480
- 설정 창 위치: 항상 최상단
- 설정 창 표시 방식: 본체 창은 유지하고 설정 창만 별도로 표시

설정 UI에 포함할 기능:

- 기본 동물 선택
- 사용자 생성 에셋 선택
- AI 에셋 생성 시작
- API 키 입력/저장/삭제
- 기본 에셋으로 복구

## 기본 동물

기본 동물은 총 3종입니다.

- 고양이
- 강아지
- 고슴도치

각 동물은 필수 에셋 7장을 가집니다.

## 필수 에셋

각 동물마다 다음 7개의 PNG 파일이 필요합니다.

| 파일명 | 설명 |
| --- | --- |
| `idle.png` | 앉아있는 상태 |
| `press_left.png` | 왼발로 키보드를 누르는 상태 |
| `press_right.png` | 오른발로 키보드를 누르는 상태 |
| `nod_off_1.png` | 왼쪽으로 고개가 기운 조는 상태 |
| `nod_off_2.png` | 오른쪽으로 고개가 기운 조는 상태 |
| `sleep_1.png` | 엎드린 들숨 상태, 콧물 작음, 입은 살짝 벌어진 상태 |
| `sleep_2.png` | 엎드린 날숨 상태, 콧물 큼, 입은 더 작은 상태 |

## 에셋 규격

- 포맷: 투명 배경 PNG
- 원본 크기: 512x512
- 표시 크기: 128x128
- 스타일: 픽셀 그래픽
- 목적: 창 크기는 작게 유지하면서 더 작은 픽셀 단위로 세밀한 동물 표현을 만들기
- 키보드: 별도 버튼 PNG가 아니라 각 프레임 안에 동물과 함께 통합
- 키보드 형태: 자잘한 키 배열이 아니라 왼쪽/오른쪽 큰 버튼 2개
- 기준점:
  - `press_left.png`와 `press_right.png`는 몸통 중심과 키보드 위치를 고정합니다.
  - `press_left.png`는 왼쪽 큰 버튼, `press_right.png`는 오른쪽 큰 버튼이 눌리게 그립니다.
  - `nod_off_1.png`와 `nod_off_2.png`는 고개 방향만 자연스럽게 달라지게 합니다.
  - `sleep_1.png`와 `sleep_2.png`는 몸통 위치를 고정하고 호흡, 콧물, 입 모양만 달라지게 합니다.

주의:

- 앱 본체 창은 계속 128x128입니다.
- 512x512는 그림을 더 세밀하게 만들기 위한 소스 에셋 해상도입니다.
- 렌더링 단계에서 512x512 PNG를 128x128 창에 맞춰 표시합니다.

## 애니메이션 상태

| 상태 | 조건 | 동작 |
| --- | --- | --- |
| `typing` | 키 입력 발생 | `press_left.png`, `press_right.png` 교차 재생 |
| `fast_typing` | 2초 동안 10회 이상 입력 | 더 빠른 FPS로 타이핑 애니메이션 재생 |
| `idle` | 700ms 이상 입력 없음 | `idle.png` 표시 |
| `nod_off` | 20초 이상 입력 없음 | `nod_off_1.png`, `nod_off_2.png` 반복 |
| `sleep` | 40초 이상 입력 없음 | `sleep_1.png`, `sleep_2.png` 반복 |

빠른 타이핑 특수 연출은 후순위 기능입니다. 예를 들어 일정 속도 이상으로 입력하면 눈이 빨갛게 빛나는 상태로 역동적으로 키보드를 누르는 모습을 추가할 수 있습니다.

## 이벤트 규칙

- 키 입력 내용은 저장하지 않습니다.
- 키 입력 시간과 횟수만 사용합니다.
- `keydown` 이벤트마다 `lastTypedAt`을 갱신합니다.
- 300-700ms 동안 입력이 없으면 타이핑 상태에서 빠져나옵니다.
- 700ms 이상 입력이 없으면 `idle` 상태로 전환합니다.
- 20초 이상 입력이 없으면 `nod_off` 상태로 전환합니다.
- 40초 이상 입력이 없으면 `sleep` 상태로 전환합니다.
- 연속 입력 속도에 따라 애니메이션 FPS를 변경합니다.

## 로컬 저장 구조

에셋과 설정은 시스템 폴더가 아니라 실행 파일이 위치한 폴더 기준으로 저장합니다.

```text
TypingPet.exe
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
config/
  settings.json
  secret.dat
```

개발 중 직접 만든 기본 동물 PNG도 같은 구조에 저장합니다.

- 고양이: `assets/cat/`
- 강아지: `assets/dog/`
- 고슴도치: `assets/hedgehog/`
- 사용자 생성 에셋: `assets/user/`

앱 아이콘은 빌드 리소스이므로 `resources/app.ico`에 저장합니다.

`settings.json`에 저장할 값:

- 마지막으로 선택한 동물
- 마지막 본체 창 위치
- 설정 창 위치
- 사용자 에셋 사용 여부
- API 제공자 선택값
- 빠른 타이핑 특수 연출 사용 여부

실행 파일 위치가 쓰기 불가능한 폴더라면 에셋 저장을 진행하지 않고 오류를 안내합니다.

예시 문구:

```text
여기엔 저장할 수 없어요.
TypingPet.exe를 쓰기 가능한 폴더로 옮긴 뒤 다시 실행해주세요.
```

## AI 에셋 생성

AI 에셋 생성은 필수 기능이지만, 기본 앱 동작과 분리된 온라인 기능으로 설계합니다.

사용자 입력 이미지:

- 얼굴 정면 사진
- 얼굴 측면 사진
- 전체 신체 사진

권장 입력 이미지는 4장입니다.

- 얼굴 정면 사진
- 얼굴 좌측 사진
- 얼굴 우측 사진
- 전체 신체 사진

생성 파이프라인:

1. 사용자 사진 업로드
2. 배경 제거
3. 동물 정체성 추출
4. 픽셀 스타일 변환
5. 7개 포즈별 이미지 생성
6. 생성 이미지 배경 제거
7. 512x512 투명 PNG로 후처리
8. 기준점 보정
9. 생성 결과를 `assets/user/`에 저장
10. 업로드한 원본 사진은 생성 후 즉시 삭제

AI 생성 실패 시 처리:

- 오류 메시지를 표시합니다.
- 기존 사용자 에셋이 있으면 유지합니다.
- 사용자 에셋이 없거나 사용할 수 없으면 기본 에셋으로 복구합니다.

## AI 모델/서버 방향

오픈소스 모델을 사용하더라도 앱 내부에 이미지 생성 모델을 포함하는 것은 권장하지 않습니다.

이유:

- 이미지 생성 모델은 보통 수 GB 이상의 모델 파일이 필요합니다.
- GPU 또는 높은 VRAM이 필요한 경우가 많습니다.
- 설치 없는 단일 `.exe`와 RAM 250MB 제한에 맞지 않습니다.

권장 구조:

- 앱 본체는 가벼운 오프라인 `.exe`로 유지합니다.
- AI 생성은 인터넷 연결 시에만 별도 온라인 생성 모드로 제공합니다.
- 사용자가 직접 API 키를 발급받아 입력합니다.
- 생성 결과 PNG만 로컬에 저장합니다.
- 이후 앱 사용은 인터넷 없이 가능합니다.

조사 기준일: 2026-05-03

AI 에셋 생성에 필요한 능력:

- 반려동물 사진을 참조 이미지로 사용할 수 있어야 합니다.
- 같은 동물처럼 보이는 정체성 유지가 필요합니다.
- 7개 포즈를 각각 만들 수 있어야 합니다.
- 픽셀 스타일 변환이 가능해야 합니다.
- 생성 후 512x512 투명 PNG로 후처리할 수 있어야 합니다.

후보 비교:

| 후보 | 라이선스 | 장점 | 단점 | 이 프로젝트 적합도 |
| --- | --- | --- | --- | --- |
| FLUX.2-klein-4B | Apache 2.0 | 4B급 모델, 이미지 생성/편집/멀티 레퍼런스 지원, Diffusers/ComfyUI 지원, 소비자 GPU 기준 약 13GB VRAM | 앱 본체에 내장하기에는 여전히 큼 | 1순위 |
| Qwen-Image-Edit | Apache 2.0 | 이미지 편집 성능이 강하고 semantic/appearance editing에 적합 | 20B급, 저장 용량과 실행 비용이 큼 | 고품질 대안 |
| FLUX.2-dev | 비상업 라이선스 | 오픈웨이트 계열 최상급 품질, 단일/멀티 레퍼런스 편집 강점 | 32B급, 매우 무거움, 게이트 모델 | 연구/실험용 |
| FLUX.1-schnell | Apache 2.0 | 빠르고 라이선스가 단순함 | 최신 편집/멀티 레퍼런스 흐름에는 FLUX.2보다 약함 | 예비 후보 |
| Stable Diffusion 3.5 Large | Stability AI Community License | 품질과 프롬프트 이해가 좋고 생태계가 넓음 | 멀티 레퍼런스 정체성 유지에는 별도 구성 필요 | 예비 후보 |
| SDXL | OpenRAIL++ | LoRA/IP-Adapter/ControlNet 생태계가 매우 성숙함 | 기본 품질과 프롬프트 이해는 최신 모델보다 낮음 | 저비용 fallback |

현재 1차 추천 모델:

- 생성/편집 모델: `FLUX.2-klein-4B`
- 배경 제거 모델: `BiRefNet`
- 보조 배경 제거 후보: `RMBG-2.0`

선정 이유:

- `FLUX.2-klein-4B`는 Apache 2.0이며, 텍스트 기반 생성뿐 아니라 이미지 편집과 멀티 레퍼런스 편집을 한 모델에서 지원합니다.
- 반려동물 정면/측면/전신 사진을 참조해 같은 캐릭터의 여러 포즈를 만드는 요구에 가장 잘 맞습니다.
- `FLUX.2-dev`나 `Qwen-Image-Edit`보다 가볍고, 무료 비상업 프로젝트에서 사용자 API 키 방식으로 연결하기 좋습니다.
- `BiRefNet`은 MIT 라이선스이고 배경 제거/마스크 생성에 특화되어 있어 투명 PNG 후처리에 적합합니다.
- `RMBG-2.0`은 품질이 좋지만 CC BY-NC 4.0 계열이라, 무료 비상업 프로젝트에서는 보조 후보로 둘 수 있습니다.

API 제공자 추천:

1. 1차 지원: Replicate
2. 2차 지원: Hugging Face Inference Endpoint
3. 개발자 옵션: 사용자가 직접 실행한 ComfyUI 로컬 서버

Replicate를 1차로 추천하는 이유:

- 사용자가 API 키를 직접 발급받아 넣는 구조를 만들기 쉽습니다.
- `FLUX.2-klein-4B`와 배경 제거 계열 모델을 하나의 API 제공자 흐름에서 연결하기 쉽습니다.
- 앱은 API 키만 저장하고, 생성 결과 PNG만 로컬에 저장하면 됩니다.

Hugging Face Inference Endpoint는 사용자가 직접 엔드포인트를 띄워야 하므로 일반 사용자에게는 어렵지만, 오픈소스 모델 선택과 제어권은 가장 좋습니다.

ComfyUI 로컬 서버는 개발자/고급 사용자용 옵션입니다. 사용자가 GPU 환경을 직접 갖추고 `http://localhost:8188` 같은 로컬 엔드포인트를 열면 앱이 해당 서버로 생성 요청을 보낼 수 있습니다.

주의:

- 오픈소스 모델이어도 API 호출 비용은 발생할 수 있습니다.
- API 제공자는 업로드 파일 저장 정책이 다르므로, 실제 구현 시 제공자별 개인정보/파일 보관 정책을 확인해야 합니다.
- 앱 차원에서는 요청 완료 후 로컬 임시 파일을 즉시 삭제하고, 서버 저장을 하지 않는 정책을 명확히 안내합니다.

참고 링크:

- [FLUX.2-klein-4B](https://huggingface.co/black-forest-labs/FLUX.2-klein-4B)
- [FLUX.2-dev](https://huggingface.co/black-forest-labs/FLUX.2-dev)
- [Qwen-Image-Edit](https://huggingface.co/Qwen/Qwen-Image-Edit)
- [Stable Diffusion 3.5 Large](https://huggingface.co/stabilityai/stable-diffusion-3.5-large)
- [BiRefNet](https://huggingface.co/ZhengPeng7/BiRefNet)
- [RMBG-2.0](https://huggingface.co/briaai/RMBG-2.0)
- [Replicate FLUX.2-klein-4B](https://replicate.com/black-forest-labs/flux-2-klein-4b)
- [Hugging Face Inference Endpoints](https://huggingface.co/docs/huggingface_hub/en/guides/inference_endpoints)

## API 키 저장

사용자 API 키는 로컬에 암호화 저장합니다.

Windows 기준 후보:

- Windows DPAPI
- Windows Credential Manager
- DPAPI로 암호화한 `config/secret.dat`

포터블 실행 구조를 유지하려면 `config/secret.dat`에 암호화 저장하는 방식을 우선 검토합니다.

## 개인정보 원칙

- 키 입력 내용은 저장하지 않습니다.
- 키 입력 횟수와 시간 정보만 애니메이션 상태 계산에 사용합니다.
- 사용자 사진은 AI 생성 완료 후 즉시 삭제합니다.
- 원본 사진을 서버에 저장하지 않습니다.
- 생성된 7장 PNG만 로컬에 저장합니다.

## 기술 방향

Windows 전용, 설치 없는 `.exe`, RAM 250MB 제한을 고려하면 Electron보다는 네이티브 앱 구성이 적합합니다.

확정 기술:

- Rust + Win32 API

검토 후보:

- C# WPF/WinUI self-contained

주요 구현 요소:

- 전역 키보드 입력 감지
- 128x128 투명 always-on-top 창
- 512x512 원본 에셋 렌더링
- PNG 프레임 전환 애니메이션
- 마우스 hover 버튼 표시
- 마우스 드래그 이동
- 작업표시줄 아이콘
- 로컬 설정/에셋 저장
- API 키 로컬 암호화 저장

## P0 프로토타입

Rust + Win32 API 기반 P0 프로토타입은 [src/main.rs](./src/main.rs)에 있습니다.

빌드:

```powershell
cargo build --release
```

예상 실행 파일:

```text
target/release/TypingPet.exe
```

현재 프로토타입은 외부 crate 없이 Win32 FFI만 사용합니다.

## MVP 범위

1차 MVP:

- Windows 실행 파일
- 128x128 always-on-top 투명 창
- 512x512 원본 에셋을 128x128 창에 표시
- 고양이/강아지/고슴도치 기본 에셋
- 전역 키보드 입력 반응
- `typing`, `idle`, `nod_off`, `sleep` 상태 전환
- hover 시 설정 버튼과 종료 버튼 표시
- 작업표시줄 아이콘
- 작업표시줄 아이콘 클릭 시 앱 포커스
- 설정 창 360x480
- 설정 창 always-on-top
- 마지막 선택 동물 자동 적용
- 마지막 창 위치 기억
- 실행 파일 위치 기준 `assets/`, `config/` 사용

2차 기능:

- 사용자 API 키 입력/암호화 저장
- Replicate API 연동
- Hugging Face Inference Endpoint 연동
- ComfyUI 로컬 서버 연동
- 반려동물 사진 기반 AI 에셋 생성
- `assets/user/` 적용
- 생성 실패 시 기본 에셋 복구

후순위 기능:

- 빠른 타이핑 특수 연출
- 눈이 빨갛게 빛나는 고속 타이핑 상태
- 동물 추가
- 에셋 프리셋 공유
- 사용자 커스텀 키보드 오브젝트
