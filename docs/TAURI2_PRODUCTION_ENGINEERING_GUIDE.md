# Tauri 2 Production Engineering Guide

## Chuẩn kiến trúc, công nghệ, kiểm thử, bảo mật và vận hành dự án desktop AI-first

| Thuộc tính | Giá trị |
| --- | --- |
| Phiên bản tài liệu | 1.0 — baseline đề xuất |
| Ngày biên soạn | 2026-12-26 |
| Đối tượng | Developer, Tech Lead, QA, Security Reviewer, AI Coding Agent |
| Phạm vi | Ứng dụng desktop đa nền tảng dựa trên Tauri 2, Rust và React + TypeScript |
| Mục tiêu | Correctness-first, maintainability-first, production-grade, local-first khi phù hợp |
| Trạng thái | Hướng dẫn kỹ thuật để áp dụng và hiệu chỉnh; chưa phải cấu hình đã chạy kiểm chứng trên repository đích |

> **Simple architecture. Strong types. Explicit invariants. Minimal dependencies. Deep testing. Enforceable quality gates.**
>
> Mục đích không phải cài nhiều công cụ nhất. Mục đích là tạo một hệ thống trong đó developer và AI Agent có thể thay đổi phần mềm tự chủ, kiểm tra được, nhất quán, và đưa ra bằng chứng rằng thay đổi đáp ứng yêu cầu trước khi được tích hợp.

---

## Mục lục

1. [Phạm vi, nguyên tắc và cách sử dụng](#1-phạm-vi-nguyên-tắc-và-cách-sử-dụng)
2. [Bản đồ công nghệ và quyết định mặc định](#2-bản-đồ-công-nghệ-và-quyết-định-mặc-định)
3. [Kiến trúc hệ thống và ranh giới tin cậy](#3-kiến-trúc-hệ-thống-và-ranh-giới-tin-cậy)
4. [Cấu trúc repository, frontend và Rust](#4-cấu-trúc-repository-frontend-và-rust)
5. [Chuẩn frontend](#5-chuẩn-frontend)
6. [Chuẩn Rust backend và native integration](#6-chuẩn-rust-backend-và-native-integration)
7. [IPC, contract và lỗi xuyên ngôn ngữ](#7-ipc-contract-và-lỗi-xuyên-ngôn-ngữ)
8. [Persistence và tính toàn vẹn dữ liệu](#8-persistence-và-tính-toàn-vẹn-dữ-liệu)
9. [Static analysis và architecture enforcement](#9-static-analysis-và-architecture-enforcement)
10. [Kiểm thử và xác minh tính đúng đắn](#10-kiểm-thử-và-xác-minh-tính-đúng-đắn)
11. [Bảo mật, dependency và native privileges](#11-bảo-mật-dependency-và-native-privileges)
12. [CI/CD và quality gate integrity](#12-cicd-và-quality-gate-integrity)
13. [Phát hành, nâng cấp và vận hành](#13-phát-hành-nâng-cấp-và-vận-hành)
14. [Quy trình làm việc dành cho đồng nghiệp và AI Agent](#14-quy-trình-làm-việc-dành-cho-đồng-nghiệp-và-ai-agent)
15. [Guardrail benchmark và quản trị chất lượng](#15-guardrail-benchmark-và-quản-trị-chất-lượng)
16. [Lộ trình áp dụng và tiêu chí mở rộng](#16-lộ-trình-áp-dụng-và-tiêu-chí-mở-rộng)
17. [Checklist và tài liệu tham khảo](#17-checklist-và-tài-liệu-tham-khảo)

## 1. Phạm vi, nguyên tắc và cách sử dụng

### 1.1. Bài toán

Tài liệu thiết kế baseline tái sử dụng cho desktop app có thể phát triển từ quy mô nhỏ tới vừa/lớn qua nhiều năm. Giả định ban đầu: một ứng dụng desktop được đóng gói bằng Tauri 2, có React chạy trong WebView, Rust thực hiện tác vụ native và nghiệp vụ, có thể làm việc cục bộ và gọi API từ xa nếu sản phẩm yêu cầu. Không giả định mọi dự án đều có database, đồng bộ cloud, tài khoản, hệ thống plugin hoặc nhiều cửa sổ.

Nếu ứng dụng có đặc thù như xử lý tài chính, y tế, dữ liệu cực kỳ nhạy cảm, multi-tenant, AI inference cục bộ, tài liệu do bên thứ ba gửi tới, hoặc mở rộng bằng plugin không tin cậy, cần threat model và tiêu chuẩn riêng. Tài liệu này không thay thế phân tích yêu cầu hoặc audit bảo mật chuyên ngành.

Mục tiêu phát triển:

- Phát hiện lỗi type, logic, invariant nghiệp vụ, concurrency, mất dữ liệu, authorization và dependency.
- Giảm sự phụ thuộc vào việc AI Agent tự đánh giá code của chính nó.
- Thực thi được kiến trúc, dependency policy và test contracts bằng máy.
- Giúp người bảo trì hiểu nhanh một tính năng, non-goal, luồng dữ liệu, nơi sửa và nơi kiểm tra.
- Hạn chế cảnh báo sai, lớp abstraction vô ích và dependency chồng chéo.
- Dùng phiên bản có thể tái lập, cập nhật có kiểm chứng.
- Không đánh đổi correctness, tính toàn vẹn dữ liệu và bảo mật lấy tốc độ phát triển.
- Không xây dựng trước hạ tầng mà sản phẩm chưa cần.

### 1.2. Ngôn ngữ quy chuẩn

| Từ khóa | Ý nghĩa |
| --- | --- |
| **MUST** / BẮT BUỘC | Quy định phải tuân thủ; ngoại lệ cần quyết định được phê duyệt. |
| **SHOULD** / NÊN | Lựa chọn mặc định có lý do rõ; có thể thay nếu chứng minh phù hợp hơn. |
| **MAY** / CÓ THỂ | Chỉ dùng khi chức năng hoặc rủi ro tương ứng xuất hiện. |
| **MUST NOT** / KHÔNG ĐƯỢC | Hành vi làm mất guardrail, phá ranh giới tin cậy hoặc tạo nguy cơ rõ ràng. |
| **CORE** | Nền tảng áp dụng ngay khi khởi tạo. |
| **FEATURE** | Thêm khi xây dựng tính năng cần nó; không cài dự phòng. |
| **SCALE/RISK** | Thêm theo bằng chứng về quy mô, rủi ro, thiếu năng lực kiểm tra. |
| **ALTERNATIVE** | Lựa chọn thay thế; không mặc định cài cùng công cụ đã chọn. |
| **DEFER** | Không đưa vào baseline; chỉ xem xét nếu điều kiện thay đổi. |

Tài liệu này là hướng dẫn đầy đủ; repository triển khai SHOULD có một `AGENTS.md` ngắn, trỏ đến các mục liên quan. Không sao chép mọi nội dung vào prompt dài. Công cụ, compiler và CI mới là cơ chế cưỡng chế; tài liệu giải thích lý do.

### 1.3. Thứ tự ưu tiên của quyết định

1. Yêu cầu và invariant nghiệp vụ.
2. Tính đúng đắn, an toàn, toàn vẹn dữ liệu.
3. Ranh giới kiến trúc, khả năng kiểm thử.
4. Bảo trì dài hạn, mức độ đơn giản.
5. Năng suất phát triển.
6. Tốc độ build/test (tối ưu sau khi có đo đạc).

Không tối ưu số dòng code hay số test. Không tối ưu số công cụ. Không ép tất cả feature vào một mẫu kiến trúc cứng nhắc nếu compiler, module visibility và test đơn giản đã đủ.

### 1.4. Quy tắc chống over-engineering

- Một trách nhiệm, một nguồn sự thật, một công cụ chính.
- Bắt đầu bằng module nội bộ. Tách crate/package khi cần ranh giới compiler, chia sẻ code, policy hoặc vòng đời độc lập.
- Không tạo generic repository, service locator, dependency injection container, event bus, CQRS, event sourcing hoặc microservices nếu chưa có vấn đề thực tế.
- Không tạo interface cho mọi struct/function, không bọc từng API của thư viện nếu wrapper không mang lại contract, security boundary hay khả năng thay thế cần thiết.
- Không chọn tool vì GitHub stars, số lượng rules hay benchmark quảng cáo. Kiểm tra tính bổ trợ và điểm mù trên fixtures thực tế.
- Công cụ báo cáo code unused, duplication, complexity hoặc heuristic security không phải là oracle. Review kết quả trước khi xóa/sửa.
- Mọi tính năng cần có tests tương xứng rủi ro; không cần 100% coverage hoặc mutation score tuyệt đối.
- Tính năng chưa có không cần framework đi kèm: chưa có HTTP thì không có reqwest; chưa có dữ liệu nghiệp vụ thì không cần SQLx; chưa có global state phức tạp thì không cần Zustand.
- Việc thay đổi guardrail phải có lý do, bằng chứng, owner; không được chỉ sửa rule để một PR đang lỗi trở thành xanh.

### 1.5. Cách đọc tài liệu

- Developer mới: mục 1–8, 10, 14 và checklist.
- Tech Lead: mục 2–4, 9, 12, 15–16.
- Security/Release: mục 7–8, 11–13.
- AI Agent: trước mỗi task đọc mục 14, sau đó các mục của subsystem cần sửa; chạy quality gates được khai báo trong repository thực.
- Nếu phiên bản repo cụ thể khác ví dụ, manifest, lockfile và CI đang được phê duyệt là nguồn hiện trạng; muốn đổi chuẩn phải tạo đề xuất/ADR.

## 2. Bản đồ công nghệ và quyết định mặc định

### 2.1. Tổng quan stack

| Trách nhiệm | Mặc định | Mức | Lý do / Điều kiện |
| --- | --- | --- | --- |
| Native desktop | Tauri 2 | CORE | Runtime nhẹ, OS WebView, IPC và plugin capabilities. |
| Frontend UI | React, major ổn định tương thích | CORE | Hệ sinh thái mạnh, component model, tài liệu và đào tạo agent. |
| Static typing | TypeScript strict | CORE | Compile-time contract và refactor an toàn hơn. |
| Frontend tooling | Vite | CORE | Phù hợp frontend bundle tĩnh. |
| JS package manager | pnpm | CORE | Lockfile, dependency governance, quản lý workspace nếu cần. |
| Rust toolchain | Stable Rust + Cargo | CORE | Compiler, ownership, type/lifetime checking. |
| Serialization | serde, serde_json khi dùng JSON | CORE/FEATURE | Typed wire format. |
| Domain errors | thiserror khi có error enum | CORE | Lỗi có ngữ nghĩa và phân loại. |
| UI routing | TanStack Router | FEATURE | Type-safe routes nếu có nhiều màn hình/navigation. |
| Async data | TanStack Query | FEATURE | Cache, mutations, invalidation cho data từ Rust và API. |
| UI state | React state/reducer | CORE | Mặc định đơn giản. Zustand chỉ khi shared state phức tạp. |
| UI design | Tailwind CSS + shadcn/ui, một hệ primitive | FEATURE | Năng suất + kiểm soát component source; kiểm tra WebView tối thiểu. |
| Form | React Hook Form | FEATURE | Form nhiều trường hoặc validation phức tạp. |
| Runtime schema | Zod | FEATURE | Validate input không đáng tin ở frontend, không lặp Rust domain. |
| Async Rust | Tokio thông qua runtime phù hợp Tauri | FEATURE | Async IO, synchronization; không tạo runtime thừa. |
| Local persistence | SQLite + SQLx | FEATURE | Transaction/constraints và query macros kiểm tra schema. |
| Network | reqwest, Rust | FEATURE | Native HTTP boundary, timeouts, errors và kiểm soát credentials. |
| Observability | tracing hoặc Tauri log | FEATURE | Structured logging, chẩn đoán; không nhân đôi logging stack. |
| IPC typing | Typed wrapper + contract tests; Specta khi cần | CORE/FEATURE | Chặn drift Rust–TS; codegen có chi phí tương thích. |
| Frontend lint | ESLint + typescript-eslint + React Hooks | CORE | Type-aware checks và hệ sinh thái rules. |
| Formatter | Prettier / rustfmt | CORE | Formatting deterministic và phân biệt style với logic. |
| Rust lint | Clippy | CORE | Compiler-aware analysis; chọn rules có giá trị. |
| Architecture | dependency-cruiser; Cargo boundaries | CORE | Enforce dependency direction. |
| Dependency policy | cargo-deny; npm SCA | CORE | Security advisory, license/source policy, banned deps. |
| Frontend tests | Vitest + React Testing Library | CORE | Unit, component, integration. |
| Rust tests | cargo test | CORE | Unit, integration, doctest. |
| Desktop tests | WebdriverIO + Tauri service | FEATURE | Native integration smoke trước phát hành. |
| Dead code | Knip / cargo-machete | FEATURE | Phát hiện hygiene issues, triage trước blocking. |
| Deep verification | proptest, cargo-mutants, cargo-llvm-cov | SCALE/RISK | Invariants, chất lượng test, coverage evidence. |
| Source security | CodeQL nếu có quyền; Semgrep chọn lọc | FEATURE/RISK | SAST; không thay thế threat modeling. |
| Secrets | Gitleaks hoặc platform scanner | CORE | Phát hiện credential leakage. |
| CI governance | GitHub Actions / tương đương, protected checks | CORE | Merge chỉ khi đánh giá độc lập thành công. |

Major version cụ thể được chọn khi bootstrap và được pin trong manifest/lockfile. React 19, Tailwind 4 và hệ sinh thái mới là hướng lựa chọn nếu tương thích OS, plugin và toolchain dự án. Không bắt buộc dùng bản mới nhất hoặc pre-release. Các hướng dẫn cập nhật theo phiên bản tại mục 17.

### 2.2. Những quyết định không mặc định

| Giải pháp | Khi nào cân nhắc | Vì sao chưa chọn |
| --- | --- | --- |
| Next.js / TanStack Start | Có companion web app cần SSR, server routes; chia sẻ phần UI thuần với desktop | Tauri đóng gói frontend static; backend Rust đã giải quyết luồng nghiệp vụ. |
| Redux Toolkit, Jotai, XState | Global workflows hoặc state model thực sự cần mô hình tương ứng | Dễ tăng nhiều nguồn state nếu dùng cùng Query và Zustand. |
| Nx / Turborepo | Nhiều app/package, build graph phức tạp và cần cache/orchestration | Một app + một Rust workspace không cần monorepo platform. |
| Diesel / SeaORM | Có use case ORM/query-builder, team có kinh nghiệm, migration có lợi | SQLx đã đủ cho phần lớn SQLite desktop; rusqlite đơn giản hơn nếu đồng bộ. |
| Axum/Actix server local | Có client/process ngoài Tauri cần truy cập API | HTTP localhost tăng bề mặt tấn công và vận hành nếu IPC đủ. |
| Sidecar, gRPC, Protobuf | Binary ngoại vi, process isolation, interoperable protocol | Không cần cho IPC thông thường. |
| Full microservice architecture | Ranh giới triển khai độc lập thực sự | Desktop nên ưu tiên modular monolith. |
| ESLint + Biome + Oxlint cả ba | Migration thử nghiệm trên fixtures | Trùng lặp lint/format, khó xử lý diagnostic. |
| SonarQube + CodeQL + Semgrep mặc định | Tổ chức có governance và điểm mù riêng từng engine | Chi phí và số lượng cảnh báo dễ vượt giá trị. |
| Formal verification toàn app | Subsystem đặc biệt cần chứng minh toán học | Tích hợp khó, không thay integration tests. |

## 3. Kiến trúc hệ thống và ranh giới tin cậy

### 3.1. Kiến trúc mặc định: modular desktop application

```mermaid
flowchart TD
    USER[Người dùng] --> UI[React WebView]
    UI --> FE[Feature API / Typed IPC adapter]
    FE --> IPC[Tauri command boundary]
    IPC --> APP[Application use cases]
    APP --> DOMAIN[Domain types and invariants]
    APP --> DB[SQLite adapter]
    APP --> OS[Native OS adapter]
    APP --> NET[External API adapter]
    DB --> DATA[(Local data)]
    OS --> FILES[Files / Keychain / OS]
    NET --> SERVICE[Remote service]
```

Không cần web server thứ hai. WebView không phải trust root: frontend có thể bị lỗi, bị injection hoặc gửi payload độc hại. Rust không được tin input chỉ vì giao diện đã validate. Backend Rust vẫn là process trên máy người dùng; không phải security boundary thay cho server đối với license/authentication cloud hay dữ liệu remote.

| Layer | Trách nhiệm | KHÔNG chịu trách nhiệm |
| --- | --- | --- |
| Presentation | UI, accessibility, form, feedback, navigation | Quyết định authorization, transaction cuối cùng, lưu secrets. |
| Frontend feature API | Query/mutation, UI DTO mapping, cache invalidation | Mở quyền native tuỳ ý. |
| IPC | Deserialize, validation boundary, command dispatch, public errors, capability check | Chứa toàn bộ domain logic hoặc SQL dài. |
| Application use case | Điều phối nghiệp vụ, transaction/configuration boundary, cancellation | Phụ thuộc React/WebView, chi tiết UI. |
| Domain | Types, invariants, state transitions, algorithm thuần | Tauri, file system, HTTP, DB implementation. |
| Infrastructure/native | DB, file, network, OS integration, concrete adapters | Quyết định business rules độc lập ngoài use case. |
| Composition root | Khởi tạo dependency, application state, register commands/plugins | Nghiệp vụ. |

### 3.2. Luật dependency

- Frontend `app` ghép features và providers; `features` sử dụng `shared` và public API của feature khác nếu thật sự cần; `shared` không import ngược `app` hoặc `features`.
- Feature nội bộ không được deep-import implementation của feature khác. Khi cần giao tiếp, sử dụng public API hoặc điều phối ở screen/app.
- Module shared UI không gọi IPC trực tiếp.
- Mọi `invoke` nghiệp vụ đi qua boundary có tên command, DTO và mapping errors rõ ràng.
- Rust core không phụ thuộc Tauri, tauri plugin, HTTP client hoặc SQLite implementation, nếu đã tách core thuần.
- Application composition phụ thuộc core/adapter; adapter triển khai contract khi abstraction được yêu cầu; core không import implementation adapter.
- Test code không là dependency của production code; generated code có vị trí và provenance rõ.
- Không có circular imports chạy runtime, và type-only cycles cần được phát hiện/đánh giá theo policy. Không bỏ qua cycle chỉ vì hiện tại bundler compile được.
- Module mặc định private; export public surface cần thiết, không `pub` hoặc barrel export tất cả.
- Không tạo class/repository interface giả chỉ để đạt hình thức Clean Architecture; compiler visibility là cơ chế đơn giản đầu tiên.

### 3.3. Luồng chức năng điển hình

Ví dụ người dùng đổi tên một project:

1. React hiển thị form và validation trải nghiệm (ví dụ không cho tên trống).
2. Mutation gọi feature API; feature API gọi typed IPC.
3. IPC deserialize payload, validate và trả lỗi typed nếu input không hợp lệ.
4. Application use case kiểm tra project tồn tại và điều kiện nghiệp vụ, thực hiện thay đổi đúng transaction.
5. Database constraints ngăn trạng thái invalid ngay cả nếu bug xuất hiện ở tầng application.
6. Command trả DTO an toàn, không lộ đường dẫn máy người dùng/SQL/secret ngoài nhu cầu.
7. Frontend cập nhật hoặc invalidate đúng query key, hiển thị kết quả.
8. Unit tests kiểm tra invariant; DB integration tests xác nhận transaction/constraints; E2E xác nhận UI-IPC-persistence.

Không chuyển nghiệp vụ quan trọng xuống frontend để tiện demo. Không cho React cập nhật state như thể DB đã lưu thành công nếu chưa xử lý rollback của optimistic update.

### 3.4. Chọn ranh giới phù hợp theo độ lớn

- **Nhỏ/POC nghiêm túc:** Một crate `src-tauri` với module `commands`, `application`, `domain`, `infra` khi có nhu cầu. Test domain trực tiếp.
- **Mặc định cho dự án có business logic đáng kể:** Hai crate, `src-tauri` và `crates/app-core`. Core tách khỏi runtime Tauri để nhanh kiểm thử và enforce imports ở compile-time; adapters và composition trong desktop crate.
- **Khi lớn:** Tách `storage-sqlite`, `network-client`, `import-parser` hoặc subsystem khác nếu có lý do thực (reuse, dependency isolation, parser fuzzing, ownership/team, compile boundary).
- Không tách crate chỉ vì folder có nhiều files. Không dùng microservice cho domain module thông thường.

## 4. Cấu trúc repository, frontend và Rust

### 4.1. Repository layout đề xuất

Cây dưới là kiến trúc mục tiêu, không phải toàn bộ file/folder cần tạo ngay. Folder được đánh dấu tùy chọn chỉ tạo khi có code thật. Ví dụ dùng một frontend ở repo root, Cargo workspace ở root; nếu repo thực đang khác, giữ layout tương đương và chuẩn hóa scripts, không di chuyển vô ích.

```text
project/
├── AGENTS.md                        # hướng dẫn ngắn cho agent; trỏ policy/verify
├── README.md                        # bootstrap, platform support, run/test/build
├── Cargo.toml                       # Cargo workspace (nếu có nhiều crate)
├── Cargo.lock                       # commit vì đây là ứng dụng
├── rust-toolchain.toml              # Rust stable đã kiểm chứng, rustfmt/clippy
├── .cargo/
│   └── config.toml                  # aliases và cấu hình cần thiết, không chứa secret
├── package.json                     # scripts và JS deps
├── pnpm-lock.yaml                   # commit
├── pnpm-workspace.yaml              # workspace/security settings khi cần
├── index.html
├── vite.config.ts
├── tsconfig.json
├── tsconfig.app.json               # nếu template tách app/tooling
├── tsconfig.node.json
├── eslint.config.mjs
├── .prettierrc.json
├── .prettierignore
├── .dependency-cruiser.cjs          # kiến trúc frontend
├── deny.toml                        # Rust dependency policy
├── vitest.config.ts                # hoặc tích hợp cấu hình Vite
├── knip.json                        # tùy chọn sau khi cấu hình entrypoints
├── .gitignore
├── .editorconfig
├── .github/
│   ├── CODEOWNERS
│   └── workflows/
│       ├── quality.yml
│       ├── security.yml             # tùy chọn nếu tách lịch quét
│       └── release.yml             # chỉ khi phân phối
├── src/                            # React
│   ├── app/
│   ├── features/
│   ├── shared/
│   └── main.tsx
├── public/                         # assets tĩnh cần phục vụ trực tiếp
├── src-tauri/                      # native desktop crate
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── capabilities/
│   ├── permissions/                # custom permissions nếu cần
│   ├── icons/
│   ├── migrations/                 # nếu dùng SQLx
│   ├── src/
│   └── tests/
├── crates/
│   └── app-core/                    # chỉ tách khi domain đủ ý nghĩa
│       ├── Cargo.toml
│       ├── src/
│       └── tests/
├── .sqlx/                           # nếu dùng query macros offline, theo workspace
├── tests/
│   ├── e2e/                        # native WebdriverIO specs khi có
│   └── guardrails/                 # fixtures tốt/xấu cho rules quan trọng
├── scripts/                        # orchestration nhỏ, nếu cần
└── docs/
    ├── architecture.md             # tóm tắt diagram, modules, dependency policies
    ├── adr/                        # quyết định lớn có trade-off
    ├── invariants.md               # business rules đã chốt và test mapping
    ├── security.md                 # trust boundary, policies, threat model
    └── release.md                  # platform, packaging, update, recovery
```

- Tên folder và file chỉ là convention đề xuất. Các rules phải phản ánh path thực tế; rename là thay đổi kiến trúc có review.
- Không tạo package `packages/shared` nếu chưa có app thứ hai. `src/shared` đã đủ.
- `dist`, `target`, test outputs, logs, local DB, secrets và build caches không commit; `Cargo.lock`, `pnpm-lock.yaml`, migration, metadata `.sqlx` và generated bindings nếu được lựa chọn làm contract phải commit.
- Đừng commit file môi trường có secret. Có thể commit mẫu `.env.example` không chứa secret.
- Nếu chưa có Cargo workspace, để `Cargo.lock`, tool commands và cấu hình trong crate root thực tế. Không tạo workspace chỉ để có cấu trúc đẹp.

### 4.2. Frontend feature-first layout

```text
src/
├── main.tsx
├── app/
│   ├── App.tsx
│   ├── providers.tsx                # QueryClient, theme, global error boundary
│   ├── router.tsx                   # nếu dùng router
│   ├── routes/                      # route composition, không nhồi business logic
│   └── styles/
│       └── globals.css
├── features/
│   ├── projects/
│   │   ├── api/
│   │   │   ├── projects-api.ts      # gọi typed IPC
│   │   │   └── projects-queries.ts  # query keys, query/mutation definitions
│   │   ├── components/
│   │   │   ├── ProjectList.tsx
│   │   │   └── RenameProjectForm.tsx
│   │   ├── model/
│   │   │   ├── project-types.ts    # UI-only types nếu cần
│   │   │   └── rename-schema.ts    # UI input validation nếu cần
│   │   ├── hooks/                   # logic React chuyên biệt
│   │   ├── ProjectList.test.tsx      # colocate test khi phù hợp
│   │   └── index.ts                 # public surface có chọn lọc
│   └── settings/
│       ├── components/
│       ├── api/
│       └── index.ts
└── shared/
    ├── ui/                         # design primitives; không biết feature
    ├── ipc/
    │   ├── client.ts                # wrapper, mapping transport error
    │   ├── contracts.ts             # type contract nhỏ, hand-maintained nếu cần
    │   └── generated/              # nếu codegen, không sửa tay
    ├── lib/                        # utility thuần, không thành dumping ground
    ├── hooks/                      # reusable generic hooks
    └── testing/                    # test helpers; cấm production import
```

Feature nhỏ có thể chỉ gồm `ProjectPanel.tsx`, `projects-api.ts`, `index.ts` và test. Không bắt buộc đủ `hooks/model/api/components` nếu mỗi folder chỉ có một file vô nghĩa.

**Quy tắc ownership:** code có business/context rõ đặt trong feature. Chỉ đưa vào shared khi logic thật sự độc lập, có người dùng thứ hai hoặc là primitive chung có contract rõ. Không tạo `utils.ts` toàn repository. Không biến provider thành global service locator.

### 4.3. Rust layout

```text
src-tauri/
├── src/
│   ├── main.rs                     # entry point mỏng
│   ├── lib.rs                      # cấu hình builder, plugin, setup, run
│   ├── app_state.rs                 # composition state
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── projects.rs             # IPC boundary
│   │   └── settings.rs
│   ├── ipc/
│   │   ├── mod.rs
│   │   ├── dto.rs                  # hoặc DTO theo feature khi lớn
│   │   └── error.rs                # public wire errors
│   ├── application/                # use cases điều phối adapter và domain
│   │   ├── mod.rs
│   │   └── projects.rs
│   └── infra/
│       ├── mod.rs
│       ├── db/                     # SQLite, migrations, concrete query code
│       ├── files/                  # native FS adapter, nếu có
│       ├── network/                # reqwest client, nếu có
│       └── secrets/                # keychain adapter, nếu có
├── migrations/
└── tests/
    ├── ipc_contract.rs
    └── persistence.rs

crates/app-core/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── projects/
│   │   ├── mod.rs
│   │   ├── model.rs                # ProjectId, Name, invariants
│   │   └── rules.rs
│   └── jobs/                       # chỉ nếu có job domain
└── tests/
    └── project_properties.rs
```

Nếu không tách crate, `domain/` trong `src-tauri/src` có cùng trách nhiệm với `app-core`. Không tạo reference ngược hoặc lưu Tauri `AppHandle` trong domain types. Use case cần transaction và IO có thể đặt tại desktop application module; phần thuật toán/invariant nằm core. Khi phát sinh nhu cầu tách use case để chạy ngoài Tauri, định nghĩa port/trait nhỏ đúng use case thay vì dựng generic abstraction.

### 4.4. Naming, public API và cấu hình

- TS: component PascalCase, function camelCase, file kebab-case hoặc PascalCase theo convention nhất quán; type mang tên domain. Rust: snake_case function/module, PascalCase type; theo rustfmt.
- Tách domain entity, persistence row, IPC DTO và UI view model khi semantics khác nhau. Không tạo bốn bản sao giống hệt chỉ vì có bốn layer.
- Cross-feature dependency qua public API; tránh barrel lớn gây cycle. Generated bindings nằm một chỗ; code review metadata, không sửa tay.
- Chỉ một chỗ đọc cấu hình ứng dụng; validate startup. Tách development/test/production data paths, không cho test chạm dữ liệu người dùng.
- Tool configuration ở root thích hợp. CI sử dụng scripts giống developer; không có lệnh kiểm tra riêng bí ẩn.
- ADR ngắn: context, decision, alternatives, trade-offs, consequences, verification, review trigger. Chỉ ghi quyết định có tính lâu dài, không viết ADR cho mọi thay đổi nhỏ.

## 5. Chuẩn frontend

### 5.1. React + Vite thay cho full-stack meta-framework

Tauri phục vụ bundle HTML/CSS/JS trong WebView của hệ điều hành. Tính năng SSR, server actions, HTTP routing và framework server ở Next.js hoặc TanStack Start không tự nhiên trở thành backend desktop. Dùng Vite giảm cấu hình, dependency, khác biệt dev/production và code path chỉ phục vụ server. Nếu sau này có companion web product, có thể chia sẻ component/domain DTO phù hợp qua package; không ép desktop mang server framework ngay bây giờ.

- React functional components, hooks, composition; không sử dụng class components mới nếu không có lý do.
- Strict Mode ở development; effect phải cleanup và idempotent, không dùng effect để đồng bộ state dư thừa.
- Vite build chỉ là bundle/transpile; phải chạy `tsc` riêng. Không coi build thành công là type safety.
- Xác định OS/WebView tối thiểu; cấu hình build target và CSS support tương ứng. Windows WebView2, macOS WKWebView và Linux WebKitGTK có đặc tính khác nhau; test trên OS thực.
- Dev server chỉ dùng development. Không ship hot reload, debug endpoint, test plugin hoặc remote code mặc định vào sản phẩm.

### 5.2. Routing

**TanStack Router** là lựa chọn mặc định nếu có navigation đủ phức tạp: typed route params, search params, nested layouts, route loader. Dùng hash history nếu môi trường phân phối static cần reload/deeplink nội bộ mà không có history fallback; dùng memory history khi navigation chỉ nội bộ, không cần URL. Xác minh khả năng refresh, back/forward và deep link trong packaged app, không chỉ Vite dev server.

- Route composition nằm ở `app/routes`. Screen import feature public API.
- Search/route params là input không đáng tin; validate rồi map sang typed domain IDs.
- Không dùng router loader để tạo tác dụng phụ nghiệp vụ khó kiểm soát; mutation thực hiện khi có hành động rõ.
- React Router là alternative tốt nếu team/codebase đã có; không dùng song song.
- App single-screen có thể chưa cần router. Không đưa full TanStack Start thay cho TanStack Router chỉ vì cùng hệ sinh thái.

### 5.3. State ownership và TanStack Query

| Dữ liệu | Nguồn sự thật | Cách truy cập |
| --- | --- | --- |
| Modal, expanded, hover, form UI nhỏ | React component | useState/useReducer |
| Route, search, selected view cần navigation | Router | Typed route state |
| Project list/detail, dữ liệu đọc từ IPC | Rust/database | TanStack Query cache |
| Workspace layout hoặc selection toàn app | React Context hoặc Zustand khi thực sự cần | Shared UI store |
| User settings | Rust/Tauri Store hoặc nơi lưu được chọn | Typed settings API |
| Business record, history, durable job state | Rust/SQLite | Use cases qua IPC |
| Authentication token, encryption key | OS keychain/secret adapter | Không đưa vào global frontend store |

TanStack Query hữu ích cho async state, deduplicate fetch, cache, status/error, stale invalidation, optimistic update có rollback. Nó không phải database hoặc state machine nghiệp vụ. Với Query:

- Query key có cấu trúc, bao gồm identity/filter có ảnh hưởng kết quả. Định nghĩa key factory nhỏ khi nhiều query cùng feature.
- Invalidate đúng key sau mutation; optimistic update có snapshot rollback, reconcile từ Rust. Không optimistic update cho thao tác rủi ro mất dữ liệu nếu chưa thiết kế.
- Query function phải reject khi IPC thất bại hoặc map result lỗi nhất quán. Không trả `undefined` như success.
- IPC local không phụ thuộc internet có thể đặt `networkMode: "always"` ở query phù hợp; đừng bật cho toàn bộ remote APIs. Mặc định Query có hành vi liên quan online state.
- Retry chỉ với failure transient phù hợp và operation idempotent. Không retry mutation tạo side effect một cách máy móc.
- Xử lý refetch-on-focus, staleTime, GC và cancellation theo semantics local/remote; đừng đặt toàn bộ query luôn cache vô hạn.
- Không copy Query data sang Zustand để quản lý tiếp. Derived views được tính từ nguồn sự thật.

Bắt đầu React state trước. Zustand phù hợp khi shared UI state phức tạp qua nhiều feature, cần selectors, subscription rõ ràng. Redux Toolkit/Jotai/XState chỉ thay thế hoặc dành cho use case đặc biệt có state model rõ, không chồng ba store.

### 5.4. UI stack, accessibility và tương tác desktop

| Công cụ | Dùng khi | Trade-off |
| --- | --- | --- |
| Tailwind CSS 4 | Styling hiện đại, WebView tối thiểu hỗ trợ CSS cần thiết | Không giả định CSS mới chạy trên mọi OS cũ; chọn phiên bản phù hợp hoặc CSS thường. |
| shadcn/ui | Cần tập component nhất quán, source code customize được | Component copy vào repo là trách nhiệm bảo trì, cập nhật bảo mật/a11y. |
| Radix UI hoặc Base UI | Chọn một primitive family cho design system | Không mix hai bộ primitive tùy tiện; kiểm tra license và keyboard support. |
| Lucide React | Icon thông thường | Icon phải có accessible name khi nút chỉ có biểu tượng. |
| React Hook Form | Form phức tạp, nhiều fields/errors | Form đơn giản dùng HTML + React state. |
| Zod | Parse/validation runtime | Không phải validation Rust cuối cùng; không sinh schema mọi type vô lý. |
| TanStack Table / Virtual | Table lớn, virtualization thật sự cần | Phức tạp keyboard/accessibility; kiểm tra trước khi tối ưu. |
| Sonner hoặc toast tương đương | Feedback ngắn hạn | Lỗi quan trọng cần hiển thị bền vững, không chỉ toast. |
| Storybook | Design system nhiều component/reuse/team | Chưa cần nếu ít components và tests trực tiếp đủ. |
| Framer Motion / Motion | Animation có giá trị UX | Respect prefers-reduced-motion; đừng thêm nếu CSS đủ. |

Ứng dụng desktop production phải chú ý keyboard navigation, focus management, native menu/shortcuts, platform conventions, high-DPI, window resize, multi-monitor, font scaling, screen reader, dark/light theme, drag/drop nếu cần. Không chỉ test giao diện trong browser. Dùng semantic HTML trước; aria không sửa được interaction sai. `eslint-plugin-jsx-a11y` và axe-core bổ trợ nhau nhưng không thay kiểm tra keyboard và screen reader cho flow quan trọng.

### 5.5. TypeScript correctness policy

Ví dụ phần `compilerOptions` cho app tsconfig (merge vào template hiện hành; không overwrite moduleResolution, target, lib hoặc references vô điều kiện):

```json
{
  "compilerOptions": {
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,
    "noImplicitOverride": true,
    "forceConsistentCasingInFileNames": true,
    "verbatimModuleSyntax": true,
    "noEmit": true
  }
}
```

Lý do:

- `strict` giảm unsafe null, implicit any, function variance sai.
- `noUncheckedIndexedAccess` yêu cầu xử lý phần tử có thể không tồn tại.
- `exactOptionalPropertyTypes` phân biệt thuộc tính không có với giá trị undefined; đặc biệt quan trọng khi serialize IPC.
- `noImplicitReturns` và switch fallthrough giúp tránh logic thiếu đường trả về.
- `verbatimModuleSyntax` làm rõ import type/value, giảm bất ngờ phát sinh do emit.
- Với Vite template có project references, chạy `tsc -b`; nếu dùng một tsconfig app độc lập, chạy `tsc --noEmit -p tsconfig.app.json` và kiểm tra tooling config riêng khi có. Không copy command không phù hợp cấu hình.

Quy tắc code:

- Dùng `unknown` cho payload chưa validate; parse rồi mới sử dụng.
- Không `as any`, double cast, `@ts-ignore`, `! FIXME` để lách lỗi. Ngoại lệ có giải thích và scope nhỏ; ưu tiên kiểm tra type có thật.
- Dùng discriminated union cho trạng thái thay vì nhiều boolean có thể mâu thuẫn. Xử lý hết variant.
- Dùng branded types nếu ID khác nhau dễ bị nhầm ở frontend, không brand bằng cast tùy ý.
- Không sử dụng `number` cho số nguyên 64-bit ngoài vùng biểu diễn an toàn của JS, hoặc tiền thập phân cần chính xác; định nghĩa wire format rõ tại IPC.
- Không catch rồi im lặng; reject/return lỗi có ngữ nghĩa, log phù hợp và hiển thị state.
- Không bỏ promise; `void` chỉ dùng khi cố ý fire-and-forget, có error handler rõ.
- Không dùng type assertion để biến dữ liệu API thành tin cậy. TypeScript bị xóa tại runtime.

Ví dụ trạng thái:

```ts
type SaveState =
  | { status: "idle" }
  | { status: "saving" }
  | { status: "saved"; savedAt: string }
  | { status: "failed"; message: string };

function assertNever(value: never): never {
  throw new Error("Unhandled state variant");
}
```

`assertNever` dùng cho exhaustiveness của union đã validate; không dùng thay cho kiểm tra input từ boundary.

### 5.6. Runtime validation và HTTP client

- Zod parse forms, settings nhập từ file, external API/IPC output khi chưa bảo đảm contract. Nếu parse thất bại, xử lý lỗi rõ, không cast qua để tiếp tục.
- Zod không cần lặp invariant sâu thuộc Rust; frontend validation là UX và bảo vệ boundary của chính nó.
- Valibot/ArkType là alternatives khi có bằng chứng phù hợp hơn; Ajv khi contract chính là JSON Schema, schema validation bên ngoài. Chọn một ưu tiên; runtime validation và TS typegen không phải một việc.
- Rust reqwest là mặc định khi network request gắn với credential, OS/nội bộ hoặc domain. Nếu frontend trực tiếp gọi public HTTP API không có secret, native `fetch` hoặc Tauri HTTP plugin với scopes phù hợp có thể đủ.
- Không cài Axios nếu fetch/reqwest đã giải quyết. CORS không phải lý do tự động cấp HTTP plugin quyền truy cập tất cả URL.
- Không nhúng service credential vào environment variables của Vite; giá trị expose vào bundle có thể đọc được.

## 6. Chuẩn Rust backend và native integration

### 6.1. Crate và trách nhiệm cụ thể

| Crate/tool | Mức | Lý do, lưu ý |
| --- | --- | --- |
| tauri / tauri-build | CORE | Native bootstrap, commands, lifecycle, capabilities. Đồng bộ major JS và Rust. |
| serde | CORE | Typed serialization, cần thiết ở IPC/persistence boundary. |
| serde_json | FEATURE | JSON value cho payload mở thực sự; ưu tiên struct thay vì JSON động. |
| thiserror | CORE | Derive error cho typed domain/adapter/public errors. |
| anyhow | FEATURE | Context chain cho application shell/infra nếu không cần code lỗi typed ở tầng đó. Không expose anyhow/error chain thẳng ra UI. |
| tokio | FEATURE | Async IO/tasks, synchronization, timeout/cancellation. Chỉ bật Cargo features cần thiết. |
| tracing / tracing-subscriber | FEATURE | Structured events, spans, log filtering; bridge plugin-log nếu cần thay vì hai pipeline độc lập. |
| reqwest | FEATURE | HTTP native, timeout, TLS, connection reuse. Feature chọn đúng TLS/proxy policy. |
| uuid | FEATURE | Identifiers độc lập; chọn version theo semantics. |
| chrono hoặc time | FEATURE | Timezone/format/time arithmetic; chọn một chính. |
| garde hoặc validator | SCALE/RISK | Nhiều DTO cần declarative validation; không thay invariant domain. |
| secrecy / zeroize | RISK | Giảm secret leakage/memory exposure ở các trường hợp phù hợp; không đảm bảo khóa bí mật ở mọi copy. |
| keyring/OS credential store | FEATURE/RISK | Lưu credential native khi hỗ trợ nền tảng; thử hành vi Linux keyring/session, lỗi lock/unavailable. |
| rayon | SCALE | CPU-bound work song song có lợi sau thiết kế, không chạy blocking work trên UI/async executor. |
| tokio-util | FEATURE | CancellationToken hoặc tiện ích IO nếu lifecycle complexity yêu cầu. |
| tracing-appender | FEATURE | File logging/rotation nếu cần và phù hợp policy; có giới hạn disk/retention. |
| Axum/Actix, tonic | DEFER | Local server/remote protocol chỉ khi consumer ngoài IPC thật sự tồn tại. |

Rust standard library luôn là lựa chọn đầu cho giải pháp đơn giản. Không thêm crate chỉ để tránh ba dòng code an toàn, nhưng không tự viết crypto, parser phức tạp, TLS, DB driver hoặc protocol đã có thư viện trưởng thành.

### 6.2. Domain modeling chống lỗi

Tận dụng ownership, private fields, newtype, enum, `Result`, `Option`, constructors và exhaustive matching.

Ví dụ minh họa (không phải implementation repo hoàn chỉnh):

```rust
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectName(String);

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("project name is empty")]
    EmptyName,
    #[error("project name is too long")]
    NameTooLong,
}

impl ProjectName {
    pub fn try_new(raw: &str) -> Result<Self, DomainError> {
        let normalized = raw.trim();

        if normalized.is_empty() {
            return Err(DomainError::EmptyName);
        }

        if normalized.chars().count() > 120 {
            return Err(DomainError::NameTooLong);
        }

        Ok(Self(normalized.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
```

Điều kiện tối đa 120 Unicode scalar values chỉ là ví dụ; phải xác định domain muốn đo bytes, ký tự Unicode hay grapheme clusters. Nếu cần normalize Unicode, case-insensitive uniqueness, collation hoặc ID generation, định nghĩa và test rõ. Không derive Deserialize trực tiếp cho invariant newtype nếu nó cho phép bypass constructor; deserialize thành DTO rồi `TryFrom`, hoặc custom deserialization gọi validated constructor.

- Chọn `u64`, `i64`, decimal/fixed-point theo domain. Dùng checked arithmetic cho overflow có thể xảy ra; không dựa vào debug build panic.
- `Option` cho absence hợp lệ, `Result` cho failure. Không sử dụng giá trị sentinel như ID 0/chuỗi rỗng khi nó mơ hồ.
- State transition mô hình hóa bằng enum/function thay cho nhiều flags. Không nhảy state không hợp lệ.
- Error classification phải phân biệt input invalid, missing, conflict, permission, transient IO, internal.
- Không expose fields mutable làm hỏng invariant. Tách function thuần khỏi IO để test sâu.
- `unsafe` không mặc định cấm ở mọi dependency/FFI (Tauri có native internals), nhưng code core do team sở hữu SHOULD forbid unsafe. Nếu cần FFI riêng, cô lập crate/module, lập safety contract, review chuyên biệt.

### 6.3. Error handling

Typed domain errors (`thiserror`) giúp use case, UI và tests phân biệt lỗi. `anyhow` thuận tiện khi chỉ cần contextual error tại composition/CLI/diagnostics; không biến mọi lỗi thành String hoặc generic anyhow ở API boundary.

- `?` (toán tử propagating error) dùng khi caller có trách nhiệm xử lý. Map lỗi có ngữ nghĩa ở boundary phù hợp.
- Không `unwrap()`, `expect()`, `panic!()` cho input của người dùng, file IO, network, DB hay UI events. Chấp nhận trong tests hoặc invariant nội bộ thực sự đã chứng minh; giải thích nếu cần.
- Không ignore `Result` bằng `let _ = ...` ở thao tác có ý nghĩa. Cleanup best-effort có thể log lỗi và xác định non-fatal rõ.
- Không log raw credentials, query params nhạy cảm, personal content, full path nếu không cần. Internal diagnostic có thể dùng trace ID; wire error trả code ổn định, message an toàn và chi tiết được allowlist.
- Một lỗi startup migration/DB corruption không được silent reset local data: hướng dẫn recovery và backup.

### 6.4. Async, background tasks và state

Sử dụng runtime Tauri thích hợp và Tokio primitives phù hợp. Không tạo một Tokio runtime mới cho từng command, không gọi blocking sleep/IO trong async command.

- Tác vụ dài: API start trả ID, tiến độ qua Tauri Channel (stream/progress) hoặc events cho notification thích hợp; API cancel với cancellation thực sự, API status.
- Tauri events không nên trở thành universal event bus hoặc API nghiệp vụ ngầm; không gửi secrets lên event broadcast.
- Giới hạn số job đồng thời, kích thước queue, retries, timeout. Tránh spawn không giới hạn.
- CPU-bound chạy trên blocking pool giới hạn hoặc worker phù hợp; `spawn_blocking` không tự bảo đảm task đang chạy có thể bị abort, cần cooperative cancellation và shutdown policy.
- Không giữ mutex qua `.await` nếu không có lý do; giảm critical section, lấy snapshot rồi thả lock. Nếu cần lock async, vẫn phải thiết kế order và deadlock avoidance.
- Tauri managed State chứa pool/client/service hoặc state thực sự chia sẻ; không global mutable singleton cho mọi dữ liệu. clone handle phù hợp, không clone toàn bộ dữ liệu lớn.
- Shutdown: ngừng nhận job mới, cancel hoặc chờ job theo policy, flush durable changes. Không hứa mọi task sống qua crash nếu không có persistence.
- Không thiết kế scheduler/job manager riêng nếu chỉ có một thao tác ngắn đồng bộ; thêm khi có công việc background thật.

### 6.5. Plugin và native features

| Plugin/feature | Thời điểm |
| --- | --- |
| dialog | Chọn file/folder, confirm native khi phù hợp. |
| fs | Frontend cần đọc/ghi file được scoped; ưu tiên command Rust nghiệp vụ cho dữ liệu nhạy cảm. |
| opener | Mở file/URL hợp lệ bằng ứng dụng hệ thống. |
| store | Preferences đơn giản không có relational invariants; không lưu secret. |
| updater | Sản phẩm phân phối bản cập nhật có chữ ký. |
| log | Native logging tích hợp Tauri nếu đáp ứng nhu cầu. |
| notification | Thông báo OS. |
| single-instance | Sản phẩm yêu cầu một instance; xử lý deeplink/args chuyển tới instance đang chạy. |
| process | Restart/exit khi đã thiết kế lifecycle. |
| window-state | Lưu window placement thực sự cần; validate khi màn hình thay đổi. |
| deep-link | Custom protocol, validate URLs và params như input không đáng tin. |
| clipboard-manager | Clipboard feature; cân nhắc dữ liệu nhạy cảm. |
| global-shortcut | Global shortcuts cụ thể, tránh xung đột OS. |
| shell | Chỉ khi có tiến trình ngoại vi đã xác định, allowlisted executable/args. |
| HTTP | Có nhu cầu frontend gọi HTTP native; scopes tối thiểu. |
| SQL | Khi quyết định thực sự cho frontend truy cập database, không ưu tiên cho business data chặt. |
| Stronghold | Đánh giá khi cần vault với lifecycle/password/locking rõ; không coi thay thế OS keychain mặc định. |

Không cài toàn bộ plugin từ template. Mỗi plugin phải có use case, platform matrix, permission scope và test tương ứng.

## 7. IPC, contract và lỗi xuyên ngôn ngữ

### 7.1. Vấn đề

```ts
// Generic này chỉ là lời khẳng định của caller TypeScript;
// nó không chứng minh Rust trả đúng kiểu hoặc tên command tồn tại.
const p = await invoke<ProjectDto>("get_project");
```

Typed IPC là khu vực đặc biệt quan trọng vì compiler Rust không biết frontend đã khai báo TS types nào. Compiler TS cũng không thể xác nhận Rust handler. Có hai lựa chọn baseline:

1. **Ít command:** DTO Rust rõ, TS contract nhỏ, wrapper tập trung, test serialize/deserialize và IPC thật.
2. **Nhiều command/DTO/events thay đổi thường xuyên:** xem xét Specta + tauri-specta sinh bindings. Pin phiên bản tương thích và chạy proof-of-concept cho error, async, enums, optional/null, integer/bytes, events. Tại thời điểm nghiên cứu, upstream tauri-specta v2 vẫn có các bản pre-release/RC; không giả định mọi phiên bản đều production stable.

ts-rs phù hợp nếu chỉ cần sinh TS types từ Rust, không sinh command layer. schemars/JSON Schema phù hợp nếu cần schema interchange. Không cài tất cả những công cụ này cho cùng contract. Protobuf/gRPC chỉ khi có protocol/consumer phù hợp.

### 7.2. Wire contract quy chuẩn

- Rust là nguồn chính của business DTO; frontend có thể có view model riêng.
- Tên command, trường JSON, casing, optional/null, discriminant, error code được thống nhất. Đặc biệt kiểm tra convention Tauri về top-level args và serde naming của DTO.
- Không expose Rust persistence rows hoặc internal entity vô điều kiện.
- ID wire thường dùng string; số nguyên 64-bit/decimal có thể vượt giới hạn chính xác JS thì serialize thành string hoặc định dạng đã đặc tả. Typegen không tự giải quyết semantic overflow.
- Dates/time: ISO/RFC3339 với timezone/UTC theo invariant; timestamp numeric có đơn vị rõ. Test boundary DST, timezone, leap day khi có liên quan.
- Binary/file payload lớn: tránh copy nhiều bản qua JSON; dùng streaming/chunk, native file handle hoặc giao thức có scope khi cần.
- Error wire gồm stable code, message an toàn, details tùy chọn đã sanitize. Frontend dùng code, không parse human-readable error string.
- Các thay đổi breaking contract cần migration/evolution plan nếu frontend/backend có thể lệch phiên bản hoặc có external consumers.

### 7.3. Ví dụ boundary mỏng

Ví dụ thiết kế minh họa, tên type và command cần điều chỉnh cho app thật. DTO chỉ là wire type; application/domain kiểm tra invariant.

```rust
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameProjectInput {
    pub project_id: String,
    pub name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    pub id: String,
    pub name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    InvalidInput,
    NotFound,
    Conflict,
    PermissionDenied,
    Unavailable,
    Internal,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicError {
    pub code: ErrorCode,
    pub message: String,
}
```

Pseudo-code Rust:

```rust
// minh họa API, cần các service/mapping được cài đặt trong repo
#[tauri::command]
async fn rename_project(
    input: RenameProjectInput,
    state: tauri::State<'_, AppState>,
) -> Result<ProjectDto, PublicError> {
    state.projects.rename(input).await
}
```

Service thực tế validate input, gọi transaction, map domain/infra error sang public error và không chuyển toàn bộ business logic vào command. Tauri authorization chỉ là một lớp. Custom command phải tự enforce resource ownership, scoped path, operation allowlist nếu cần.

Frontend wrapper đơn giản:

```ts
import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";

const projectDtoSchema = z.object({
  id: z.string(),
  name: z.string(),
});

type ProjectDto = z.infer<typeof projectDtoSchema>;
type RenameProjectInput = { projectId: string; name: string };

export async function renameProject(
  input: RenameProjectInput,
): Promise<ProjectDto> {
  const result = await invoke<unknown>("rename_project", { input });
  return projectDtoSchema.parse(result);
}
```

Tại dự án lớn, generated bindings có thể thay wrapper thủ công, trong khi runtime schema chỉ ở boundary yêu cầu (input bên ngoài, contract có rủi ro). Xử lý rejection là `unknown`, validate/mapping error shape; không assume object Error có stack/message của JS.

### 7.4. Contract tests và codegen

- Rust serialization test kiểm tra JSON canonical cho các case enum, null và keys, không chỉ serialize thành công.
- TS tests validate chính fixture JSON Rust sinh ra. Tổ chức một nguồn fixture có provenance, tránh hai phía tự viết JSON trùng nhau nhưng sai contract.
- Native IPC test đăng ký handler thật, gửi payload hợp lệ và độc hại/thiếu field, xác minh rejection và authorization.
- Nếu codegen: định nghĩa command `bindings:generate` cụ thể, CI chạy generator pinned, `git diff --exit-code -- <generated-path>`; cập nhật bindings cùng PR. Không coi generator thành công là chứng minh runtime compatibility.
- Tauri mocks dùng UI tests, không thay native IPC test. Không tự động copy mock response vào contract thật.
- Kiểm tra permission negative tests từ đúng window/WebView; gọi Rust function trực tiếp không kiểm tra Tauri capability enforcement.

## 8. Persistence và tính toàn vẹn dữ liệu

### 8.1. Chọn storage theo nhu cầu

| Dữ liệu | Giải pháp |
| --- | --- |
| Preferences vài key/value | Tauri Store hoặc native config file có schema/version. |
| Records có relations, history, transactional update | SQLite + SQLx (mặc định) hoặc rusqlite. |
| File/dữ liệu lớn | Filesystem có metadata/index nếu cần; tránh DB BLOB vô hạn nếu không thích hợp. |
| Credential/key | OS keychain/secret store phù hợp. |
| Dữ liệu multi-device/multi-user | Remote service/sync thiết kế riêng; SQLite local có thể cache/offline source theo semantics. |
| Distributed database/queue | Chỉ khi có hệ thống server thật; không cài cho local desktop mặc định. |

SQLx query macros kiểm tra query tĩnh dựa vào database schema hoặc offline metadata. Dynamic SQL qua `query()`, `QueryBuilder` không có cùng bảo đảm compile-time. rusqlite hợp với desktop nhỏ có đồng bộ I/O đã được đưa khỏi UI/async executor. Diesel/SeaORM chỉ chọn nếu query abstraction thật sự tăng giá trị. Tauri SQL plugin không phải mặc định nếu mục tiêu là mọi write nghiệp vụ qua Rust; dùng frontend SQL trực tiếp làm khó authorization và consistency.

### 8.2. Database invariants

- Schema migration versioned; commit immutable migration đã phát hành. Fix bằng migration mới.
- Dùng transaction cho update nhiều bảng hoặc nhiều bước phải atomic.
- Thiết lập/kiểm tra foreign keys trên mỗi connection hoặc dùng connection options đảm bảo; không chỉ tin default.
- `NOT NULL`, `UNIQUE`, `CHECK`, foreign key, proper indexes là một lớp correctness. Chọn collation, timezone, uniqueness và cascade deletion theo domain.
- Bind parameters; không nối string input để tạo SQL. Dynamic identifiers/ORDER BY từ allowlist.
- Không để SQLite row trực tiếp quyết định business semantics; mapping và validate dữ liệu legacy.
- Chỉ một pool/connection strategy theo use case, có số connection và busy timeout hợp lý. SQLite write serialization; nhiều connection không làm write vô hạn.
- WAL có lợi cho một số concurrent readers/writers, nhưng có side files và backup semantics; chọn mode sau khi hiểu workload. Không chọn WAL chỉ vì "nhanh".
- Đường dẫn data nằm ở app data dir phù hợp hệ điều hành; output người dùng chọn riêng. Tránh current working directory.
- Không expose raw SQL error chứa schema/path ra frontend.
- Kiểm tra disk full, permission denied, locked DB, corrupt/legacy data, interruption giữa migration hoặc import, restart.
- Không xóa DB/reset schema khi migration thất bại; fail rõ, khả năng phục hồi, backup hợp lý.

### 8.3. SQLx compile-time workflow

Nếu dùng macros `query!`, `query_as!`, `query_file!`:

1. Pin sqlx-cli tương thích crate.
2. Tạo database development/test riêng, apply migrations từ đầu.
3. Dùng `DATABASE_URL` trỏ database test schema đúng version để prepare metadata.
4. Chạy `cargo sqlx prepare` (thêm `--workspace` nếu query macros ở nhiều crate; kiểm tra tham số theo CLI đã pin).
5. Commit thư mục `.sqlx/` được sinh.
6. CI tạo fresh schema từ migrations, chạy `cargo sqlx prepare --check` với đúng target/features cần phân tích; sau đó build offline như môi trường teammate.
7. Test migrations từ database phiên bản phát hành cũ, không chỉ empty DB.

Không chạy prepare trên cơ sở dữ liệu người dùng đang dùng. Không thay đổi môi trường một cách vô hình để build pass trong khi metadata đã lỗi.

### 8.4. Backup, recovery và upgrade

- Xác định RPO/RTO theo sản phẩm, dữ liệu nào là source of truth, dữ liệu nào tái tạo được. Không hứa rollback tất cả nếu migration phá hủy dữ liệu.
- Dùng SQLite online backup API hoặc phương pháp backup nhất quán được thiết kế đúng; không chỉ copy file DB đang mở trong WAL rồi cho rằng đầy đủ.
- Backup trước migration rủi ro; kiểm tra restore và version compatibility. Retention/permissions phù hợp. Secret hoặc dữ liệu cá nhân trong backup vẫn phải được bảo vệ.
- Thay file ghi atomic khi khả thi với temp file cùng filesystem, flush theo durability requirements, kiểm tra khác biệt OS. Multi-file updates cần recovery plan.
- Data migration tests phải đọc dữ liệu cũ và xác nhận invariant sau nâng cấp, không chỉ số lượng records. Test failure/rollback khi migration không hoàn thành.
- Encryption at rest nếu yêu cầu threat model, dùng thư viện/OS facility trưởng thành; khóa không lưu cạnh ciphertext. Full-disk encryption không giải quyết app compromise. SQLite mặc định không tự mã hóa database.
- Nếu sản phẩm về sau có sync, phải thiết kế conflict resolution, identity, tombstones, versioning, retries/idempotency. Không đưa CRDT/event sourcing vào baseline trước khi có yêu cầu.

## 9. Static analysis và architecture enforcement

### 9.1. Các lớp kiểm tra không đồng nghĩa

| Lớp | Công cụ chính | Phát hiện | Không chứng minh |
| --- | --- | --- | --- |
| Type checking | tsc, rustc | Type mismatch, lifetime, ownership | Business correctness, authorization |
| Typed lint | ESLint + typescript-eslint, Clippy | Suspicious pattern, async misuse, code smell có rule | Mọi bug logic/data race |
| Format | Prettier, rustfmt | Formatting drift | Code đúng |
| Architecture | dependency-cruiser, Cargo crate boundaries | Import/dependency direction | Đúng toàn bộ semantics nghiệp vụ |
| Dead code | Knip, compiler, cargo-machete | Unreachable/unused theo graph phân tích | Luôn an toàn khi xóa |
| Dependency policy | cargo-deny, npm SCA | Advisory/ban/source/license đã biết | Mọi package an toàn hoặc không độc hại |
| SAST | CodeQL / chọn Semgrep nếu có rule phù hợp | Bug/vulnerability theo queries/rules | Không có vulnerability |
| Runtime tests | Vitest, cargo test, WDIO | Behavior trên case đã chạy | Đúng với mọi input/trạng thái |
| Property/fuzz/mutation | proptest, fast-check, cargo-fuzz, mutants | Invariants, input bất thường, test oracle yếu | Formal proof của toàn hệ thống |

### 9.2. Frontend ESLint và Prettier

**Chọn ESLint + typescript-eslint typed linting** vì mục tiêu là phân tích sâu, plugin ecosystem và custom policy chứ không ưu tiên tốc độ. `recommendedTypeChecked` là baseline tốt; chọn strict rules theo rủi ro. `strictTypeChecked` có thể được đánh giá khi team đủ năng lực, nhưng không bật mù quáng và chú ý thay đổi preset qua version upgrades.

Ví dụ khung flat config (chỉ là starter, các major của plugin phải tương thích; kết hợp với config thực của framework và tooling):

```js
// eslint.config.mjs — illustrative
import eslint from "@eslint/js";
import tseslint from "typescript-eslint";
import reactHooks from "eslint-plugin-react-hooks";
import jsxA11y from "eslint-plugin-jsx-a11y";

export default tseslint.config(
  { ignores: ["dist/**", "coverage/**", "target/**", "src-tauri/target/**"] },
  {
    files: ["src/**/*.{ts,tsx}"],
    extends: [
      eslint.configs.recommended,
      ...tseslint.configs.recommendedTypeChecked,
    ],
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
    plugins: {
      "react-hooks": reactHooks,
      "jsx-a11y": jsxA11y,
    },
    rules: {
      ...reactHooks.configs.recommended.rules,
      ...jsxA11y.configs.recommended.rules,
      "@typescript-eslint/no-floating-promises": "error",
      "@typescript-eslint/no-misused-promises": "error",
      "@typescript-eslint/no-explicit-any": "error",
      "@typescript-eslint/no-unnecessary-type-assertion": "error",
      "@typescript-eslint/switch-exhaustiveness-check": "error",
    },
  },
);
```

Đây không phải config đầy đủ có thể copy rồi đảm bảo chạy ở mọi version: cần khai báo environment globals, config/tooling/test files, JSX/compiler config, và vị trí file thật; nếu browser globals được dùng, cấu hình chính xác. Nếu một rule cần exception, thử fixture trước. Áp dụng `eslint-config-prettier` khi config có rule formatting xung đột; Prettier chạy độc lập, không cần biến từng lỗi format thành ESLint runtime plugin.

| Rule / nhóm | Giá trị | Chính sách |
| --- | --- | --- |
| no-floating-promises, no-misused-promises | Async failures bị bỏ qua | Blocking; intentional fire-and-forget cần catch/ownership. |
| no-unsafe-* (typed recommended) | Any propagation từ libs/input | Blocking với production code phù hợp; không thay bằng casts. |
| no-explicit-any | Giữ type boundaries | Blocking, exception có lý do. |
| switch-exhaustiveness-check | Bỏ sót variant | Blocking ở domain/contract unions. |
| no-unnecessary-type-assertion | Cast vô ích | Nên bật. |
| strict-boolean-expressions | Truthiness ambiguity | Bật chọn lọc nếu precision tốt trên repo. |
| React Hooks rules | Hook ordering, dependencies, compatibility | Recommended preset phù hợp phiên bản, review khi nâng cấp. |
| JSX accessibility | Lỗi semantic UI | Chọn rules phù hợp app. |
| TanStack Query ESLint plugin | Query keys và usage patterns | Khi dùng Query. |
| eslint-plugin-import-x | Import correctness | Chỉ thêm rule chưa được compiler/dep-cruiser xử lý. |
| eslint-plugin-boundaries | File/module role restrictions | Alternative hoặc bổ sung local rule cụ thể, không lặp dependency graph. |
| eslint-plugin-unicorn | Patterns/idioms | Chọn lọc; không bật tất cả opinionated style. |
| eslint-plugin-sonarjs | Logic smell/complexity | Chọn rule có precision; defer nếu Sonar/Clippy/other tools đủ. |
| eslint-plugin-security | Security heuristics | Triage, chỉ dùng rule phù hợp WebView/Node context. |
| eslint-plugin-react | React patterns khác Hooks | Chọn khi có khoảng trống thực; không mặc định tất cả legacy rules. |

**Biome và Oxlint**: ứng viên thay thế, không phải bổ sung mặc định. Mức hỗ trợ typed rules và plugin compatibility thay đổi theo phiên bản. Đánh giá bằng benchmark tại mục 15, không dùng tổng số rules để kết luận tương đương. Nếu migrate, map rule behavior, custom rules, fix safety, performance và supported languages, chạy shadow comparison có thời hạn rồi bỏ tooling cũ.

Prettier chỉ format files phù hợp. Không format binary, generated code không quản lý bằng Prettier, migration SQL nếu có quy ước khác. Generated contract có thể chạy formatter trong generator để output ổn định. CI check, không auto-fix source.

### 9.3. Architecture frontend với dependency-cruiser

Tạo dependency rules đơn giản trước. Ví dụ conceptual configuration cho tree mục 4; cần xác nhận config schema/version, alias resolution và path matching trên repo thật:

```js
module.exports = {
  forbidden: [
    {
      name: "no-circular",
      severity: "error",
      from: { path: "^src/" },
      to: { circular: true },
    },
    {
      name: "shared-must-not-import-features-or-app",
      severity: "error",
      from: { path: "^src/shared/" },
      to: { path: "^src/(features|app)/" },
    },
    {
      name: "features-must-not-import-app",
      severity: "error",
      from: { path: "^src/features/" },
      to: { path: "^src/app/" },
    },
    {
      name: "tauri-access-through-ipc-boundary",
      severity: "error",
      from: {
        path: "^src/",
        pathNot: "^src/shared/ipc/",
      },
      to: { path: "node_modules/@tauri-apps/api/core" },
    },
  ],
  options: {
    tsConfig: { fileName: "tsconfig.app.json" },
    tsPreCompilationDeps: true,
  },
};
```

Không coi snippet là complete security enforcement. Phải kiểm tra resolution `node_modules` của pnpm, alias `@/`, package subpath, type-only dependencies, generated route tree, re-export, dynamic import literal/non-literal, path case và symlink. Rule raw Tauri import có thể dùng ESLint `no-restricted-imports` với file-scope cho các import cụ thể nếu chính xác hơn; dùng một owner chính cho policy. Test/mock code có ngoại lệ có chủ đích. Plugin-specific native APIs có boundary tương ứng. Dynamic imports không resolve được cần review, không tuyên bố tool thấy mọi runtime edge.

Đối với deep imports feature-to-feature, bắt đầu với policy đơn giản và feature public API. Nếu rule generic cần compare feature ID theo captured group, dùng syntax được phiên bản dep-cruiser hỗ trợ và fixtures. Không viết regex phức tạp không có tests. Cấm production import tests/fixtures; bổ sung check unresolved/missing dependency sau khi graph đúng.

### 9.4. Knip, dependency hygiene và code duplication

- **Knip**: configure entry, project, plugins, test/e2e/build scripts, generated routes, dynamic loading. Dùng report trước; fix configuration thay vì ignore bừa. Khi baseline sạch và ổn định, chọn blocking unused files/exports/dependencies có độ tin cậy cao hoặc no-new-findings policy.
- **cargo-machete**: bước advisory dependency Rust có khả năng unused; macro, build script, platform feature có thể khiến kết quả bất ngờ. Xác nhận bằng kiểm tra target/features/tests trước khi remove.
- **cargo-udeps**: dùng khi cần phân tích sâu bổ sung và chấp nhận toolchain requirements; không chạy cùng machete như hai hard gates trùng lặp.
- **cargo-hack**: hữu ích khi thư viện/public crate có nhiều feature combos hoặc optional integrations. Không tự động bật mọi combination làm platform features xung đột.
- **jscpd/Sonar duplication**: tín hiệu để review abstraction; không tự động gom mọi đoạn code giống nhau. Hai feature khác semantics có thể chủ động giữ riêng.
- **Syncpack, pnpm catalogs, Sherif**: chỉ dùng khi nhiều package manifests xuất hiện version drift/consistency issue; chọn policy solution vừa đủ. Nx/Turborepo chỉ khi orchestration nhiều package mang lại lợi ích.
- **API Extractor / cargo-semver-checks / cargo-public-api**: khi phát hành package/library có consumer độc lập và API stability trở thành contract; không cần cho internal desktop crate thông thường.

Không để agent xóa code vì checker báo unused mà không chạy toàn bộ relevant tests, kiểm tra dynamic/native registration và xác nhận ảnh hưởng.

### 9.5. Rust compiler, rustfmt và Clippy

Pin Rust stable toolchain đã thử trên platform matrix. `rust-toolchain.toml` chọn channel cụ thể đã xác minh và components `rustfmt`, `clippy`. Không để ví dụ placeholder trở thành executable config.

Cargo workspace lints là nền tảng nếu đa crate. Ví dụ excerpt:

```toml
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
await_holding_lock = "deny"
dbg_macro = "warn"
todo = "warn"
```

Mỗi crate muốn kế thừa khai báo:

```toml
[lints]
workspace = true
```

Policy `forbid(unsafe_code)` phù hợp core do team sở hữu. Native FFI/macro có nhu cầu khác phải kiểm thử khả năng tương thích và review policy riêng, không bỏ kiểm tra toàn repo. Không ép member có nhu cầu hợp lệ inherit forbid rồi lách bằng `allow` không hiệu lực. Workspace resolver/edition/MSRV theo toolchain thực.

- Bắt đầu Clippy default; select pedantic/restriction lints có giá trị.
- Cấm blanket `#![allow(clippy::all)]`, `#[allow(...)]` không lý do. Ưu tiên scoped exception hẹp và có ownership.
- Panic-related restrictions áp dụng production paths dựa trên policy; tests có thể unwrap nếu failure cần biểu thị bằng panic. Không cấm `expect` vô điều kiện ở invariant đã chứng minh.
- `-D warnings` trong CI với toolchain pinned; vì lint rules có thể thay đổi, nâng toolchain qua PR riêng. Đừng đưa experimental nightly lints làm baseline.
- Compile/check/test target OS/features thực tế. `--all-targets` không có nghĩa mọi hệ điều hành; `--all-features` có thể sai khi feature mutually exclusive. Dùng matrix có chủ đích.

### 9.6. Rust architecture enforcement

Compiler/crate/module visibility tốt hơn rule regex; `Cargo.toml` dependency direction rõ. Nếu `app-core` thuần:

- Không phụ thuộc trực tiếp Tauri, plugin, SQLite, reqwest, WebView; kiểm tra direct dependency kinds (normal/dev/build) theo policy.
- Nếu mục tiêu isolation cả transitive graph, kiểm tra resolved dependency graph theo target/features bằng `cargo metadata --format-version 1`. Không chỉ grep Cargo.toml.
- Nếu cần external crates cho tests/fixtures, xác định dev dependency policy riêng; không tự động cấm tất cả.
- Code boundary structural test có thể là script ngắn hoặc Rust test dùng cargo_metadata. Đừng tạo framework xtask trước khi có nhiều orchestration phức tạp.
- `cargo-deny` dùng ban/source/licenses/advisory; crate-specific dependency direction có thể cần check metadata riêng.
- `cargo-modules` dùng visualize/review module graph; không tự tạo blocking gate chỉ vì graph đẹp.
- **ast-grep**: cross-language structural pattern khi compiler/linter/dep graph không cover, ví dụ cấm edit generated file bằng quy trình kiểm tra diff, cấm một unsafe sink cụ thể, yêu cầu invoke qua boundary nếu rule phù hợp. ast-grep hiểu cấu trúc syntax, không tự hiểu tất cả types/dataflow. Rule phải có both valid/invalid fixtures.
- **Dylint**: compiler-aware custom Rust lint khi lỗi mang tính semantic và tái diễn, pin nightly/compiler compatibility và maintain tests. Không cần mặc định; chi phí duy trì frontend compiler + Rust compiler plugin đáng kể.

## 10. Kiểm thử và xác minh tính đúng đắn

### 10.1. Chiến lược test theo lớp

| Lớp | Công cụ | Đối tượng | Tần suất |
| --- | --- | --- | --- |
| Rust domain | cargo test, proptest khi có invariants | Valid/invalid input, state transition, pure algorithms | PR |
| Rust integration | cargo test, tempfile, SQLx test/custom fixtures | Real SQLite/FS, DB migration, error propagation | PR |
| TS unit/component | Vitest + React Testing Library + user-event | Interaction, UI state, errors, rendering semantics | PR |
| IPC contract | Rust serde tests + TS parse + Tauri IPC test/mock appropriately | Payload, code/error, command registration | PR |
| Native desktop E2E | WebdriverIO + Tauri service | Process launch, WebView-IPC, restart, user flow | PR smoke / release OS matrix |
| Coverage | cargo-llvm-cov + Vitest coverage | Evidence đường code đã chạy | PR hoặc scheduled |
| Mutation | cargo-mutants / StrykerJS | Test oracle bắt lỗi logic | Targeted PR / scheduled / release |
| Adversarial | cargo-fuzz, Loom, Miri, failpoints | Parser, concurrency, unsafe, failure paths | Theo rủi ro |
| Manual exploratory | Platform/device + real users/testers | Installer, signing, UX, OS quirks, unexpected flows | Release / risk |

Ưu tiên nhiều deterministic unit/integration tests ở boundary thấp, một số native E2E critical path. Không viết E2E cho mọi nhánh validation đã chứng minh bằng unit test. Không coi tất cả unit mocks pass là bằng chứng dữ liệu thật không sai.

### 10.2. Frontend tool-by-tool

| Công cụ | Dùng thế nào |
| --- | --- |
| Vitest | Primary test runner, coverage provider phù hợp. Kiểm tra type bằng tsc riêng. `expectTypeOf` cho type contract cần thiết. |
| React Testing Library | Assert accessible role, text, trạng thái người dùng thay vì implementation details/CSS class. |
| @testing-library/user-event | Tương tác giống người dùng; await các thao tác async theo docs. |
| @tauri-apps/api/mocks | Mock IPC, window API khi UI test; reset mocks sau mỗi test. |
| jsdom / happy-dom | Chọn environment cho DOM unit tests; không mô phỏng đầy đủ WebView hoặc native OS. |
| axe-core | Automated accessibility checks cho screen quan trọng; thêm kiểm tra thủ công keyboard/screen reader. |
| fast-check | Property test khi TypeScript có logic thuần phức tạp; không sao chép toàn bộ Rust invariants. |
| StrykerJS | Mutate critical TS logic khi suite đủ ổn định; không mutate cả generated/UI markup vô tội vạ. |
| MSW | Mock HTTP browser/service request khi frontend trực tiếp dùng HTTP, không cần nếu chỉ gọi IPC. |
| Playwright | Rất tốt cho browser mode/companion web, chỉ thêm nếu WDIO hoặc RTL chưa đáp ứng nhu cầu riêng. |
| Jest | Alternative nếu codebase legacy; không cài đồng thời chỉ để test nhiều hơn. |

Test UI phải có loading, empty, success, failure, retry, invalid input, disabled state, cancellation nếu UI hỗ trợ. Không test snapshot toàn màn hình cho mọi component; snapshot có thể che lỗi nếu agent auto-update oracle.

### 10.3. Rust tool-by-tool

| Công cụ | Dùng thế nào |
| --- | --- |
| cargo test | Baseline built-in unit/integration/doctest, không cần framework riêng. |
| cargo-nextest | Khi cần process isolation, per-test timeout, reporting/parallelism, flaky detection; nếu chuyển dùng nextest, chạy doctests riêng bằng cargo test --doc. |
| proptest | Sinh input, shrink failing examples, property invariants; commit minimal regression nếu có lỗi thật. |
| cargo-llvm-cov | Coverage report, combine với runner phù hợp; doctest/branch coverage có điều kiện toolchain. |
| cargo-mutants | Mutate module nghiệp vụ có rủi ro, phân tích missed/survived mutants; không dùng score như mục tiêu duy nhất. |
| tempfile | FS, SQLite file DB test isolation; đóng handles trước cleanup (đặc biệt Windows). |
| rstest | Parameterization/fixtures khi test lặp nhiều; built-in tests đủ cho ít cases. |
| insta | Snapshot structured output/serialization, review diff như oracle; không auto-accept snapshots vô điều kiện. |
| wiremock | HTTP client integration với local mock server: timeout/invalid responses/error/retry. |
| Testcontainers | Real external database/service nếu app thực sự cần; không cần Docker để test SQLite thông thường. |
| trybuild | Compile-fail/pass expectation, ví dụ type-state/public API không cho tạo trạng thái sai. |
| static_assertions | Compile-time type/trait constraints khi public contract cần. |
| mockall | Mock traits có lý do (external service/clock), tránh mock quá nhiều và mất real integration. |
| fault injection/failpoints | Simulate failure tại transaction/IO boundary quan trọng, chỉ khi injection đơn giản và đáng tin. |

### 10.4. Test invariants thay cho chỉ test examples

Điểm quan trọng nhất đối với AI Agent: test phải bắt lỗi hành vi, không chỉ chạy code. Quy tắc nghiệp vụ định danh bằng ID ổn định trong `docs/invariants.md` hoặc gần code khi đủ đơn giản.

Ví dụ mapping:

| ID | Invariant | Enforcement/test |
| --- | --- | --- |
| INV-PROJ-01 | Project name không trống và không vượt giới hạn đã đặc tả | ProjectName constructor; unit + property tests |
| INV-PROJ-02 | Cập nhật tên lỗi không tạo thay đổi dữ liệu một phần | Transaction; integration rollback test |
| INV-IPC-01 | Payload invalid không làm panic và không thay state | Negative IPC tests |
| INV-JOB-01 | Completed job không quay Running trừ transition được phép | State machine; transition property tests |
| INV-DB-01 | Database upgrade bảo toàn dữ liệu hợp lệ cũ | Migration fixture từ bản release trước |

Không tạo invariant giả chỉ để có bảng. Mỗi invariant phải giải thích trạng thái hợp lệ, actor, input, boundary, failure semantics và test nào chứng minh.

Ví dụ property test minh họa đối với project name ở mục 6:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn accepted_name_is_trimmed_nonempty_and_within_limit(raw in ".*") {
        if let Ok(name) = ProjectName::try_new(&raw) {
            prop_assert!(!name.as_str().is_empty());
            prop_assert_eq!(name.as_str(), name.as_str().trim());
            prop_assert!(name.as_str().chars().count() <= 120);
        }
    }
}
```

Property trên chỉ kiểm accepted state; cần thêm properties xác nhận input hợp lệ được chấp nhận, boundary lengths và invalid input bị từ chối, tránh test vacuous nếu mọi input đều bị reject. Generator `".*"` là ví dụ đơn giản; thêm chiến lược Unicode, whitespace và boundary theo yêu cầu.

Các property thường có giá trị:
- Round-trip serialization (trong miền dữ liệu được định nghĩa).
- Idempotence đối với operation được thiết kế idempotent.
- Conservation of totals, monotonicity, ordering nếu domain yêu cầu.
- Invalid transition không thay đổi state.
- Import malformed input không panic/ghi nửa chừng.
- Hai bước transaction phải commit cùng nhau hoặc rollback cả hai.

### 10.5. Mutation, coverage và flaky tests

Ví dụ code đúng dùng `balance >= amount`; mutant `balance > amount` vẫn pass toàn bộ tests báo thiếu boundary equality hoặc oracle không đủ mạnh. cargo-mutants và Stryker tạo các thay đổi nhỏ rồi chạy tests. Review surviving mutants, timeout/unviable/equivalent mutants. Không đồng nhất survived với bug chắc chắn, không chạy tool vô hạn.

- Thiết lập coverage baseline để phát hiện regressions; ưu tiên critical modules/branch logic và failure paths. Không đặt 100% toàn repo như điều kiện duy nhất.
- Không đánh giá test dựa vào số assertions/lines. Test có thể pass cả khi không có assertion hữu ích.
- Không tăng timeout/retry để che test nondeterministic. Fix isolation, clock, order, port conflicts, race; nếu quarantine cần owner/issue/expiry và không dùng quarantine cho invariant critical chưa có test thay thế.
- Tests phải deterministic khi có thể; random seeds report, reproduce failing seed; không dùng production data/credentials.
- Khi fix bug, soạn regression test chứng minh failing trước fix (hoặc fixture tái hiện tương đương); không bỏ test chỉ vì khó sửa.
- Không thay đổi snapshot/expected result để khớp implementation nếu requirement không đổi. Review thay đổi oracle độc lập.

### 10.6. Native E2E với Tauri 2

Tauri hiện khuyến nghị WebdriverIO với `@wdio/tauri-service`. Service hỗ trợ macOS, Windows và Linux thông qua embedded WebDriver provider; khi chạy `tauri-driver` trực tiếp, native desktop support chỉ Windows/Linux. Kiểm tra version/docs của provider và matrix; không dựa vào hướng dẫn cũ nói mọi Tauri E2E trên macOS đều không thể.

- Dùng một WDIO suite cho native smoke, chọn provider phù hợp.
- Embedded WebDriver là control surface nhạy cảm. Plugin/server chỉ tồn tại trong test build (ví dụ opt-in test feature và debug gating theo hướng dẫn), không có trong production artifact. CI verify feature/build configuration. Không dùng release/test labels làm bằng chứng nếu plugin thực tế vẫn được link.
- Test app sử dụng temporary user data dir, fixture DB, không ghi vào dữ liệu thật, không yêu cầu cloud credentials production.
- Với external driver Windows/Linux, đảm bảo matching driver/WebView và display requirements.
- Test package release thật riêng cho install/start/update/signature, vì debug/embedded test build không hoàn toàn giống artifact production.
- Tránh lặp browser E2E nếu WDIO browser mode hoặc RTL đáp ứng. Playwright có use case riêng khi có browser app/renderer feature chưa test được.

Baseline E2E:
1. Launch và window render; không có fatal errors.
2. User tạo/sửa/xóa record theo flow an toàn.
3. IPC error/invalid payload hiển thị đúng.
4. Đóng và mở app xác nhận persistence.
5. Negative permission/scoped native operation bị từ chối.
6. Keyboard navigation và resize cho critical screens.
7. Upgrade từ database/file fixture của phiên bản đã phát hành.
8. File import/export/cancellation/restart nếu đó là chức năng chính.

Test E2E phải assert observable effect thật, không chỉ chờ toast "Success" hoặc check element tồn tại.

### 10.7. Deep verification theo rủi ro

| Công cụ | Thêm khi | Giới hạn |
| --- | --- | --- |
| Miri | Core có custom unsafe/low-level manipulation hoặc muốn audit UB ở đơn vị thuần | Không chạy mọi OS/native Tauri/FFI. Không chứng minh toàn bộ chương trình safe. |
| Loom | Concurrency primitive hoặc synchronization protocol do team viết | Cần modeling với Loom types, state space giới hạn; không tự phân tích toàn app. |
| cargo-fuzz/libFuzzer | Parser, upload/import file, protocol, untrusted content | Toolchain/platform requirements, corpus và timeout; fuzz không chứng minh parser đúng. |
| Kani | Critical algorithm/invariant cần bounded model checking | Bounds/harness/model assumptions quyết định guarantee. |
| Verus, Creusot | Module chuyên biệt cần formal proof, team có năng lực | Chi phí đặc tả/chứng minh, unsupported constructs; không thay integration tests. |
| Criterion | Performance-sensitive core | Đo performance, không phải correctness checker. |
| cargo-expand | Debug macro/codegen | Diagnostic tool, không phải quality gate bắt buộc. |

Nếu app-core thuần được tách tốt, áp dụng Miri/fuzz/property/model tests dễ hơn nhiều so với cố instrument toàn bộ Tauri runtime. Đầu tư vào threat-sensitive parser trước khi thêm formal verification cho mọi UI component.

## 11. Bảo mật, dependency và native privileges

### 11.1. Threat model tối thiểu

Trước khi thêm native feature, trả lời:

- Dữ liệu/tài sản nào cần bảo vệ: local DB, files, tokens, update signing keys, user content?
- Ai có thể gửi input: user, renderer, external file, deep link, server response, other local process?
- Input nào đi từ trust level thấp vào Rust có đặc quyền?
- Hậu quả nếu renderer bị XSS, file parser bị khai thác, dependency bị compromise, hoặc agent vô tình cấp permission quá rộng?
- Rủi ro nào ngoài khả năng app kiểm soát: OS compromise, quyền admin máy, máy đã bị kiểm soát; remote authorization do server thực thi.

Mặc định không tin:
- IPC payload, route parameters, URL/deep link, clipboard, drag/drop path.
- External file, content/html/markdown đã import, network response và cached data từ phiên bản cũ.
- Web content (kể cả trang remote do team sở hữu), third-party dependency update.
- Môi trường kiểm thử hoặc PR do agent/nguồn chưa tin cậy tạo ra.

### 11.2. Tauri capabilities, permissions và CSP

Tauri 2 có cơ chế permissions, scopes, capabilities theo window/WebView. Đặc biệt quan trọng:

1. Tài liệu Tauri nêu rằng capability files trong thư mục capabilities có thể được kích hoạt mặc định nếu không chỉ định danh sách rõ. Nên khai báo danh sách capability production được sử dụng trong `tauri.conf.json`.
2. Nếu một window/WebView thuộc nhiều capability, quyền kết quả có thể được hợp nhất. Nhiều file không tự đảm bảo isolation.
3. Custom commands đăng ký qua `invoke_handler` mặc định có thể được tất cả window/WebView của app gọi. Để kiểm soát ACL của app commands, đánh giá `tauri_build::AppManifest::commands`, custom permissions và capability scopes của đúng phiên bản. Không coi plugin capabilities tự khóa mọi command.
4. Scope cho custom command phải được enforce trong code tương ứng. Capability cho phép gọi command không đồng nghĩa command được phép thao tác mọi resource.
5. Rust core/plugin có native privileges. Tauri không sandbox Rust code do app viết trong mọi tình huống.

Ví dụ cấu hình minh họa, không phải config hoàn chỉnh:

```json
{
  "app": {
    "withGlobalTauri": false,
    "security": {
      "capabilities": ["main-capability"]
    }
  }
}
```

`main-capability` phải có file và identifier thật, scope phù hợp. `withGlobalTauri: false` giảm global API exposure nhưng không thay permission policy. Test config riêng nếu WDIO cần global API/embedded control. Dùng Tauri schema được generate đúng version để validate configuration.

CSP production phải được cấu hình và kiểm tra. Không copy wildcard policy để fix lỗi library. Tauri có xử lý CSP riêng khi bundle và cung cấp ví dụ chính thức; điều chỉnh đúng scheme, asset protocol, WebView, API origins, images/fonts và needs thực. Không tắt CSP, không bật `unsafe-eval`, `unsafe-inline` hoặc wildcard rộng nếu không có lý do và review tương xứng. Xác nhận app vẫn hoạt động trong packaged build.

### 11.3. Native input and output restrictions

- Không mở remote web pages trong privileged app WebView mặc định. Nếu chức năng cần remote content, tách không có privilege, kiểm soát navigation/origin và permission.
- Render user HTML/Markdown bằng sanitization phù hợp, tránh `dangerouslySetInnerHTML` raw. Content từ API không tự động đáng tin.
- File access: resolve path theo phép cho phép; kiểm tra traversal, symlink/reparse point, path normalization, extension không đủ đảm bảo type. Tránh TOCTOU nếu adversary có thể đổi path; dùng handle-based hoặc platform-specific safe operation khi cần. Dialog trả path không phải blanket permission để xử lý mọi file.
- Shell: chỉ executable và args đã được allowlist. Không nhận command line tùy ý từ renderer, không ghép user input vào shell string. Ưu tiên Rust library thay external command nếu phù hợp.
- Network: explicit allowlist origins/URL scheme khi có privileged fetching; timeouts, max response size, redirects, proxy, TLS validation. Không disable certificate verification để debug.
- External content/file import: giới hạn kích thước, số lượng entries, depth, CPU/time; validate format thực; archive extraction không ghi ra ngoài destination hoặc overwrite bất ngờ. Fuzz parser nếu đây là feature trọng yếu.
- Credential: không lưu token trong localStorage, Tauri Store hoặc log plaintext mặc định. Dùng OS keychain/secret adapter; có lifecycle renew/revoke và xử lý keychain unavailable. Không nhúng master secret trong frontend hoặc binary rồi coi nó là bí mật.
- Least privilege đối với app, OS, CI và API remote; authorization server-side cho quyền remote, không chỉ tin local GUI.
- Security errors trả message an toàn. Không expose stack, SQL, raw secrets hoặc user-sensitive paths.
- Không thiết kế generic IPC như `run_command(any_string)`, `read_any_file(path)`, `execute_sql(query)` cho business operations thông thường.
- Test denied capabilities và invalid scopes từ actual WebView; direct Rust unit tests chỉ kiểm logic command.

### 11.4. Dependency và security tooling

| Tool | Vai trò chính | Quyết định |
| --- | --- | --- |
| cargo-deny | Rust advisory, license, ban/duplicate, sources | CORE; chọn allow/deny policy được phê duyệt. |
| cargo-audit | RustSec advisory scanning | Alternative/bổ sung nếu audit binary hoặc workflow có giá trị riêng; không mặc định duplicate cargo-deny. |
| OSV-Scanner | SCA đa hệ sinh thái, đặc biệt npm lockfile và Rust khi cần | FEATURE; không nhân đôi hard gates cho cùng advisory; theo version scanner hỗ trợ lockfile thực. |
| pnpm audit / platform alerts | npm advisory baseline | Chọn một scanner/npm SCA policy chính; alert feed thay thế hoặc bổ sung theo scope. |
| Gitleaks | Secret scanning source/history theo mode | CORE hoặc platform secret scanning tương đương; scan PR + periodic history theo policy. |
| TruffleHog | Secret scanner alternative | Chọn khi verification/detection phù hợp hơn; không mặc định hai scanners. |
| CodeQL | Semantic source scanning JS/TS/Rust theo language support | FEATURE trước release nếu available; kiểm tra license/repository eligibility, coverage/query suite. |
| Semgrep | Custom pattern/dataflow rules tùy engine/license/language | SCALE/RISK; thêm rules chính xác cho điểm mù chưa bao phủ. |
| SonarQube | Quality/security trends và dashboard nhiều team | SCALE; không áp dụng mọi metric làm blocking, xem xét edition/languages. |
| cargo-vet | Audit trust/import trusted audits và policy supply chain | SCALE/RISK; cần người review và quy trình audit thật. |
| cargo-geiger | Inventory unsafe code usage | RISK; không chứng minh code an toàn, không cấm mọi dependency có unsafe. |
| cargo-auditable | Embed dependency metadata phục vụ binary audit | FEATURE/RISK khi phân phối/compliance. |
| CycloneDX/SPDX SBOM tooling | Inventory released dependencies | FEATURE/RISK; verify SBOM theo artifact/features/target thực. |
| Renovate hoặc Dependabot | Dependency updates | FEATURE; chọn một chính, review changelog và CI. |
| actionlint | Workflow syntax/semantic issues | CORE nếu dùng GitHub Actions. |
| zizmor | GitHub Actions security analysis | CORE nếu dùng GitHub Actions, tune high-confidence scope. |

Không tool nào chứng minh phần mềm không có vulnerability. SAST và SCA phát hiện dựa trên rule/advisory/model đã có. Review threat model và test negative paths vẫn bắt buộc. Nếu CodeQL không khả dụng do license hoặc deployment, dùng công cụ phù hợp (ví dụ Semgrep với rules/language đã kiểm chứng) và ghi điểm mù; không tuyên bố semantic coverage tương đương khi chưa đo.

### 11.5. Supply-chain policy

- Commit `Cargo.lock` và `pnpm-lock.yaml`; CI dùng `cargo ... --locked` và `pnpm install --frozen-lockfile`.
- Pin Node, pnpm, Rust toolchain, CLI/test runner versions và GitHub Actions theo chính sách; không `latest` trong production reproducibility.
- pnpm recent majors có security settings như `minimumReleaseAge`, allowlist build/lifecycle scripts (tên cấu hình thay đổi, ví dụ `allowBuilds` ở major mới). Áp dụng đúng version, thêm ngoại lệ cho emergency security patch có review. Delay release chỉ giảm một phần rủi ro, không phải malware detection.
- Không chạy install script từ dependency không được review. Kiểm tra dependency source, license, release/maintenance, transitive impact và native build needs.
- cargo-deny policy xác định registry/git source được phép, license policy theo sản phẩm, banned crates, advisory treatment. Không cấm tất cả duplicate versions vô điều kiện; policy duplicate phải có lý do (vulnerability/compatibility/binary size).
- Security critical/high-confidence findings xử lý theo severity, reachability, exploitability và policy. Không đổi scanner config để bỏ qua finding. Ngoại lệ: rationale, scope, owner, expiry, compensating controls, tracking issue, approval.
- Scan cả direct và transitive dependencies theo lockfile/matrix. Không coi lockfile pin là bảo mật hoàn chỉnh.
- Dependency update tách PR theo nhóm review được, không auto-merge arbitrary major. Security patches có priority, vẫn verify regression.
- Khi secret lộ: revoke/rotate ngay và kiểm tra usage; xóa khỏi git/history theo quy trình không đủ để khôi phục bí mật.

## 12. CI/CD và quality gate integrity

### 12.1. Mục tiêu

Mỗi PR tạo bằng chứng thay đổi code đã vượt qua các kiểm tra cần thiết với đúng phiên bản tool, đúng source commit, đúng target/features. Cấm merge khi required gate không chạy, lỗi, bị skip trái chính sách hoặc bị thay đổi không review. CI xanh không phải chứng minh tuyệt đối hệ thống đúng; nó là bằng chứng có giới hạn phạm vi.

### 12.2. Các gate, lịch chạy và bằng chứng

| Gate | Kiểm tra | Tần suất mặc định | Artifact/bằng chứng |
| --- | --- | --- | --- |
| Integrity | Manifest/lockfile, workflow/security policy changes | PR | Diff, actionlint/zizmor, review |
| Frontend static | tsc, ESLint, Prettier | PR | Exit status + diagnostics |
| Rust static | rustfmt, Clippy, cargo build/check appropriate matrix | PR | Exit status + diagnostics |
| Architecture | dependency-cruiser, crate checks nếu có | PR | Rule results |
| Behavior | Vitest, Rust unit/integration, contract tests | PR | Test report, failing seed |
| Persistence | Migration/transaction/recovery tests nếu có DB | PR | Fixture/result logs |
| Security | cargo-deny, npm SCA, secrets, SAST phù hợp license | PR / schedule | Findings + policy disposition |
| Native | Build/start/smoke OS mục tiêu | PR critical / release | App smoke/test reports |
| Test quality | Coverage, targeted mutation, fuzz/model tests khi cần | PR targeted / schedule | Coverage, survived mutants, corpus |
| Release | Packaged artifact, OS signing, installer/update signatures, install/upgrade | Protected release | Signed artifacts, checksums, manifest, release evidence |

### 12.3. Local command contract

Repository SHOULD có scripts dễ khám phá, nhỏ, chạy cùng kiểm tra CI. Ví dụ tên; thực tế phải định nghĩa trong package.json hoặc scripts tương ứng sau khi cài tools:

```text
pnpm run dev             # frontend dev
pnpm run tauri dev       # app native dev (nếu script tauri gọi CLI)
pnpm run typecheck
pnpm run lint
pnpm run format:check
pnpm run arch:check
pnpm run test
pnpm run verify          # orchestrate fast required local checks
pnpm run test:e2e        # native tests khi setup
pnpm run bindings:check  # nếu codegen
```

Ví dụ lệnh underlying với giả định root Cargo workspace và Vite có project refs:

```bash
pnpm install --frozen-lockfile
pnpm exec tsc -b
pnpm exec eslint . --max-warnings 0
pnpm exec prettier --check .
pnpm exec depcruise --config .dependency-cruiser.cjs src
pnpm exec vitest run
pnpm exec vite build

cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
```

Cần chỉnh scope lint/format, test configuration, workdir và features đúng repo. Với no workspace, chạy cargo từ `src-tauri` hoặc `--manifest-path src-tauri/Cargo.toml`. Root toolchain phải tương thích dependencies. Build/check matrix cần OS system dependencies đúng Tauri docs, không coi Linux build đại diện macOS/Windows. Nếu chọn nextest:

```bash
cargo nextest run --workspace --locked
cargo test --workspace --doc --locked
```

Ví dụ deep verification tùy chọn:

```bash
cargo llvm-cov --workspace --locked
cargo mutants --help
pnpm exec knip
cargo machete
```

Đây là command khởi điểm, không hứa chạy được nếu tool chưa cài hoặc CLI khác major. `cargo mutants --help` dùng tra options của version đã pin; chọn module/files/shards đúng docs, không mặc định chạy toàn repo. Codegen và SQLx prepare check dùng scripts riêng có fresh fixture schema.

Tool installation CI phải pin (chẳng hạn release tools có checksum hoặc version), không dựa PATH mơ hồ. Không dùng auto-format/auto-fix làm thay đổi source ở CI. Developer chạy fix local, commit diff, rerun gates.

### 12.4. Mô hình workflow

```mermaid
flowchart LR
    PR[Pull Request] --> INTEGRITY[Integrity]
    INTEGRITY --> FRONT[Frontend]
    INTEGRITY --> RUST[Rust]
    INTEGRITY --> ARCH[Architecture]
    INTEGRITY --> SEC[Security]
    FRONT --> FINAL[Required aggregate gate]
    RUST --> FINAL
    ARCH --> FINAL
    SEC --> FINAL
    FINAL --> REVIEW[Independent review]
    REVIEW --> MERGE[Merge]
    MERGE --> RELEASE[Protected release matrix]
```

GitHub Actions dùng workflow `pull_request` quyền tối thiểu cho untrusted code. Không checkout/execute untrusted PR với secrets hoặc token privileged trong `pull_request_target`. Release chỉ từ protected tags/branches, environment approval nếu cần. Pin third-party actions theo full-length commit SHA đã review và Renovate/Dependabot cập nhật pin. Cache/artifacts từ PR không tin cậy không được đưa trực tiếp vào privileged release workflow thiếu kiểm chứng.

Aggregate required gate cần kiểm tra `needs.<job>.result` cho mọi job bắt buộc. Jobs skipped có thể không block merge theo cách GitHub xử lý; design fail-closed chứ không giả định tất cả prerequisite đã chạy nếu final job xanh.

Ví dụ excerpt GitHub Actions (không phải toàn bộ workflow):

```yaml
jobs:
  # frontend, rust, architecture, security, integrity được định nghĩa ở đây.
  quality-gate:
    if: ${{ always() }}
    needs: [frontend, rust, architecture, security, integrity]
    runs-on: ubuntu-latest
    permissions:
      contents: read
    steps:
      - name: Require all mandatory jobs to succeed
        env:
          FRONTEND: ${{ needs.frontend.result }}
          RUST: ${{ needs.rust.result }}
          ARCHITECTURE: ${{ needs.architecture.result }}
          SECURITY: ${{ needs.security.result }}
          INTEGRITY: ${{ needs.integrity.result }}
        shell: bash
        run: |
          set -euo pipefail
          for result in "$FRONTEND" "$RUST" "$ARCHITECTURE" "$SECURITY" "$INTEGRITY"; do
            test "$result" = success
          done
```

Khi có selective jobs trong monorepo, explicit applicability decision độc lập, kiểm tra expected jobs và policy; không đổi đoạn trên thành bỏ qua mọi skipped. Không dùng path filtering làm required workflow không bao giờ report. Kiểm tra ruleset merge semantics, merge queue nếu dùng, branch freshness và đúng expected event. Test chính workflow bằng fixtures/negative PR hoặc staging; `always()` không phải bảo đảm khi entire workflow bị hủy hoặc không trigger. Required status check phải chặn absence/cancelled theo cấu hình thực.

### 12.5. Bảo vệ những file có thể vô hiệu hóa kiểm tra

```text
.github/workflows/**
.github/CODEOWNERS
AGENTS.md
package.json
pnpm-lock.yaml
pnpm-workspace.yaml
Cargo.toml
Cargo.lock
rust-toolchain.toml
.cargo/**
tsconfig*.json
eslint.config.*
.prettier*
.dependency-cruiser.*
knip.*
deny.toml
vitest.config.*
wdio.conf.*
tests/guardrails/**
docs/invariants.md
src-tauri/tauri.conf.json
src-tauri/capabilities/**
src-tauri/permissions/**
src-tauri/build.rs
src-tauri/migrations/**
**/generated/**
```

Danh sách này là inventory; CODEOWNERS thực cần pattern chính xác theo layout, quy định owner theo subsystem, không dùng placeholder owner. Protect CODEOWNERS và policy files. Rulesets/branch protection yêu cầu peer/code-owner approval, status checks, restrict direct push/force push, dismiss stale approvals hoặc yêu cầu approval cho latest changes theo nhu cầu và platform tier. Agent không có quyền bypass, quyền sửa branch rules hoặc release secrets. Review requirement không cần biến mọi thay đổi nhỏ thành buổi họp: independent owner review tập trung policy/test oracle/security changes.

- Không `continue-on-error`, `|| true`, swallowed exit status đối với mandatory checks.
- Không tự đổi tool severity, ignore/exclude path, giảm assertion, đổi threshold, skip tests, suppress findings để PR xanh.
- Workflow config và PR code có thể cùng bị thay đổi, vì vậy CI không tự bảo vệ hoàn toàn chính nó. Cần review độc lập/trusted required workflow hoặc external policy theo khả năng platform; hạn chế quyền bot và bảo vệ settings.
- Lưu summary/test reports đủ để review; không upload secrets hoặc user data. Evidence gắn commit SHA/tool version.
- Pre-commit/Lefthook optional convenience, không phải boundary. mise có ích khi nhiều toolchain khó đồng bộ; Docker/Dev Containers Linux dev hữu ích khi setup phức tạp nhưng không thay native OS CI. Nix chỉ khi team thực sự cần reproducibility nâng cao và có năng lực duy trì. cargo-xtask chỉ thêm nếu simple scripts không còn đủ.

## 13. Phát hành, nâng cấp và vận hành

### 13.1. Platform support và reproducibility

Tauri 2 dùng OS WebView. Define support matrix trước public release: OS versions/architectures, webview/runtime requirements, installer format, system libs, dark/light, accessibility và locale. Không tuyên bố hỗ trợ mọi Windows/Linux/macOS nếu chưa test. Chọn minimum OS dựa trên người dùng + Tauri + CSS/JS target + native crates.

- Build trên runner phù hợp từng OS/arch; pin dependencies và CI environment khả thi.
- Test startup trên clean machine/user profile, không chỉ dev workstation.
- Source lockfiles và toolchain pins tái lập dependency resolution, không tự bảo đảm byte-identical native binaries/signatures. Nếu cần reproducible builds, đo riêng và quản timestamps/toolchain.
- CI build artifacts immutable gắn commit/version; có checksums, provenance/SBOM nếu cần.
- Không ship developer-only tools, Vite dev server, mock handlers, embedded WebDriver, debug permissions, test data/network endpoints.

### 13.2. Installer, code signing và updater

- Chọn installer/bundle theo OS mục tiêu và distribution channel. Windows code signing, macOS signing/notarization và Linux packaging có yêu cầu khác nhau; dùng tài liệu Tauri hiện hành và kiểm tra trên thiết bị thật.
- Tauri updater xác minh chữ ký update artifacts bằng public key. Private key chỉ trong protected signing environment, backup an toàn, kế hoạch rotation/recovery. OS code signing và updater signing là hai lớp khác nhau.
- Không đặt release keys trong repository, frontend bundle, PR workflow hay logs. Phân quyền ai ký/phát hành, audit release events.
- Pin signing/updater format và version compatibility. Chỉ upload artifact đã build/test tương ứng commit release; không rebuild sau signing mà không xác minh.
- Test upgrade N-1 -> N (và versions cũ còn support), update signature invalid, interrupted download/install, disk full, restart, migration, offline behavior. Nếu sử dụng staged rollout, define canary/rollback policy riêng thay vì tự triển khai platform phức tạp từ đầu.
- Rollback binary có thể không tương thích schema đã migrate. Lập backup/restore, forward fix và data migration policy. Không downgrade tự động nếu có nguy cơ mất dữ liệu.
- Release notes nêu breaking changes, minimum OS mới, migrations, known issues và security fixes phù hợp.

### 13.3. Observability, diagnostics và privacy

- Một logging system chính: tracing cho structured events/spans; hoặc plugin-log nếu nhu cầu đơn giản; bridge khi cần debug frontend/IPC.
- Log severity có ý nghĩa, correlation/request/job ID, version/platform, error category; không log raw payload chứa dữ liệu người dùng.
- Local logs có giới hạn dung lượng, rotation/retention, secure path. Report export cần user consent và redaction khi gửi ra ngoài.
- Crash reporting/telemetry chỉ khi sản phẩm có policy và lựa chọn privacy phù hợp; không tự cài SDK cloud mặc định.
- Diagnostic mode có thời hạn, không mở console/remote control cho mọi production build.
- Support runbook: nơi tìm version/diagnostic info, startup failure, migration recovery, update failure, revoke leaked credential, incident escalation, log redaction.
- Đo performance khi có vấn đề: startup, memory, database queries, rendering/jank, latency IPC, backpressure, job cancellation. Benchmark chỉ giúp performance; không coi nhanh hơn là đúng hơn.

## 14. Quy trình làm việc dành cho đồng nghiệp và AI Agent

### 14.1. Quy trình triển khai một task

1. **Hiểu yêu cầu.** Đọc AGENTS.md, README, architecture, invariants, feature code và tests. Xác định user outcome, non-goals, trust boundary. Nếu requirement mơ hồ ảnh hưởng dữ liệu/quyền/contract, yêu cầu quyết định trước.
2. **Đọc hiện trạng.** Kiểm tra manifest, lockfiles, toolchain, path architecture, existing abstractions. Không tự cài thư viện mới hoặc tạo layout song song nếu repo đã có giải pháp.
3. **Thiết kế thay đổi nhỏ nhất đúng.** Chọn existing layer, invariant, DTO/error contract, persistence semantics. Ghi rationale nếu thay architecture. Dùng compiler/types/constraints trước custom policies.
4. **Viết hoặc cập nhật tests.** Positive, boundary, negative, rollback/restart và contract phù hợp rủi ro. Với bug, regression test phải tái hiện lỗi hoặc có evidence tương đương.
5. **Implement.** Small commits/diff, domain logic tách UI/IO khi có ích. Không tạo abstraction trước nhu cầu. Không sửa generated artifacts bằng tay.
6. **Verify.** Chạy local gates thực sự và test targeted, sau đó CI gates. Báo lỗi môi trường/skip rõ ràng, không suy đoán đã pass.
7. **Review.** Đọc full diff, dependency changes, error paths, security scopes, test oracle. Không weaken test/rule. Đảm bảo changes không làm hỏng unrelated feature.
8. **Deliver.** Tóm tắt thay đổi, lý do, files, invariants, test results, limitations và migration/permission impacts. Nếu tool fail, báo cụ thể và trạng thái chưa đủ điều kiện merge.

### 14.2. Definition of Done

Một change được xem là sẵn sàng review khi:

- Acceptance criteria được đáp ứng, không mở rộng scope không cần thiết.
- Domain types, input validation, permission/resource ownership và error semantics phù hợp.
- Có test chứng minh hành vi chính, case lỗi quan trọng và regression.
- Tất cả required local/CI checks đã chạy thành công hoặc blocker được báo rõ (blocker không phải trạng thái done).
- Dependency mới được giải thích; lockfile updates có cùng PR.
- Không có unapproved suppressions, skipped tests, assertions weakened, ignored errors, unsafe code mới ngoài policy.
- Docs/contract/migrations/bindings tương ứng được cập nhật nếu thay đổi.
- Native user flow và OS target liên quan được thử phù hợp mức độ thay đổi.
- Reviewer có thể xác nhận evidence gắn đúng commit.
- Không có secret, sample data nhạy cảm hoặc test artifacts được commit.

### 14.3. Agent rules — nội dung mẫu rút gọn cho AGENTS.md

Ví dụ để copy và điều chỉnh trong repository. Đây là tài liệu hướng dẫn, không thay machine enforcement.

```markdown
# Repository engineering instructions

- Read README, architecture, invariants and affected module tests before changes.
- Keep React responsible for UI; Rust owns business invariants and privileged operations.
- Follow existing feature/module boundaries. Use public APIs. No dependency cycles.
- Prefer existing libraries and explicit types; ask/review before introducing dependencies
  or changing architecture, security permissions, persistence contracts or release policy.
- Validate untrusted IPC/files/network inputs in Rust; TypeScript types are not runtime validation.
- Never hide failures by casting to any, silencing lints, skipping tests, changing
  assertions to match a bug, disabling CSP, broadening capabilities, or weakening CI.
- Generated bindings and SQLx metadata must be regenerated by the approved commands.
- Add regression/negative tests and protect business invariants.
- Run the repository's documented verification commands. Report actual commands/results;
  never claim a tool or test ran if it did not.
- Changes to quality/security policies, test oracles, lockfiles and CI require independent review.
- Keep pull requests scoped. State assumptions, limitations, data and permission impacts.
- Use the engineering guide for details; manifest/lockfiles and approved CI define actual tools.
```

### 14.4. PR evidence template

```markdown
## Purpose / acceptance criteria
- ...

## Technical decision and affected boundaries
- ...

## Invariants / risks / migration or permission impact
- ...

## Verification evidence
| Command/check | Result | Notes |
| --- | --- | --- |
| pnpm run typecheck | PASS/FAIL/NOT RUN | ... |
| Backend tests | PASS/FAIL/NOT RUN | ... |
| Native target smoke | PASS/FAIL/NOT APPLICABLE | ... |

## Test additions / changed test oracles
- ...

## Dependencies/config/policy changes
- None / rationale and approval needed ...

## Limitations / follow-up
- ...
```

### 14.5. Ví dụ phân loại quyết định không tự ý làm

| Agent muốn | Hành động đúng |
| --- | --- |
| Sửa lỗi type bằng `as any` | Xác định type mismatch, validate hoặc sửa contract. |
| Clippy báo deadlock pattern | Sửa lock lifecycle, không tắt rule. |
| Architecture rule chặn deep import | Sử dụng public API/điều phối app; đề xuất boundary change nếu cần. |
| Thêm new crate chỉ để hỗ trợ vài helper | Dùng std/existing library nếu đủ; giải thích nhu cầu nếu không. |
| Test flaky làm CI đỏ | Reproduce, fix isolation/race, không thêm retry vô hạn. |
| Migration fail trên dữ liệu cũ | Bảo toàn dữ liệu, fix/forward migration và thêm fixture. |
| IPC permission denied | Kiểm tra use case và scope; không mở global permission. |
| Dynamic plugin import bị Knip báo unused | Kiểm tra entrypoint/registration/config, không auto-delete. |
| Nâng version linter tạo lỗi mới | Review release notes, update tool và fix hoặc scoped exception có owner. |
| Yêu cầu ambiguous về destructive operation | Hỏi/chốt semantics, confirmation/recovery trước khi implement. |

## 15. Guardrail benchmark và quản trị chất lượng

### 15.1. Vì sao cần benchmark

Tool selection dựa trên tài liệu là bước đầu, không chứng minh precision, recall hoặc khả năng chống bypass trên codebase của mình. Tạo bộ fixtures nhỏ, có ground truth, để kiểm tra chính guardrails. Tối thiểu 1 good + 1 bad case cho custom rule quan trọng; thêm các biến thể tái diễn theo incidents. Không biến benchmark thành framework phức tạp.

```text
tests/guardrails/
├── README.md
├── fixtures/
│   ├── ts-type/
│   ├── imports/
│   ├── async/
│   ├── rust-boundaries/
│   └── permissions/
└── expectations.json
```

Fixture cố tình lỗi phải tách khỏi production build/lint bình thường và chạy targeted checker trong harness. `expectations.json` hoặc test cases định nghĩa expected rule ID, exit/status và lý do; không chỉ check tool exit nonzero vì lỗi parse/config cũng có thể làm fail.

| Nhóm | Fixture invalid | Fixture valid / biến thể |
| --- | --- | --- |
| TS typing | unsafe any/cast, nullable access, unchecked index | validation + narrowing đúng |
| Async | floating rejection, async handler misuse | safe catch/await, intentional handling |
| Architecture | shared -> feature/app, deep import, cycle | public API, alias đúng, type-only policy |
| Graph | unresolved dynamic import hoặc dependency sai | framework-generated route, approved entry |
| Rust | production panic path, lock qua await | typed Result, short lock scope, test exception |
| Crate policy | app-core dùng Tauri/SQLite prod dependency | approved dev-only fixture hoặc core pure |
| IPC | invalid names/payload/type/permission | valid request, allowed window |
| Security | unscoped privileged operation | scoped path/action |
| CI integrity | skipped/inactive job hoặc unexpected ignore | explicit applicable success |
| Oracle | mutant thay boundary condition không bị test bắt | regression test bắt mutant |

### 15.2. Đánh giá công cụ và migration

- True positive (TP): lỗi thật bị phát hiện.
- False positive (FP): case hợp lệ bị báo sai.
- False negative (FN): lỗi thật bị bỏ sót.
- Precision = TP / (TP + FP).
- Recall = TP / (TP + FN).
- Có thể tính F1 khi mẫu đủ ý nghĩa, nhưng số nhỏ chỉ dùng so sánh fixtures; không suy rộng thành tỷ lệ phát hiện production bugs.
- Chú ý severity và loại lỗi: bắt thêm 100 stylistic issues không bằng ngăn một lỗi mất dữ liệu.
- Ghi tool version, rule ID, target, input, expected result, actual result. Đánh giá runtime và developer effort nhưng correctness đứng trước.
- Khi thay ESLint bằng Oxlint/Biome hoặc thêm custom lint, chạy same fixtures + repo samples, so sánh misses/false alarms, review diagnostic usability. Shadow mode có thời hạn rồi chọn một stack chính.
- Nâng tool versions có regression check để phát hiện rule biến mất, config scope thay đổi, generated bindings drift hoặc security behavior khác.
- RuleTester (ESLint), ast-grep tests, doctest/compile-fail tests và structural test harness phù hợp từng loại custom rule.

### 15.3. Chính sách ngoại lệ và cải tiến liên tục

- Exception phải narrowly scoped, có issue/rationale, owner, expiry hoặc review date, risk và compensating control.
- Không dùng global ignore cho finding chỉ một file, không đổi guardrail severity để giải quyết vấn đề code nếu có cách đúng.
- Triage cùng loại findings định kỳ, loại noise bằng sửa config và preferred pattern, không giảm strictness đại trà.
- Postmortem sau incident/bug: nguyên nhân, guardrail nào bỏ sót, invariant nào thiếu, test/constraint/rule mới nào có thể ngăn tái diễn. Thêm công cụ chỉ nếu existing layer không đủ.
- Review architecture và dependency health theo release/quý tùy team. Xóa công cụ không tạo giá trị sau thời gian thử.
- Không tạo gamification score khiến agent tối ưu metric thay vì behavior. Ưu tiên số defect nghiêm trọng, regressions, review findings, false positive burden, data/security incident và test reliability.

## 16. Lộ trình áp dụng và tiêu chí mở rộng

### 16.1. Giai đoạn khởi tạo

Mục tiêu: một vertical slice thật chạy end-to-end, có guardrails nền tảng, không dựng toàn bộ kiến trúc đích.

- Tạo Tauri 2 + React + TypeScript + Vite bằng starter chính thức hoặc repo template đã kiểm chứng. Dùng pnpm, pin toolchain, commit lockfiles.
- Kiểm tra prerequisites từng OS mục tiêu theo Tauri docs (Rust, system toolchain, WebView, library Linux/macOS/Windows).
- Cấu hình strict TS, ESLint typed + React Hooks, Prettier, rustfmt, Clippy.
- Dùng minimal feature-first layout; Rust modules rõ. Tách app-core nếu có domain đáng kể, không tạo crate/folders rỗng.
- Thiết lập `dependency-cruiser` với 3–5 rules quan trọng và fixtures. Nếu chưa có features, bắt đầu một vài rules có nghĩa.
- Tauri capabilities explicit; custom command policy, CSP và native boundary tối thiểu.
- Vitest/RTL, Rust tests, typed IPC wrapper cho command đầu tiên, positive/negative contract tests.
- cargo-deny, npm SCA, secret scanner theo nền tảng; actionlint/zizmor khi dùng Actions.
- CI required checks, branch protection và owner review cho policy changes.
- README bootstrap, run/test/verify, AGENTS.md, 1 trang kiến trúc và invariants đầu tiên.
- Chưa thêm Nx, Dylint, ORM phức tạp, full SAST suite, formal verifier hoặc universal repository interfaces.

**Gate hoàn thành:** một feature thật chạy qua UI -> IPC -> Rust -> persistence nếu feature cần, và có test/CI evidence kiểm tra error path. Không coi một template compile là proof production architecture.

### 16.2. Giai đoạn feature và bản phát hành production đầu tiên

- Nếu nhiều screens: TanStack Router; nếu data async có invalidation/cache: TanStack Query; nếu forms phức tạp: RHF + Zod; nếu UI design nhất quán: Tailwind/shadcn primitives compatible OS.
- Persistence: SQLite + SQLx hoặc alternative được chốt; constraints, transactions, migrations, backup/recovery test.
- Typed IPC contract ổn định; codegen nếu drift/scale thực sự cần (Specta version compatibility proof).
- reqwest, OS keychain, job cancellation, Tauri plugins chỉ khi tính năng xuất hiện.
- Knip/cargo-machete advisory -> targeted policy sau khi baseline sạch.
- Property tests cho invariant trọng yếu; coverage report và targeted mutation để phát hiện test yếu.
- Native WebdriverIO smoke + packaged-app smoke, OS support matrix, signed updater nếu sản phẩm cần.
- CodeQL hoặc SAST phù hợp quyền/license/language, dependency advisory policy, security review và least privilege negative tests.
- Runbook release, upgrade, diagnostics, privacy, recovery.

**Gate hoàn thành:** artifact production build được trên OS công bố; install/start/upgrade đã thử; dữ liệu không bị mất khi flow lỗi đã mô hình hóa; không có policy failure chưa giải quyết; release keys protected.

### 16.3. Giai đoạn scale/risk-based verification

| Tín hiệu thực tế | Cải tiến nên cân nhắc |
| --- | --- |
| IPC bindings drift thường xuyên, nhiều commands/events | tauri-specta hoặc ts-rs (chọn theo nhu cầu), codegen diff gate, contract tests. |
| Dữ liệu và domain logic tăng | Tách app-core/adapter theo boundary, cargo metadata graph policy, proptest. |
| UI global interaction phức tạp | Zustand; XState nếu cần explicit workflow statechart. |
| Test suite lớn, khó isolate timeout | cargo-nextest; vẫn chạy doctests. |
| Critical logic có nhiều lỗi bị test bỏ sót | cargo-mutants, StrykerJS cho TS logic thật; review survived mutants. |
| Regression ở file import/parsing | cargo-fuzz, corpus, resource limits, malformed fixtures. |
| Concurrency issues lặp lại | Loom harness, explicit cancellation/state transitions. |
| Custom unsafe/FFI code | Safety review, Miri cho phần tương thích, sanitizer/fuzz theo platform nếu phù hợp. |
| Custom architecture/API policy hay bị vi phạm | ast-grep / custom ESLint rule; Dylint chỉ nếu semantic Rust check thực sự cần. |
| Nhiều packages hoặc companion web app | pnpm workspace/catalogs, Syncpack, Nx/Turborepo nếu có orchestration value. |
| Nhiều team, cần audit dashboards | SonarQube nếu licensing/coverage/quality trend phù hợp; không lặp toàn bộ gates. |
| Vendor/compliance yêu cầu dependency attestations | SBOM, cargo-auditable, cargo-vet, provenance. |
| Subsystem trọng yếu cần chứng minh formal | Kani/Verus/Creusot sau khi xác định assumptions, staffing và proof scope. |

### 16.4. Decision record và vòng đời của một công cụ

Mỗi công cụ mới SHOULD có quyết định ngắn trả lời:

1. Problem: lỗi/điểm mù nào xuất hiện? Có evidence?
2. Existing coverage: compiler, linter, tests, graph policy hiện có bắt được chưa?
3. Alternatives: sửa type/architecture/constraint/test đơn giản hơn được không? Có tool sẵn?
4. Effectiveness: fixture hợp lệ/không hợp lệ, diagnostic, precision/recall, known blind spots.
5. Compatibility: Tauri/Rust/TypeScript/Node/OS/license, stable/nightly, maintenance status.
6. Owner: ai cập nhật config, triage finding, review exception?
7. Enforcement: advisory, blocking, targeted hay scheduled; expected time/failure semantics.
8. Exit: thử trong thời gian nào, điều kiện bỏ/migrate?

Không cần lập ADR dài cho từng helper dependency; một PR rationale đủ cho thay đổi nhỏ. ADR dành cho lựa chọn ảnh hưởng architecture, protocol, security, data lifecycle hoặc stack dài hạn.

## 17. Checklist và tài liệu tham khảo

### 17.1. Checklist khởi tạo repository

- [ ] Tauri 2 + React + Vite chạy được trên platform development.
- [ ] Node/pnpm/Rust versions cố định, lockfiles commit, frozen/locked CI.
- [ ] TypeScript strict flags phù hợp, tsc chạy độc lập với Vite.
- [ ] ESLint typed rules, React Hooks, Prettier, rustfmt, Clippy.
- [ ] Feature boundaries, Rust core/domain boundaries, dependency-cruiser graph.
- [ ] Architecture fixtures valid/invalid, alias/type-only policy rõ.
- [ ] IPC wrapper/contract, input validation Rust và public error model.
- [ ] Tauri capabilities explicit, custom command ACL review, CSP production.
- [ ] Unit/component/integration tests và negative cases đầu tiên.
- [ ] Cargo dependency policy, npm SCA, secret scanning.
- [ ] GitHub Actions actionlint/zizmor nếu dùng Actions.
- [ ] Required checks và protected policy files; không cho agent bypass.
- [ ] README, AGENTS.md, architecture, invariant và run commands.
- [ ] Không có feature dependency đã cài nhưng chưa dùng.

### 17.2. Checklist trước release

- [ ] Tất cả required checks trên commit release pass; không có mandatory job skipped/cancelled.
- [ ] OS/architecture/WebView support matrix được xác nhận.
- [ ] Real native smoke và packaged installer test, keyboard/focus flow trọng yếu.
- [ ] IPC contract positive/negative, permission scope và CSP kiểm tra trong bản packaged.
- [ ] Test/debug server, mock routes, test permissions và dev tools không ship.
- [ ] Domain invariants, migration từ dữ liệu cũ, rollback/recovery và backup restore được kiểm tra nếu có persistence.
- [ ] External IO failure, cancellation, retries/idempotency theo semantics.
- [ ] Security findings có disposition được phê duyệt; no leaked secrets.
- [ ] Signing keys protected, OS signing và updater signature đúng distribution channel.
- [ ] Artifact/changelog/version/checksum/provenance theo policy.
- [ ] Privacy/log retention và diagnostics support runbook.
- [ ] Release rollback/forward-fix tương thích database schema; không hứa downgrade không được kiểm chứng.

### 17.3. Bản đồ trách nhiệm cuối cùng

| Loại lỗi/rủi ro | Phòng tuyến mặc định | Deep verification khi cần |
| --- | --- | --- |
| TS type mismatch | tsc strict | Type-aware ESLint, runtime parser |
| Rust type/lifetime/borrow | rustc, domain modeling | Clippy, compile-fail tests |
| IPC drift | Typed DTO/wrapper, contract tests | Specta/codegen, native IPC E2E |
| Business logic | Unit/integration tests, explicit invariants | proptest/fast-check, targeted mutation |
| Frontend architecture | dependency-cruiser | Custom ESLint/ast-grep |
| Rust architecture | Cargo crate boundaries, visibility | cargo metadata, Dylint nếu cần |
| Unused code | Compiler, Knip | cargo-machete/udeps |
| SQL/schema | SQLx macros + metadata check | Real database tests |
| Persistence corruption/loss | DB constraints, transactions, migrations | Recovery/backup/failpoint tests |
| Unsafe/UB | Safe Rust, forbid unsafe core | Miri, specialized audit |
| Concurrency | Rust ownership, short locks, state models | Loom; cancellation/fault tests |
| Malformed files | Validation, resource limits | cargo-fuzz |
| Vulnerable dependency | cargo-deny, npm SCA | SBOM/audit/vet |
| Source vulnerabilities | Threat model, CodeQL equivalent where available | Custom Semgrep or other targeted rules |
| Secret leakage | Gitleaks/platform | Credential rotation/audit |
| Tauri privileges | Capabilities + command-specific enforcement | Native negative permission tests |
| OS/WebView differences | Native build/smoke | WDIO + packaged tests |
| Gate tampering | Protected workflows/rulesets/review | Guardrail benchmark, trusted/external policy |

### 17.4. Tài liệu chính thức và mã nguồn upstream

Các liên kết dưới đây là đường dẫn tham khảo của những công cụ được đề xuất hoặc nêu như lựa chọn có điều kiện. Các quyết định liên quan đến version-sensitive behavior phải được kiểm tra lại theo major/version đã pin trước khi copy cấu hình. Danh mục không phải chứng nhận rằng mọi công cụ đã được cài và benchmark trên cùng repository.

#### Tauri, WebView, IPC, data và release

- Tauri 2: [Frontend configuration — Vite, static frontend](https://v2.tauri.app/start/frontend/).
- [Prerequisites](https://v2.tauri.app/start/prerequisites/) và [Project structure](https://v2.tauri.app/start/project-structure/).
- [Calling Rust from the frontend](https://v2.tauri.app/develop/calling-rust/) và [Calling the frontend from Rust](https://v2.tauri.app/develop/calling-frontend/).
- [State management](https://v2.tauri.app/develop/state-management/).
- [Security](https://v2.tauri.app/security/), [Capabilities](https://v2.tauri.app/security/capabilities/), [Command scopes](https://v2.tauri.app/security/scope/) và [CSP](https://v2.tauri.app/security/csp/). Capabilities là nguồn cần đọc kỹ khi phân quyền custom commands, tự động kích hoạt capabilities và union permissions.
- [Official Tauri plugins](https://v2.tauri.app/plugin/), [Updater](https://v2.tauri.app/plugin/updater/) và [Distribution](https://v2.tauri.app/distribute/).
- [Tauri API mocks](https://v2.tauri.app/develop/tests/mocking/), [Tauri WebDriver](https://v2.tauri.app/develop/tests/webdriver/).
- [WebdriverIO Tauri service](https://webdriver.io/docs/wdio-tauri-service), [Plugin setup](https://webdriver.io/docs/desktop-testing/tauri/plugin-setup), [Platform support](https://webdriver.io/docs/desktop-testing/tauri/platform-support). Đặc biệt kiểm tra embedded provider, permissions và test-only setup.
- [tauri-specta releases](https://github.com/specta-rs/tauri-specta/releases), [Specta](https://github.com/specta-rs/specta), [ts-rs](https://github.com/Aleph-Alpha/ts-rs), [schemars](https://github.com/GREsau/schemars).
- [SQLx docs — query macro and offline mode](https://docs.rs/sqlx/latest/sqlx/macro.query.html), [SQLx repository](https://github.com/launchbadge/sqlx).
- [SQLite foreign keys](https://sqlite.org/foreignkeys.html), [WAL](https://sqlite.org/wal.html), [Backup API](https://sqlite.org/backup.html).

#### Frontend ecosystem

- [React — Learn](https://react.dev/learn), [Choosing state structure](https://react.dev/learn/choosing-the-state-structure).
- [TypeScript TSConfig reference](https://www.typescriptlang.org/tsconfig/).
- [Vite guide](https://vite.dev/guide/).
- [pnpm](https://pnpm.io/) và [Dependency resolution settings](https://pnpm.io/settings/dependency-resolution).
- [TanStack Router](https://tanstack.com/router/latest/docs/framework/react/overview), [TanStack Query](https://tanstack.com/query/latest/docs/framework/react/overview), [Network mode](https://tanstack.com/query/latest/docs/framework/react/guides/network-mode).
- [Zustand](https://zustand.docs.pmnd.rs/).
- [Tailwind CSS compatibility](https://tailwindcss.com/docs/compatibility), [shadcn/ui](https://ui.shadcn.com/docs), [Radix Primitives](https://www.radix-ui.com/primitives/docs/overview/introduction), [Base UI](https://base-ui.com/).
- [React Hook Form](https://react-hook-form.com/), [Zod](https://zod.dev/).
- [TanStack Table](https://tanstack.com/table/latest), [TanStack Virtual](https://tanstack.com/virtual/latest).
- [ESLint](https://eslint.org/docs/latest/), [typescript-eslint shared configs](https://typescript-eslint.io/linting/configs/), [Typed linting](https://typescript-eslint.io/getting-started/typed-linting/), [Prettier](https://prettier.io/docs/).
- [Oxlint](https://oxc.rs/docs/guide/usage/linter.html), [Biome](https://biomejs.dev/).
- [dependency-cruiser](https://github.com/sverweij/dependency-cruiser), [Rules reference](https://github.com/sverweij/dependency-cruiser/blob/main/doc/rules-reference.md).
- [Knip](https://knip.dev/), [Resolve reported issues](https://knip.dev/guides/handling-issues).
- [Nx](https://nx.dev/), [Syncpack](https://jamiemason.github.io/syncpack/).

#### Rust, static analysis và testing

- [Rust Book](https://doc.rust-lang.org/book/), [Cargo Book](https://doc.rust-lang.org/cargo/), [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html).
- [Clippy usage and lint groups](https://doc.rust-lang.org/clippy/usage.html), [Rustfmt](https://github.com/rust-lang/rustfmt).
- [Serde](https://serde.rs/), [thiserror](https://github.com/dtolnay/thiserror), [anyhow](https://github.com/dtolnay/anyhow).
- [Tokio](https://tokio.rs/), [tracing](https://github.com/tokio-rs/tracing), [reqwest](https://docs.rs/reqwest/).
- [cargo-machete](https://github.com/bnjbvr/cargo-machete), [cargo-udeps](https://github.com/est31/cargo-udeps), [cargo-hack](https://github.com/taiki-e/cargo-hack).
- [ast-grep](https://ast-grep.github.io/), [Dylint](https://github.com/trailofbits/dylint).
- [Nextest](https://nexte.st/docs/), [Coverage integration](https://nexte.st/docs/integrations/test-coverage/).
- [proptest](https://github.com/proptest-rs/proptest), [cargo-mutants](https://mutants.rs/), [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov).
- [Miri](https://github.com/rust-lang/miri), [Loom](https://github.com/tokio-rs/loom), [Rust Fuzz Book](https://rust-fuzz.github.io/book/), [Kani](https://model-checking.github.io/kani/), [Verus](https://github.com/verus-lang/verus), [Creusot](https://github.com/creusot-rs/creusot).
- [Vitest](https://vitest.dev/), [Testing Library](https://testing-library.com/), [fast-check](https://fast-check.dev/), [StrykerJS](https://stryker-mutator.io/docs/stryker-js/introduction/), [axe-core](https://github.com/dequelabs/axe-core), [Playwright](https://playwright.dev/), [MSW](https://mswjs.io/).

#### Bảo mật, dependency và CI

- [cargo-deny checks](https://embarkstudios.github.io/cargo-deny/checks/index.html), [RustSec](https://rustsec.org/), [cargo-vet](https://mozilla.github.io/cargo-vet/), [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable).
- [OSV-Scanner](https://google.github.io/osv-scanner/), [Gitleaks](https://github.com/gitleaks/gitleaks).
- [GitHub CodeQL for compiled languages](https://docs.github.com/en/code-security/concepts/code-scanning/codeql/codeql-for-compiled-languages), [Code scanning configuration](https://docs.github.com/en/code-security/reference/code-scanning/workflow-configuration-options).
- [Semgrep](https://semgrep.dev/docs/), [SonarQube](https://docs.sonarsource.com/sonarqube-server/).
- [Renovate](https://docs.renovatebot.com/), [Dependabot](https://docs.github.com/en/code-security/dependabot).
- [actionlint](https://github.com/rhysd/actionlint), [zizmor](https://docs.zizmor.sh/).
- [GitHub required status checks — troubleshooting](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).
- [Securely using pull_request_target](https://docs.github.com/en/actions/reference/security/securely-using-pull_request_target).
- [GitHub CODEOWNERS](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners).
- [OWASP Application Security Verification Standard](https://owasp.org/www-project-application-security-verification-standard/) dùng làm nguồn tham khảo phù hợp threat model, không coi toàn bộ web-only requirements áp dụng nguyên xi cho desktop.

### 17.5. Trạng thái xác minh và giới hạn

Tài liệu tổng hợp các yêu cầu correctness-first của người dùng, nghiên cứu trước đó về TypeScript/architecture/CI và review Tauri 2/Rust/frontend trong cuộc trao đổi. Các thông tin quan trọng về Tauri static frontend, command ACL/capabilities, CSP, SQLx offline checking, tauri-specta pre-releases, WebdriverIO native provider, updater và GitHub status-check semantics được đối chiếu với tài liệu upstream. Các bảng quyết định thể hiện khuyến nghị kỹ thuật, không phải kết quả benchmark định lượng.

- Không có repository hoàn chỉnh để chạy các code snippets, tool config, E2E hoặc release workflow; snippets là hướng dẫn/khung triển khai phải validate sau khi chọn phiên bản.
- Chưa chốt thiết kế sản phẩm, quy mô dữ liệu, platform minimum, threat model chi tiết, Git hosting plan/license, deployment và các invariant thực tế. Các mục feature/risk cần điều chỉnh.
- Không tuyên bố mọi công cụ đều cần cài hoặc tất cả OS đều được hỗ trợ.
- Khi triển khai thực tế, ưu tiên tạo minimal vertical slice, chạy guardrails, xác minh trên target OS rồi cập nhật guide và ADR. Không áp dụng nguyên xi mọi ví dụ config.
- Công cụ không thay thế việc xác định đúng yêu cầu, review nghiệp vụ, xác minh security-sensitive changes hoặc kiểm thử thực tế.

---

**Quyết định cốt lõi:** Tauri 2 + React/TypeScript/Vite + Rust modular monolith, strong types và explicit boundaries; SQLite/SQLx nếu có data nghiệp vụ; typed linting, dependency policies, architecture enforcement, deterministic tests, runtime contracts và protected CI. Bổ sung native E2E trước production và deep verification theo rủi ro.

**Đích đến:** một codebase mà thay đổi đúng được thực hiện dễ dàng, thay đổi sai khó lọt qua, bằng chứng kiểm chứng có thể tái lập, và độ phức tạp chỉ tăng khi giá trị thực tế biện minh cho nó.
