# 개발 보조 문서

이 디렉토리는 Typing Animal 개발 착수 전에 필요한 보조 문서를 모아둔 곳입니다.

개발 전 최우선 필독 문서는 루트의 [AGENTS.md](../AGENTS.md)입니다. 이 디렉토리의 어떤 문서도 `AGENTS.md`의 불변 조건보다 우선하지 않습니다.

## 추천 읽기 순서

1. [AGENTS.md](../AGENTS.md)
2. [README.md](../README.md)
3. [DEVELOPMENT_FLOW.md](../DEVELOPMENT_FLOW.md)
4. [TECH_DECISION.md](./TECH_DECISION.md)
5. [P0_TECH_SPIKE.md](./P0_TECH_SPIKE.md)
6. [development_tasks/README.md](./development_tasks/README.md)
7. [ASSET_GUIDE.md](./ASSET_GUIDE.md)
8. [PRIVACY.md](./PRIVACY.md)
9. [QA_CHECKLIST.md](./QA_CHECKLIST.md)
10. [AI_PROMPTS.md](./AI_PROMPTS.md)

## 문서 역할

| 문서 | 역할 |
| --- | --- |
| [TECH_DECISION.md](./TECH_DECISION.md) | 기술 스택 선택 기준과 1차 권장안 |
| [P0_TECH_SPIKE.md](./P0_TECH_SPIKE.md) | 개발 전 기술 검증 항목과 통과 기준 |
| [ASSET_GUIDE.md](./ASSET_GUIDE.md) | 512x512 소스 에셋 제작 규칙과 128x128 표시 기준 |
| [AI_PROMPTS.md](./AI_PROMPTS.md) | AI 에셋 생성용 프롬프트/품질 기준 |
| [QA_CHECKLIST.md](./QA_CHECKLIST.md) | 배포 전 수동 QA 체크리스트 |
| [PRIVACY.md](./PRIVACY.md) | 키 입력, 사진, API 키 처리 원칙 |
| [LICENSE_POLICY.md](./LICENSE_POLICY.md) | 코드/에셋 라이선스 정책 |
| [../src/README.md](../src/README.md) | Rust P0 프로토타입 실행 안내 |
| [development_tasks/](./development_tasks/README.md) | P1-P8 상세 구현 작업 목록 |

## 개발 착수 전 최소 준비물

- P0 기술 검증 결과
- 기본 placeholder 에셋 21장
- 선택한 기술 스택
- 키 입력 개인정보 정책 확인
- 로컬 저장 경로 정책 확인
- QA 테스트 환경 목록

## 문서 업데이트 원칙

- 구현 중 발견한 사실은 관련 문서에 즉시 반영합니다.
- 불변 조건을 바꿔야 하는 내용은 `AGENTS.md` 수정이 필요하므로 먼저 사용자 확인을 받습니다.
- 임시 아이디어는 README보다 각 보조 문서에 넣습니다.
- README는 사용자와 외부 기여자가 빠르게 이해할 수 있는 수준으로 유지합니다.
