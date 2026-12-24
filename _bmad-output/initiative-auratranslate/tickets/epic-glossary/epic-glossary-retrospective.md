---
epic: epic-glossary
date: 2026-12-23
verdict: accepted-with-open-items
criteria: declared
headless: false
---

# Retrospective — Epic 3: Glossary — chốt thuật ngữ một lần, dùng mãi

🔵 **Đối chiếu lại 2026-12-23 ở §9.** §1–§8 là bản ghi ngày 2026-08-26; chỗ nào hai bên khác nhau thì §9 đúng.

**Ngày:** 2026-08-26 · **Chủ trì:** Amelia (Developer) · **Chủ dự án:** Ice
**Chế độ:** retro **ĐẦY ĐỦ** — 12/12 story `done`, `pending_stories` rỗng.
**Baseline:** `4df42f8` *(master, cây sạch lúc bắt đầu lượt rà)*

> 🔵 Tệp này mang **frontmatter YAML** mà hai retro trước không có. Lý do: bản `bmad-retrospective`
> hiện tại đòi một khối máy đọc được — một cổng epic hoặc orchestrator đọc `verdict` để quyết
> có giữ epic kế tiếp lại không. `sprint-status.yaml` **không** chở phán quyết: khoá
> `epic-3-retrospective` chỉ nói *"retro đã chạy"*, không nói *"epic đã đạt"*. Ai muốn biết
> phán quyết phải đọc **ở đây**.

---

## 1. Lượt rà này đo bằng gì

Không lấy một bảng số nào trong tệp story làm đúng sẵn.

**Dải diff của epic:** `a2eaf7c^..e663705`
*(`a2eaf7c` = commit đầu của Story 3.1; cha của nó là `a83a1b7`. Dùng `^` vì `A..B` **loại** `A`
— thiếu dấu đó thì trọn Story 3.1 biến mất khỏi diff, khỏi bảng quy commit, và khỏi bằng chứng
cho phán quyết. `e663705` = commit cuối của epic, cụm F của lượt rà toàn epic. `4df42f8` đứng
sau nó là Story 4.1, **ngoài** phạm vi.)*

**Đo được trên dải đó** *(`git_evidence.py`, 2026-08-26)*:

| Chỉ số | Số |
|---|---|
| Commit | **45** (0 merge — `merge_count` = 0, nên `merges_measured` = 0 KHÔNG phải một lỗ đo) |
| Tệp chạm | **153** |
| Dòng | **+48.169 / −1.473** (net +46.696) |
| Revision nhị phân chưa đo được | **1** (`planning-artifacts/ux-designs/.DS_Store`) — churn thật của đường đó **ít nhất** bằng số đã ghi |

**Quy commit về story** *(khớp theo biên từ trên tiêu đề commit)*:

| Story | Commit | Story | Commit |
|---|---|---|---|
| 3.1 | 2 | 3.6 | 1 |
| 3.2 | 2 | 3.7 | 2 |
| 3.3 | 4 | 3.8 | 2 |
| 3.4 | 2 | 3.9 | 2 |
| 3.4b | 4 | 3.10 | 2 |
| 3.5 | 2 | 3.10b | 5 |

**16 commit KHÔNG quy về story nào** — và đó là một dữ kiện, không phải một lỗ hổng đo:
sáu commit là **lượt rà đối kháng toàn epic chia sáu cụm A–F** (`3e76711` · `db3833b` ·
`0f07184` · `3be0f5f` · `85a7ab2` · `e663705`), mười commit còn lại là hạ tầng và sổ sách
(`fffd9c2` + `9583263` job e2e nightly · `fd46007` AD-48 · `a32b335` biên soạn lại
epic-3-context · `dae3a3d` + `044d7a6` chữ ký của Ice · `d041f4d` điểm đo WAL thứ ba ·
`6a517d1` gỡ `.DS_Store` · `ce5d276` + `da68125` ngày xác minh trong `AGENTS.md` ·
`741178d` sửa xử lý mục Glossary).

### Kho chứng cứ — có gì và thiếu gì

| Nguồn | Trạng thái |
|---|---|
| Spec epic + AC đã khai | ✅ `epics.md:2780–3316` — 12 story, AC dạng Given/When/Then. Phán quyết Phase 4 xử theo tiêu chí **ĐÃ KHAI**, không phải tiêu chí suy ra từ diff |
| Bảng truy vết FR | ✅ `epics.md:696–705, 763–764` — Epic 3 phủ FR46, FR47, FR48, FR49, FR50, FR51, FR52, FR53, FR55, FR113, FR114 + NFR9 |
| Tệp story | ✅ 12 tệp `3-*.md` + 6 spec cụm rà + `spec-3-5-fix-review-findings.md` |
| Sprint status | ✅ `sprint-status.yaml` — 12/12 `done`, `pending_stories` rỗng, khoá retro `optional` |
| Retro epic trước | ✅ `epic-2-retro-2026-08-18.md` (435 dòng) + `epic-1-retro-2026-08-11.md` |
| Sổ nợ | ✅ `deferred-work.md` — +2.622 dòng qua 29 commit trong riêng epic này |
| **Session log** | ❌ **KHÔNG CÓ** — không tệp log phiên nào trong kho. ⇒ Phần phân tích **bài học quy trình** ở đây rút từ **tệp story, thông điệp commit và sổ nợ**, không từ bản ghi phiên. Chỗ nào cần biết *"phiên đó đã thử gì rồi bỏ"* thì lượt này **không trả lời được** |

---

## 2. Epic 3 giao được gì

**Phạm vi khai:** FR46 · FR47 · FR48 · FR49 · FR50 · FR51 · FR52 · FR53 · FR55 · FR113 ·
FR114, cộng NFR9 *(mang dữ liệu đi qua CSV)*. Ba FR phải chia đôi/chia ba mới đóng được:
**FR49** đi qua ba story *(3.9 quản lý · 3.10 định dạng và đường ghi · 3.10b hộp thoại chọn tệp)*
và **FR50** đi qua hai *(3.4 nửa khớp + bề mặt IPC · 3.4b nửa giao diện)*.

**83 tệp MỚI** ra đời trong epic:

| Nơi | Tệp mới |
|---|---|
| `tests/frontend/` | **21** |
| `_bmad-output/implementation-artifacts/` | **21** *(12 story + 6 spec cụm rà + phần còn lại)* |
| `src/` | **13** *(cộng 4 nữa dưới `src/panels/`, 1 dưới `src/config/`)* |
| `src-tauri/src/core/glossary/` | **9** |
| `src-tauri/tests/` | **8** |
| `e2e/specs/` | **2** |
| `src-tauri/src/commands/` | **1** |

**Bề mặt và dữ liệu:** 15 vỏ `#[tauri::command]` mới, **toàn bộ** trong module lồng
`commands/glossary.rs::wire`, **15/15 lấy `State` qua `try_state`** và **0/15 dùng `state()`
trần** — khuôn hai lớp giữ nguyên trọn epic. Lược đồ `project.db` nhận bảng
`glossary_candidate` ở **bước 13** của `PROJECT_MIGRATIONS`; hôm nay cả kho có **19** bước di
trú. **161 khoá `vi.json` mới.**

**Lưới nghiệm thu Epic 3 dựng được:**

| Đường | Số |
|---|---|
| Test Rust mang tiền tố `glossary_` | **259 ca** / 8 tệp *(`glossary_contract` 72 · `exchange_contract` 61 · `scan_contract` 30 · `commands_contract` 29 · `import_dialog_contract` 24 · `marks_contract` 17 · `boundary` 13 · `han_viet_suggestion_contract` 13)* |
| vitest `glossary*.test.ts` | **241 ca** / 17 tệp |
| e2e chạm Glossary | **2/13 spec** |

**Sổ nợ:** khối Epic 3 của `deferred-work.md` chở **90 mục**, mỗi mục có `source_spec` trỏ
đúng story hoặc spec cụm rà sinh ra nó — **không mục nào mồ côi**, và `check:debt-owner`
xanh. Đây là luật Story 2.13 dựng, và nó **đã trả lãi trọn epic này**.

### Trạng thái cây, đo lại 2026-08-26 (không trích số của story)

| Đường | Kết quả |
|---|---|
| **13/13 cổng tĩnh** (`check:deps` · `tokens` · `i18n` · `commands` · `layout` · `panel-refs` · `scope` · `scope:bundled` · `dict` · `dict-manifest` · `gates` · `debt-owner` · `lint`) | **PASS** |
| `npm run test` (vitest) | **567/567 xanh**, 43 tệp, 7,13 s |
| `cargo test --locked` *(chạy từ `src-tauri/`)* | **723 xanh · 0 đỏ · 6 ignored**, exit 0 |

⚠️ **Một cảnh báo về cách chạy, ghi ra vì tôi vừa vấp:** lượt đầu tôi gọi
`cargo test --locked --manifest-path src-tauri/Cargo.toml` **từ gốc kho** và doctest đỏ với
`E0463 can't find crate`. Đó **không** phải một khuyết tật của cây — chạy lại từ trong
`src-tauri/` thì trọn bộ xanh. Một lượt đỏ do gọi sai chỗ đọc lên **giống hệt** một lượt đỏ
thật; ghi lại để người sau không mất một vòng chẩn đoán.

---

## 3. Phát hiện

Mỗi mục kèm nguồn trỏ được. Mục nào tôi không trỏ được vào nguồn thì đã bỏ, không báo.

### 🔴 F1 — Sáu sàn quần thể cùng trôi khỏi dải 80–85%, và đây là lần lặp **THỨ HAI** của một hình dạng kho đã tự đặt tên

Luật kho: *"cây rỗng không phải cây sạch"* — cổng đếm số tệp và `abort()` khi **dưới sàn**,
sàn đặt ở **~80–85 %** số thật. Sáu sàn đọc `src/**` đều được nâng lần cuối ở **Story 3.5/3.6
(2026-08-22)**, rồi Story 3.7 → 3.10b **cộng sáu cụm rà** thêm tệp liên tục mà **không lượt nào
đếm lại**:

| Cổng | Hằng | Sàn | Số thật lúc đặt | Số thật **hôm nay** | Tỷ lệ nay |
|---|---|---|---|---|---|
| `check-commands.mjs:211` · `check-i18n.mjs:310` | `VUE_FLOOR` | 16 | 19 (84,2 %) | **22** | **72,7 %** |
| `check-commands.mjs:236` | `TS_FLOOR` | 39 | 47 (83,0 %) | **51** | **76,5 %** |
| `check-panel-refs.mjs:555` | `FILE_FLOOR` | 39 | 47 (83,0 %) | **51** | **76,5 %** |
| `check-layout.mjs:110` | `FILE_FLOOR` | 56 | 66 (84,8 %) | **73** | **76,7 %** |
| `check-tokens.mjs:91` | `FILE_FLOOR` | 58 | 69 (84,1 %) | 75 | 77,3 % |
| `check-tokens.mjs:103` | `COMPONENT_FILE_FLOOR` | 56 | 66 (84,8 %) | 72 | 77,8 % |
| `check-i18n.mjs:288` | `RS_FLOOR` | 44 | 53 (81,5 %) | **55** | 78,6 % |

🔴 **Chỗ đau không phải con số, mà là việc kho đã viết sẵn câu cảnh báo cho đúng lần này.**
`scripts/check-layout.mjs:104-106`, viết ở Story 2.12: *"Đây là hình dạng hỏng **ÊM** nhất của
một sàn: nó **KHÔNG đỏ oan bao giờ**, nó chỉ lặng lẽ thôi canh. Một sàn dưới dải là một sàn
**đã tắt mà không ai biết**."* Và `:107-109` ghi một ràng buộc **Ice đã ký** (quyết định #7 của
Story 2.12): *"cổng nào đọc `src/**` thì **phải xét lại sàn quần thể**."*

⇒ Một luật đã ký bị bỏ lỡ suốt nửa sau của epic, và **theo cấu tạo thì không cổng nào đỏ được
vì chuyện đó** — một sàn quá thấp chỉ thôi canh, nó không kêu. Đây là lần **thứ hai** cùng
một hình dạng *(lần đầu: Story 2.12, ba story 2.5c/2.5d/2.10 thêm tệp mà không ai đếm lại)*.

**Phán định: FIX NOW.** **Bài học ngược dòng:** nâng sàn bằng tay là một nhịp con người sẽ
quên lần thứ ba. Thứ đóng được nó là **một phép tự kiểm trong chính cổng** — cổng tự đối chiếu
sàn với quần thể nó vừa đếm và **đỏ khi tỷ lệ tụt dưới 80 %**, biến một món nợ vô hình thành
một ca đỏ.

### 🔴 F2 — Lăng kính rà **theo story** không nhìn được qua ranh giới story, và mệnh đề đó nay có SỐ

Cả 12 story đều đã qua vòng rà ba lớp **của riêng nó** trước khi lên `review`. Sau khi cả 12
`done`, một vòng rà **toàn epic** chạy trên `a2eaf7c~1..HEAD` và trả **55 phát hiện**, chia
sáu cụm A–F.

Chi phí vá, đo trên chính sáu commit đó:

| Cụm | Commit | Tệp | Dòng |
|---|---|---|---|
| A — sáu chỗ bỏ sót một khuôn đã vá ngay cạnh | `3e76711` | 12 | +1.334 / −36 |
| B — chín chỗ ở đường CSV/TSV | `db3833b` | 9 | +1.344 / −60 |
| C — mất cập nhật im lặng ở nhịp hai lượt nhập | `0f07184` | 13 | +1.339 / −57 |
| D — mười một chỗ ở frontend Glossary | `3be0f5f` | 22 | +2.171 / −61 |
| E — ba vệ bị cắt mà bộ test vẫn xanh trọn | `85a7ab2` | 5 | +845 / −3 |
| F — tám chỗ rải bốn tầng, ba phát hiện bị bác | `e663705` | 15 | +1.708 / −104 |
| **Tổng** | | **76** | **+8.741 / −321** |

⇒ **+8.741 dòng ≈ 18,1 %** toàn bộ dòng thêm của epic (48.169) được tiêu **sau khi mọi story
đã `done`**, cho những thứ 12 vòng rà per-story không thấy.

🔴 **Cụm E là bằng chứng đắt nhất, vì nó là lượt CHẠY chứ không phải lượt đọc:** ba vệ sản
phẩm bị **cắt bỏ hẳn** mà bộ test vẫn xanh trọn — `zh_nested_padding` cắt vế `drop_first` ⇒
137 ca Rust vẫn xanh; ép `hasIpcBridge()` trả `false` ⇒ 238 ca / 16 tệp vitest vẫn xanh (và
`__TAURI_INTERNALS__` xuất hiện **0 lần** trong 16 tệp `glossary*.test.ts`); đường đọc
`glossary_scan_threshold` gãy hoàn toàn mà `ipc_contract.rs:177` vẫn xanh vì nó chốt cứng
đúng giá trị mặc định.

**Phán định: CHẤP NHẬN kết quả, ĐỔI quy trình.** Vòng rà toàn epic **đáng giá và phải giữ** —
nó không phải một lượt dư. Bài học ngược dòng: **đừng đợi tới cuối epic**. Ranh giới hai story
kề nhau nên được rà **ngay khi story sau đóng**, khi cả hai còn trong tầm nhớ.

### 🔴 F3 — Năm AC *"làm được hoàn toàn bằng bàn phím"* đóng bằng **ngữ nghĩa HTML**, không bằng một lượt đo

AC này xuất hiện ở **năm** story: 3.3 · 3.6 · 3.8 · 3.9 · 3.10b. Cả năm đóng đúng theo ngữ
nghĩa phần tử (`<input>` · `radiogroup` · `<button>` · `tabindex`) — một lựa chọn thiết kế
**đúng**, có lý do viết tại chỗ. Nhưng `happy-dom` **không phải WebKit**, và luật kho
(`tests/AGENTS.md`) xếp mọi mệnh đề về **tiêu điểm thật** và **thứ tự Tab** vào bàn đo/e2e.

Đo hôm nay:

- **2/13** spec e2e chạm Glossary *(`glossary-quick-add.e2e.mjs` · `story-3-5-review.e2e.mjs`)*
- **0/13** spec chạm bề mặt **ĐÁNH DẤU** — `grep -rlE "glossary-confirmed|glossary-pending|glossaryMarks|glossary_marks" e2e/` = **0**

⇒ **Nửa người dùng NHÌN THẤY của FR50** — thứ Story 3.4b tồn tại để giao — chưa có một lượt
chạy nào trên engine thật. Cộng thêm: job e2e chỉ chạy **nhịp đêm, macOS, `schedule` +
`workflow_dispatch`** (`ci.yml:716,721`), **không** trên `push`.

**Phán định: HOÃN, có chủ** — đã nằm trong `deferred-work.md` với chủ. Nhưng nó **cộng dồn**
với B10 của retro Epic 2 (*"đường nghiệm thu giá trị nhất là bàn tay Ice, và nó không phải một
quy trình"*), nên nó lên action item.

### 🔴 F4 — Sáu khoá `in-progress` không nhúc nhích qua trọn epic — lặp lần **THỨ BA**

`sprint-status.yaml` bị chạm **24 lần** trong dải epic. Sáu khoá này giữ nguyên
`in-progress` từ `a2eaf7c^` tới hôm nay: `1-3-ci` · `1-20-lich-su` · `1-21-phim-tat` ·
`1-22-bo-chay-e2e` · `2-3-hop-dong-flush` · `2-4-mui-tham-do`.

Retro Epic 1 §8.2 đặt tên nó. Retro Epic 2 F5 gọi thẳng là *"lặp nguyên văn từ retro Epic 1
§8.2"* và ghi rằng tiền đề chặn của `2-3` **đã hết đúng từ 2026-08-18**, đo được ba mệnh đề.
Tám ngày và một epic sau, `2-3` vẫn đậu ở đó.

⇒ Đây **không** phải một lời kêu gọi tự chấm `done` — luật kho cấm đánh dấu đạt bằng suy luận,
và tôi giữ luật đó. Cái đo được là: **một trạng thái mang nghĩa *"đang làm"* đã mang nghĩa
*"không ai làm"* suốt ba epic**, và không cơ chế nào phát hiện điều đó.

**Phán định: FIX NOW (quy trình).** Bài học ngược dòng: `in-progress` cần một **hạn**, hoặc
một trạng thái thứ tư nói thật — cùng đúng lớp vấn đề mà Story 2.13 đã giải cho sổ nợ bằng
cách thêm *"KHÔNG LÀM, và đây là lý do"*.

### ⚠️ F5 — `commands/project.rs` chở 398 dòng điều phối quét Glossary, **không một dòng biện minh**

`src-tauri/src/commands/project.rs` tự khai ở doc đầu tệp là *"Bề mặt IPC tạo một Tác phẩm"*.
Nhưng dòng **288–685** — **398 dòng, 25,8 % tệp** — là `GlossaryImportScanEvent` ·
`ImportScanGeneration` · `dictionary_probe_from_grouped` · `spawn_import_scan` ·
`filter_and_enqueue_current_import_scan` · `guarded_dict_layers`, tức trọn khối điều phối
quét-nhập Glossary.

Luật kho: *"module Rust đặt theo **KHÁI NIỆM MIỀN**, không theo nhóm năng lực."* Đối chứng
phân biệt: `core/glossary/store.rs` **cũng** to (1.777 dòng, hạng 2 toàn kho, gấp 6× trung vị
296 và vượt p90 42 %) nhưng doc-comment dòng 1–46 **tự bảo vệ hình dạng đó bằng lý lẽ kiến
trúc tường minh** *("MODULE MIỀN SỞ HỮU ĐIỀU KIỆN CHÈN — cố ý LỆCH tiền lệ")*, và mỗi hàm
khớp-chuỗi có doc riêng nói vì sao nó không nằm ở `core::matching`. `project.rs` **không có
đoạn nào** như thế cho khối Glossary — `grep "vì sao\|tại sao"` trong tệp không ra.

⇒ Chênh lệch không nằm ở số dòng, nằm ở chỗ **một tệp giải trình còn tệp kia thì không**.

**Phán định: HOÃN, cần một chủ.** Đây là quyết định kiến trúc (dời khối xuống
`core/glossary/scan.rs` hay giữ và viết ra lý do), không phải một lượt dọn tiện tay.

### ⚠️ F6 — Ba khuôn bị chép tay thay vì rút thành một chỗ dùng chung

| Khuôn | Bản gốc | Bản chép |
|---|---|---|
| `focusableWithin` + `trapTab` *(8 dòng, giống nhau tới từng ký tự, kể cả selector CSS và công thức `(next + stops.length) % stops.length`)* | `src/GlossaryQueueOverlay.vue:78-104` (Story 3.8) | `src/GlossaryManageOverlay.vue:174-211` (Story 3.9) — và **năm** overlay nữa ngoài Epic 3 (`AttributionOverlay` · `GlossarySettingsOverlay` · `GlossaryImportOverlay` · `ShortcutsOverlay` · `SegmentHistoryOverlay`). Kho **không có** composable nào |
| Guard làm mới dấu Glossary *(`chapterId === null \|\| chapter === null \|\| chapterId !== chapter.chapter_id`)* | `src/glossaryQuickAddState.ts:353-366` | `src/glossaryManageState.ts:428-436` · **và viết tay lần thứ ba, không gọi hàm nào**, ở `src/main.ts:530-533` |
| `decode_*` *(giải mã cột enum, trả lỗi đọc-được khi lệch `CHECK`)* | `core/glossary/store.rs:358-365` | `store.rs:371-380` · `core/glossary/candidate_store.rs:381-390` |

⚠️ **Cả ba chỗ chép đều mang chú thích tự khai là bản chép** *("Cùng khuôn …", "Cùng lý do
…")*. Đây **không** phải phiên sau không biết phiên trước — đây là **biết mà chọn chép**. Nên
bài học không phải *"agent mất trí nhớ"*, mà là: **kho chưa có chỗ để đặt một composable
dùng chung ở frontend**, và chú thích *"cùng khuôn X"* đang được dùng thay cho việc rút gọn.

**Phán định: CHẤP NHẬN cho `decode_*`** *(ba bản, ba kiểu khác nhau, chi phí generic lớn hơn
lợi)*; **FIX NOW cho `trapTab`** *(bảy bản, một hàm, và nó là bề mặt a11y)*; **FIX NOW cho
guard làm mới dấu** *(ba bản, một bản KHÔNG gọi hàm — đó là bản sẽ lệch trước)*.

### ⚠️ F7 — Một cạnh phụ thuộc mới không cổng ranh giới nào canh

`core/glossary/store.rs:1219` gọi `crate::core::segment::split::LANG_CHINESE` bằng full-path
(không `use`). Kho có **7** tệp `*_boundary.rs`; `segment_boundary.rs` canh ba mệnh đề khác
*(bộ tách chỉ ở Rust · không đường nào tính lại ranh giới lúc mở Chương)*, còn
`glossary_boundary.rs` chỉ canh chiều **VÀO** `glossary/`. **Không tệp nào canh chiều
`glossary/ → segment/`.**

⚠️ Đối chứng nội bộ đáng ghi: `core/glossary/exchange.rs:61-62` làm **ngược lại** — cố ý
KHÔNG phụ thuộc `core::segment`, chép hằng BOM thay vì `use`. Hai tệp cùng module, hai chính
sách khác nhau, không nơi nào nói cái nào đúng.

**Phán định: HOÃN** — một cạnh không ai canh chưa phải một lỗi; nó là một cửa mở. Đưa vào sổ
nợ có chủ.

### ✅ F8 — Đối chiếu spec ↔ bản đã dựng: **không AC nào bị âm thầm bỏ**

Rà trọn 12 story theo bốn ô *(đóng-có-phép-kiểm / đóng-không-ai-canh / bị-âm-thầm-bỏ /
thêm-không-ai-đặc-tả)*: **ô "bị âm thầm bỏ" rỗng**. Mọi chỗ mã "thiếu" so với trực giác đều đã
được chính dự án phân loại là *"năng lực chưa dựng, không phải lệch spec"* và ghi nợ **có
chủ** — đúng luật kho.

Bốn trụ định vị được nghiệm thu bằng **cấu trúc**, không bằng kỷ luật:

- **AD-20 / FR55** *(không cơ chế nào tự ghi vào Glossary)* — 4 hàm ghi bị khoá trong
  `GLOSSARY_ONLY_SURFACE`, mọi chỗ gọi sản phẩm đi qua `QUICK_ADD_SURFACE` (12 hàm, mỗi hàm
  gắn một thao tác người dùng tường minh). Cổng: `glossary_boundary.rs`.
- **AD-36** *(đúng MỘT truy vấn trả mục đủ điều kiện chèn)* — `entries_eligible_for_injection`
  (`store.rs:753`) là hàm **duy nhất** trả `Vec<GlossaryEntry>` đã lọc; `load_tier` trả
  `BTreeMap` thô. Cổng:
  `glossary_boundary.rs::only_entries_eligible_for_injection_may_be_called_from_outside_glossary`.
- **Cạnh `glossary/ → dict/`, không chu trình** — cổng
  `dict_boundary.rs:1132` **cộng một phép tự kiểm bằng mutation**
  (`:1188 the_reverse_edge_check_would_catch_a_planted_violation`). Đây là hình dạng cổng
  **tốt nhất** kho có.
- **`capabilities/main.json` giữ đúng ba quyền** sau khi thêm hộp thoại chọn tệp; payload
  release đo **bằng byte** *(7.555.496 → 7.711.888, delta **156.392 byte**, 2026-08-25,
  `rustc 1.97.1`)*, dưới trần 1 MB mà AD-48 đặt.

### ⚠️ F9 — Ba AC đóng **không ai canh**, và cả ba có cùng một lý do gốc

| AC | Đóng bằng | Ai canh |
|---|---|---|
| 3.5 *"quét chạy nền, không chặn thao tác"* | lập luận kiến trúc *(luồng riêng, khoá `OpenWorkState` chỉ giữ hai khối ngắn)* | **KHÔNG AI** — 0 số khung hình thật. Chính story tự nhận *"§Boundaries cấm đóng kiểu này"* |
| 3.6 *"chỉ MỘT dải mọc, chốt Glossary thắng"* | `panels/inlineStripPriority.ts::topmostStrip` + `PRIORITY_ORDER` | `inlineStripPriority.test.ts` — nhưng bằng **dữ liệu bịa**: Proofreader và TM **chưa có component thật**, nên tình huống ba dải cạnh tranh mà AC mô tả **chưa từng xảy ra trong sản phẩm**. Đối chứng *"gỡ vá ⇒ đỏ"* **không chạy được** vì chưa có đối thủ để gỡ |
| 3.6 *"hợp âm `Mod+Alt+C` qua đường phân phối phím THẬT"* | hàm state được test trực tiếp | **KHÔNG AI** ở tầng sổ đăng ký lệnh |

⇒ Lý do gốc chung: **AC mô tả một tương tác giữa nhiều thành phần, mà một trong các thành
phần thuộc epic chưa tới.** Đây đúng là *"năng lực chưa dựng ≠ lệch spec"* — nhưng nó cũng
nghĩa là ba AC ấy **chưa được nghiệm thu**, và đánh dấu chúng `done` là làm tròn lên.

**Phán định: HOÃN, có chủ** — và ghi rõ vào sổ nợ rằng chúng chờ **Epic 9 (Proofreader)** và
**Epic 7 (TM)** mới đối chứng được.

### ⚠️ F10 — Story 3.7 tự tạo ra một chỗ nối thứ **NĂM** rồi không nối

AC 3.4b khoá tần suất: *"đúng **MỘT** lượt mỗi lần mở Chương, cộng một lượt làm mới khi
Glossary đổi hoặc segment gộp/tách — **không một lượt nào trên đường gõ**."* Đo hôm nay: đúng
**bốn** chỗ gọi `refreshGlossaryMarks`, **không chỗ nào trên đường gõ** — `editorPanelState.ts:2070`
(gộp/tách) · `glossaryQuickAddState.ts:365` (3.3) · `glossaryConfirmStripState.ts:403` (3.6) ·
`glossaryManageState.ts:435` (3.9). ✅ AC đạt.

Nhưng **Story 3.7 tạo ra một phụ thuộc mới mà không AC nào của nó nhắc**: đề xuất Hán Việt
phụ thuộc **tập nguồn từ điển đang bật**, nên tắt/bật một nguồn *phải* làm mới dấu Glossary —
mà `dictSourcesState.ts:212` chỉ gọi `refreshHanViet()`. Chỗ gọi thứ **NĂM** cần có và **chưa
nối**.

⚠️ Vá chỗ này **đụng một câu Ice đã ký 2026-08-21** (`glossaryMarksState.ts:17-24`), nên nó
đúng là một mục **chờ Ice phán quyết**, không phải một dòng vá. Nợ đã ghi có chủ.

**Phán định: HOÃN — chờ Ice.**

### ✅ F11 — Lệch khuôn: **0 mục trụ được**, và đó là một KẾT QUẢ, không phải một lỗ

Rà toàn diff theo 17 luật của `AGENTS.md` (gốc + sáu tệp lồng) và `project-context.md`. Sáu
nghi vấn được điều tra và **cả sáu bị bác bằng một khuôn đúng đối chứng trong kho** — ví dụ
`unwrap_or_else(PoisonError::into_inner)` ở `commands/glossary.rs` **không** lệch: đó là khuôn
sẵn có của tầng `commands/**` từ trước Epic 3 (`chapter.rs` · `project.rs` · `segment.rs` ·
`lib.rs`), khác `core/store/**` một cách **nhất quán**.

Xác nhận **không lệch** ở: `unwrap()`/`expect()` trên đường sản phẩm · `IpcError::new` là
đường dựng lỗi duy nhất · `message_key` qua macro · khuôn `wire` + `try_state` · không văn
bản có dấu trong literal Rust · **`#[allow(...)]` mới = 0** · 9 `eslint-disable` đều **có tên,
có lý do tại chỗ** · thuật ngữ `Work`/`Chapter` (0 ca `Project`/`Book`/`Novel`/`Document` sai
chỗ) · `import type` tường minh · adapter ba trạng thái không ném · 0 `Ref` thiếu `.value` ·
`@click` đúng một `dispatch(...)` · **0 `opacity` làm mờ chữ** trong sáu overlay Glossary
*(hai AC của 3.4b và 3.8 cấm đích danh)* · 0 `v-html` · test không lọt vào `src/**` ·
`setup.ts` không đổi và **0 `?.` né-test nhét vào mã sản phẩm** · 0 `fn test_` · `vi.json`
phẳng, không rỗng, placeholder hợp lệ.

⚠️ **Mật độ chú thích không thưa dần về cuối epic** — đo tỷ lệ dòng chú thích trên tổng dòng
theo thứ tự thời gian: `entry.rs` 0,536 → `candidate_store.rs` 0,415 → `scan.rs` 0,374 →
`exchange.rs` 0,383 → `store.rs` 0,496. Dao động, không đơn điệu giảm. Giả thuyết *"agent mỏi
dần"* **bị bác**.

### 🔴 F13 — Luật *"sổ nợ không mồ côi"* canh chủ **CÓ TỒN TẠI**, không canh chủ **CÒN SỐNG** — 28 mục đang treo

Story 2.13 dựng luật *"mọi món nợ đi vào sổ KÈM MỘT CHỦ"* và cổng `check:debt-owner` cưỡng chế
nó. Cổng **xanh** hôm nay. Nhưng cổng chỉ đọc được rằng **có một chuỗi chủ**; nó không đọc được
rằng chuỗi đó trỏ vào một story **đã đóng**.

Đo trên khối Epic 3 của `deferred-work.md` *(dòng 5413–7847, 89 mục)*:

| | Số |
|---|---|
| Mục giao chủ cho **một STORY** (không phải một người) | **38** |
| Trong đó **chưa có dòng đóng** nào (`→ ✅` / `→ 🟡` / `→ KHÔNG LÀM`) | **29** |
| Trong 29 đó, chủ là một story **Epic 3 đã `done`** | **28** |
| Chủ là story tương lai hợp lệ (`Story 8.14`, Epic 8 còn `backlog`) | 1 |

Phân bố chủ của 28 mục treo: **Story 3.9 (8) · 3.4b (6) · 3.8 (6) · 3.6 (3) · 3.7 (2) ·
3.10 (1) · 3.5 (1) · 3.10b (1)** *(vài mục ghi hai chủ)*.

🔴 **Ca minh hoạ đắt nhất, đã đối chứng tận nguồn** — `deferred-work.md:6389-6401`:

> *"Mở một Tác phẩm thứ hai giữa hai lần khoá ⇒ kết quả quét của Chương đầu **MẤT VĨNH VIỄN** —
> không hàng đợi, không thử lại, không một dấu hiệu nào. […] **(Chủ: Story 3.8** — […] cần một
> vị từ `…HasScanned` chứ không chỉ một danh sách rỗng.)"*

Story 3.8 nay là `done`. `grep -rE "HasScanned|hasScanned|ScanStatus" src/ src-tauri/src/` = **0
kết quả**. Vị từ ấy chưa bao giờ được dựng, và mục nợ không được giao lại cho ai.

⇒ Hậu quả là **đúng lớp lỗi trung tâm mà `AGENTS.md` gọi tên**: người dùng nhập Tác phẩm A, mở
ngay Tác phẩm B, bảng chờ của A rỗng **vĩnh viễn**, và màn Duyệt hàng loạt đọc `status='loaded'`
với 0 hàng — **không phân biệt được** *"rỗng vì mất"* với *"rỗng vì không có ứng viên"*. Cửa sổ
hẹp (~nửa giây) nhưng hậu quả không hồi phục.

**Phán định: FIX NOW (quy trình) + một mục cần Ice giao lại chủ.** Bài học ngược dòng: *"chủ là
một story"* chỉ hợp lệ khi story ấy **chưa đóng**. Đóng một story phải kèm một lượt hỏi *"còn
mục nợ nào đang trỏ vào tôi không?"* — và đó là thứ **cổng đọc được**, vì cả hai vế đều nằm
trong tệp (`sprint-status.yaml` + `deferred-work.md`).

### 🔴 F14 — `TakeTheirs` đổi nội dung mà giữ nguyên nhãn xuất xứ — không AC nào nói, không ai canh

`src-tauri/src/core/glossary/store.rs:1698-1701` ghi **đúng một cột**:

```sql
UPDATE glossary_entry SET translation = ?1 WHERE id = ?2 AND translation IS ?3
```

Việc **không** đụng `note`/`category` là **cố ý và đúng**, có doc-comment giải trình
(`glossary_exchange_contract.rs:899-903`: một tệp hai cột không được xoá `note` thật) và **hai
ca test khoá lại** (`:905`, `:949`). Nhưng `term_origin` thì **không** ca nào đọc sau một lượt
`TakeTheirs` — ca duy nhất assert `term_origin` giữ `Manual` (`:846`) thuộc nhánh
**Identical**, không thuộc `TakeTheirs`.

**Kịch bản hỏng:** một mục người dùng tự gõ (`term_origin = 'manual'`) gặp xung đột khi nhập
CSV; người dùng chọn *"lấy bản của tệp"*. `translation` nay đến **từ tệp**, `term_origin` vẫn
khai **`manual`**. Mục Glossary tự khai một bản dịch nó không tạo ra là *"do người dùng gõ"*.

⚠️ **Vì sao điều đó tốn kém, chứ không chỉ là một nhãn lệch:** AC Story 3.9 đòi *"lọc theo
**xuất xứ**"*, và `RagInjector` (Epic 4) đọc chính trường này để xếp ưu tiên. Đây là cùng hình
dạng với AD-47 ở tầng segment — *"quên vế xuất xứ ⇒ nhãn sai ⇒ không cổng nào đỏ ⇒ lộ ra sau
hàng trăm câu"* — dù AD-47 **không** áp cho Glossary *(`ARCHITECTURE-SPINE.md:785` giới hạn nó
ở `target_text` cấp Segment; đây là `term_origin`/AD-36, một cơ chế riêng)*.

🔴 **Đây KHÔNG phải một lỗi rõ ràng — nó là một QUYẾT ĐỊNH CHƯA AI RA.** AC 3.10 nói *"mục nhập
vào **từ file** mang xuất xứ phân biệt được"*, và một hàng xung đột thì **đã tồn tại** từ trước,
nên AC không phủ ca này. Hai câu trả lời đều bảo vệ được, và chúng cho hai hành vi khác nhau.

**Phán định: CHỜ ICE PHÁN QUYẾT** — không tự vá. Trình cả hai đường ở §8.

### ⚠️ F15 — Hai đầu của đường offset không có test nào so chúng **với nhau**

`glossary_marks_for_chapter` trả offset **tuyệt đối** vào một chuỗi; lưới render **theo từng
segment**. Hai bên nối được nhờ **đúng một** hàm ghép, `joinSegmentSourceText`, dùng chung cho
cả chiều gửi đi lẫn chiều chia mark. Hôm nay hai nửa khớp nhau **bằng cấu tạo**.

Nhưng mỗi bên chỉ đúng với **oracle tự viết**: Rust test bằng chuỗi gõ tay
(`glossary_marks_contract.rs:640-712`), vitest bằng mark tự dựng
(`glossaryMarksMap.test.ts`), và `grep -rE "marks_for_chapter|glossaryMarksForChapter|glossaryMarksBySegment|ChapterSegment" e2e/` = **0**.

**Kịch bản hỏng:** một lượt refactor đổi ký tự nối ở **chỉ một** phía ⇒ **mọi test hiện có vẫn
xanh**, trong khi trên webview thật mọi dấu sau segment đầu tiên lệch vị trí.

⚠️ Đây là một **MỐI LO**, không phải một lỗi đang sống — tôi ghi đúng như vậy.

**Phán định: HOÃN, có chủ** — cùng chủ với F3 (mở bộ e2e sang bề mặt đánh dấu).

### ⚠️ F16 — NFR2 chưa được cộng lại sau khi Story 3.7 thêm việc vào đúng đường đó

Ba số đo đường mở Chương đều đo **TRƯỚC** Story 3.7: **214 ms** (3.4, ≈4,3× trần NFR2 50 ms) ·
**351–436 ms** và **169–218 ms** (3.4b, đã gồm hâm Jieba + khớp). Story 3.7 thêm
`suggest_han_viet_batch` vào **cùng** đường `marks_for_source_text` — và §Ask First của chính
story đòi *dừng và trình số nếu vượt trần*, nhưng nó được đóng bằng **một mục nợ có chủ**, không
bằng một phép đo.

⇒ Tổng chi phí mở Chương sau Epic 3 **chưa ai cộng lại**. Số hiện có là số của một cây **cũ hơn
chính nó**.

**Phán định: HOÃN, chủ Ice** — và nó cộng dồn vào B1 của retro Epic 2 (NFR2 vẫn là một vi phạm
đang sống, đã đo, **vô chủ trên thực tế**).

### 📌 F17 — Một chú thích trỏ sai tệp, và nó chở đúng cái ràng buộc dễ bị nới nhất

`src/panels/glossaryMarksMap.ts:17` viết `core/segment/import.rs::push_segment`. Hai hàm đó
sống ở **`core/segment/split.rs`** — `split.rs:374` (`skip_gap`) và `split.rs:393`
(`push_segment`); `grep` trong `core/segment/` xác nhận `import.rs` **không** chứa hàm nào tên
vậy. *(Spec Story 3.4b ở `epics.md` ghi **đúng** `split.rs` — chú thích trong mã trôi khỏi
spec, không phải ngược lại.)*

⚠️ **Vì sao một tên tệp sai lại đáng ghi:** đoạn chú thích ấy chở **lý do kỹ thuật** vì sao
không được nối `chapter.source_text` thô. Người đọc sau mở `import.rs`, không thấy gì, có thể
kết luận cả đoạn cảnh báo đã lỗi thời và **nới ràng buộc** — mở lại đúng lớp lỗi offset mà nó
tồn tại để chặn.

**Phán định: FIX NOW (một dòng).**

### 📌 F12 — Vệ sinh sổ nợ: một tiêu đề đã hết đúng

`## Deferred from: 3-10b-…` (`deferred-work.md:6837`) chở **28 mục**, nhưng chỉ **5** thuộc
Story 3.10b — **22 mục** còn lại thuộc sáu cụm rà A–F. Mỗi mục **có `source_spec` đúng** nên
không mục nào mất dấu, và `check:debt-owner` xanh. Thứ sai chỉ là **tiêu đề**.

**Phán định: FIX NOW (rẻ)** — tách một tiêu đề `## Deferred from: vòng rà toàn Epic 3 (cụm
A–F)`, theo đúng luật *"mệnh đề hết đúng thì sửa tại chỗ kèm ngày"*.

---

## 4. Nghiệm thu hành vi

🔴 **Ghi thẳng: lượt retro này KHÔNG chạy ứng dụng thật.** Không một luồng Glossary nào được
bấm bằng tay trong phiên này.

**Vì sao, và đó là một giới hạn có thật chứ không phải một lựa chọn:** `src-tauri/resources/dict/`
**rỗng trong cây git** (AD-25 — dữ liệu từ điển đi qua GitHub Release, không qua git), nên
nhánh *"chưa cài từ điển"* là nhánh mặc định ở máy dev; và bề mặt Glossary cần một Tác phẩm
thật có Chương thật để có gì mà đánh dấu.

**Cái ĐÃ chạy trong phiên này** *(và đây là toàn bộ)*: 13/13 cổng tĩnh · vitest 567/567 ·
`cargo test --locked` 723 xanh — ba con số ở §2, đo lại từ nguồn, không trích của story.

**Cái CHƯA chạy, liệt kê để không ai đọc nhầm là "đã kiểm và sạch"**:

| Chưa chạy | Hệ quả |
|---|---|
| Bấm tay trên cửa sổ thật | Vế thị giác của FR50 *(dấu hiện đúng chỗ trên WKWebView)* chưa ai thấy |
| Bộ e2e | 0/13 spec chạm bề mặt đánh dấu; job e2e chỉ chạy **nhịp đêm macOS**, không trên `push` |
| NFR2 bằng khung hình thật | Số 214 ms của Story 3.4 là số **mở Chương**, không phải số khung hình |
| Nửa **Windows** | Hộp thoại chọn tệp đi qua `rfd`/Win32 thay vì AppKit; CI có chạy `windows-2025` cho `check` nhưng **không** chạy e2e |

⇒ Mọi mệnh đề về hành vi lúc chạy trong tài liệu này đến từ **test và mã**, không từ một lượt
dùng thật. Ice là người duy nhất đã bấm hộp thoại thật *(2026-08-25, và lượt đó **bác** một
kết luận đã ghi vào spec — xem §6 action item)*.

---

## 5. Theo dấu action item của retro trước

`sprint-status.yaml` chở **34** action item lúc lượt rà bắt đầu. **18** đã `done`;
**15 `open` + 1 `in-progress`** thuộc các epic trước và được rà dưới đây. 🔴 **Không mục nào có
`id`** — chúng là mục cũ viết trước khi `id` tồn tại, nên muốn đổi trạng thái phải chọn bằng
**`epic` + nguyên văn `action`**, đúng từng ký tự.

**Chỉ MỘT mục có bằng chứng đã đáp đất**, và chỉ mục đó được đề nghị chuyển trạng thái.
🔵 **Ice ký 2026-08-26 và B2 đã được ghi `done`** *(`action_items_updated: 1`)*; **14 mục
`open` + 1 `in-progress`** của các epic trước **giữ nguyên** — không mục nào bị chạm.

| # | Mục | Đáp đất? | Bằng chứng | Trạng thái đề nghị |
|---|---|---|---|---|
| **B2** (epic 2) | Dựng Story 2.12 hạ tầng e2e và cổng còn thiếu | ✅ **RỒI** | `2-12-…` = `done`; `devServerIsUp` nay đi trọn module graph (`e2e/wdio.conf.mjs:95`); `FLUSH_WAIT_MS` **đã GỠ** chứ không nới (`e2e/specs/editor-typing-flush.e2e.mjs:73`, Story 2.12 AC4); `check:panel-refs` đếm `ref` cấp module đối chiếu `resetEditorPanel` và **xanh** hôm nay | ✅ **`done`** — Ice ký 2026-08-26, đã ghi |
| **B1** (epic 2) | Gỡ Story 2.4, đo NFR18 và NFR2 đồng thời | ❌ Chưa | `2-4-…` vẫn `in-progress`, không đổi qua 24 lượt chạm `sprint-status.yaml` trong epic. Và F16 **làm nó nặng thêm**: Story 3.7 thêm việc vào đúng đường đó mà chưa ai cộng số lại | — |
| **B3** (epic 2) | Lượt đóng có chủ cho Story `2-3` | ❌ Chưa | `2-3-…` vẫn `in-progress`. Tiền đề chặn đã hết đúng **từ 2026-08-18** (retro Epic 2 đo ba mệnh đề) — nay là **tám ngày và một epic** | — |
| **B5** (epic 2, Winston) | Rà tồn dư tài liệu quy hoạch | ❌ Chưa | `prd.md` còn **4** chỗ `Panel Source`, đúng bằng số B5 liệt kê. Không đổi | — |
| **B6** (epic 2) | `AD-48` (mô hình hoàn tác) chưa viết, đang chặn AC5 Story 2.9 | 🔴 **XEM F18** | Mục này nay **đọc sai theo hai chiều ngược nhau** — chi tiết ngay dưới bảng | — *(cần Ice sửa nguyên văn mục)* |
| **B7** (epic 2) | Bảng nghiệm thu Windows | ❌ Chưa | Bảng vẫn **không tồn tại**. Epic 3 **cộng thêm 13** mục nhắc Windows vào sổ nợ, và ≥5 mục cũ đã trỏ chủ vào B7 | — |
| **B8** (epic 2) | Đưa 1.20 và 1.21 lên `done` | ❌ Chưa | Cả hai vẫn `in-progress` (F4) | — |
| **B9** (epic 2, Dev) | Ghi hai bài học F4 vào `project-context.md` §Testing Rules | ❌ Chưa | `grep -iE "listener chẩn đoán\|bản chép"` trên `project-context.md` ra **2 hit, cả hai không liên quan** (một về bản chép manifest, một về `is_han`). Không có trong `AGENTS.md` gốc lẫn `tests/AGENTS.md` · `e2e/AGENTS.md` | — |
| **B10** (epic 2) | Quyết một hình dạng cho lượt nghiệm thu tay | ❌ Chưa | **Không hình dạng nào được chốt.** ⚠️ Nhưng Epic 3 vừa cho thêm **một bằng chứng nữa** rằng nó đáng: 2026-08-25 Ice mở hộp thoại trên cửa sổ thật, ứng dụng **treo**, và lượt đo đó **BÁC một kết luận đã ghi vào spec** *(xem §6 AI-7)*. Vẫn là một thói quen may mắn, không phải một quy trình | — |
| epic 1 ×5 | Chẩn đoán AC6/AC7 Story 1.3 · 28 hàng bản đồ thị giác 1.20+1.21 · gom nợ Windows một chủ · bộ e2e chập chờn *(`in-progress`)* · ba món nợ tài liệu cũ (AD-23 · sơ đồ AD-13 · …) | ❌ Chưa | Epic 3 không chạm mục nào trong năm mục này | — |
| epic 10 ×2 | Nút Attribution ra titlebar · FR107 dựng trên GitHub Actions | ❌ Chưa | Cố ý hoãn tới Epic 10 | — |

### 🔴 F18 — Mục **B6** nay sẽ đọc thành *"đã xong"* với người kế tiếp, trên bằng chứng nói về một thứ khác

Nguyên văn B6: *"**`AD-48`** (mô hình hoàn tác) chưa được viết, và nó đang chặn AC5 của Story
2.9. […] Điều kiện xong: **AD-48 có mặt trong `ARCHITECTURE-SPINE.md`**."*

Hôm nay `ARCHITECTURE-SPINE.md:746` có `### AD-48` — nhưng nó là **"Hộp thoại chọn tệp gọi TỪ
RUST"**, viết 2026-08-25 cho Story 3.10b. **Mô hình hoàn tác vẫn chưa được viết.**

Hai vế của B6 hỏng theo hai chiều **ngược nhau**, và đó là chỗ nguy hiểm:

| Vế của B6 | Trạng thái thật |
|---|---|
| *"đang chặn AC5 của Story 2.9"* | 🔵 **HẾT ĐÚNG** — `2-9-…md:83` ghi *"Cửa chặn `AD-48` phân giải bằng cách **RÚT AC**, không bằng một mô hình"*; AC5 nay là *đã rút*, không phải *chưa đạt* |
| *"`AD-48` chưa được viết"* | ✅ **CÒN ĐÚNG** cho **mô hình hoàn tác** — hồ sơ bàn giao `ad-brief-2026-08-17-mo-hinh-hoan-tac.md` §11.4 vẫn ghi *"`AD-48` — **vẫn cần**, nhưng đổi hẳn kích thước"*. Nhưng **số hiệu đã bị dùng mất** |

**Nguyên nhân gốc, đo được:** hồ sơ hộp thoại chọn tệp
(`ad-brief-2026-08-24-hop-thoai-chon-tep.md:26`) chọn số 48 sau khi *"đo 2026-08-24: **spine
dừng ở AD-47**"*. Phép đo ấy **đúng** — và nó đọc **sai quần thể**: nó đếm số đã VIẾT trong
spine, không đếm số đã ĐẶT TRƯỚC trong các hồ sơ bàn giao đang chờ. Hồ sơ hoàn tác dùng
`AD-48` nhất quán ở **năm** chỗ *(§10.4 "Winston cần gì để soạn `AD-48`", §11.4, và ba chỗ
nữa)* từ **2026-08-17**, tức **bảy ngày trước**.

⇒ Người kế tiếp mở B6, `grep AD-48`, thấy nó trong spine, và **tick xong**. Một quyết định kiến
trúc chưa ai ra sẽ **biến mất trong im lặng** — không cổng nào đỏ, vì cả hai `AD-48` đều tồn
tại hợp lệ, chỉ là không cùng một thứ.

⚠️ Đây đúng khuôn *"kiểm điều kiện đo trước khi lật một quyết định"*, chạy **ngược**: điều kiện
**trông như đã thoả** mà chưa.

**Phán định: FIX NOW — nhưng chỉ Ice sửa được**, vì nó vừa là sửa nguyên văn một action item,
vừa là cấp một số hiệu `AD` mới, và `AD` thì giao Winston soạn chứ dev không tự soạn.

---

## 6. Action items

Đề nghị — **không mục nào đã thi hành**. Mọi bản vá và mọi lượt đối chiếu spec ở đây chờ Ice
quyết. Xếp nặng trước.

| # | Việc | Chủ | Nguồn |
|---|---|---|---|
| **AI-1** | 🔴 **Sửa nguyên văn mục B6 và cấp một số `AD` MỚI cho mô hình hoàn tác.** Hai vế phải sửa cùng lúc: gỡ mệnh đề *"đang chặn AC5 Story 2.9"* (đã hết đúng, AC đã rút), và đổi `AD-48` → số kế tiếp còn trống ở **cả** `ad-brief-2026-08-17-mo-hinh-hoan-tac.md` (5 chỗ) **lẫn** mục B6. Trước khi chọn số: đếm **cả** số đã viết trong spine **và** số đã đặt trước trong mọi hồ sơ bàn giao đang chờ | **Ice** → Winston soạn `AD` | F18 |
| **AI-2** | 🔴 **Cấp cho sổ nợ một cổng canh chủ CÒN SỐNG.** `check:debt-owner` hôm nay chỉ hỏi *"có chuỗi chủ không"*. Thêm một phép kiểm: mục nợ nào ghi *"Chủ: Story X.Y"* mà `sprint-status.yaml` nói `X-Y…: done` **và** mục chưa có dòng đóng ⇒ **ĐỎ**. Cả hai vế đều nằm trong tệp, nên phép kiểm này **chạy được không cần con người**. 28 mục hiện treo là bộ ca đỏ đầu tiên của nó. 🔵 2026-09-23: "ghi `Chủ: Story X.Y`" đọc là `Chủ:` **cuối cùng** theo thứ tự đọc của mục, vì một `Chủ:` viết sau thay chủ viết trước; và mục `→ 🟡` cũng bị kiểm, vì phần còn lại của nó cần một chủ còn sống. Đọc theo câu chữ cũ thì 41 mục vừa giao chủ mới sẽ đỏ oan, vì `Chủ:` cũ vẫn nằm trong văn bản | **Dev** | F13 |
| **AI-3** | 🔴 **Giao lại chủ cho 28 mục nợ đang treo**, ưu tiên mục *"Mở Tác phẩm thứ hai giữa lúc quét ⇒ bảng chờ MẤT VĨNH VIỄN"* (`deferred-work.md:6389`) — chủ cũ Story 3.8 đã đóng, vị từ `…HasScanned` chưa bao giờ dựng (`grep` = 0), và hậu quả là dữ liệu người dùng mất không hồi phục | **Ice** | F13 |
| **AI-4** | 🔴 **Cho mỗi cổng đọc `src/**` một phép TỰ ĐỐI CHIẾU sàn**: cổng đếm quần thể rồi so với hằng sàn của chính nó, **đỏ khi tỷ lệ < 80 %**. Sáu sàn hôm nay ở **72,7–78,6 %**. Đây là cách duy nhất đóng được một luật Ice đã ký mà con người vừa quên lần thứ hai — và nó biến một món nợ **vô hình** thành một ca đỏ | **Dev** | F1 |
| **AI-5** | 🔴 **Ice phán quyết: `TakeTheirs` có phải đặt lại `term_origin` không?** Hai đường đều bảo vệ được, và chúng cho hai hành vi khác nhau ở màn lọc-theo-xuất-xứ (AC 3.9) và ở `RagInjector` (Epic 4). Dù chọn đường nào, **kết quả phải thành một ca test** — hôm nay không ca nào đọc `term_origin` sau `TakeTheirs` | **Ice** | F14 |
| **AI-6** | 🔴 **Dời lượt rà ranh giới lên SỚM.** Vòng rà toàn epic trả **55 phát hiện** và tốn **+8.741 dòng ≈ 18,1 %** epic, chạy sau khi cả 12 story đã `done`. Nó **đáng giữ** — nhưng ranh giới hai story kề nhau nên rà **ngay khi story sau đóng**. Quyết một hình dạng: một lượt rà-ranh-giới bắt buộc ở cuối mỗi story kể từ story thứ hai của epic | **Ice** | F2 |
| **AI-7** | 🔴 **Chốt hình dạng cho lượt nghiệm thu tay — B10 nay có bằng chứng thứ hai.** 2026-08-25 Ice bấm hộp thoại thật, app treo, và lượt đo **bác một kết luận đã ghi vào spec**: bản đầu thấy *"chính plugin cũng gọi `blocking_pick_file`"* rồi kết luận an toàn, **bỏ sót rằng lệnh của plugin là `async fn`**. Bằng chứng đúng, kết luận sai. 669 ca `cargo test` không nói một chữ về vế đó vì `cargo test` **không dựng cửa sổ** | **Ice** | F3, B10 |
| **AI-8** | ⚠️ **Mở bộ e2e sang bề mặt ĐÁNH DẤU.** `grep` bề mặt đó trong `e2e/` = **0**; 2/13 spec chạm Glossary. Đây là nửa người dùng NHÌN THẤY của FR50, và nó cũng là chỗ duy nhất bắt được lỗi lệch offset mà F15 mô tả. Cùng lượt: cân nhắc đưa job e2e ra khỏi *chỉ nhịp đêm* | **Ice** | F3, F15 |
| **AI-9** | ⚠️ **Cộng lại số NFR2 đường mở Chương sau Story 3.7.** Ba số hiện có (214 ms · 351–436 ms · 169–218 ms) đều đo TRƯỚC khi `suggest_han_viet_batch` vào cùng đường. §Ask First của chính story đòi dừng-và-trình-số | **Ice** | F16, B1 |
| **AI-10** | ⚠️ **Quyết chỗ đứng cho 398 dòng điều phối quét Glossary trong `commands/project.rs:288-685`** (25,8 % tệp tự khai là *"bề mặt IPC tạo một Tác phẩm"*). Hoặc dời xuống `core/glossary/scan.rs`, hoặc **viết ra lý do** — đối chứng là `core/glossary/store.rs`, cũng to nhưng có doc-comment tự bảo vệ hình dạng | **Ice** | F5 |
| **AI-11** | ⚠️ **Rút `focusableWithin` + `trapTab` thành một chỗ dùng chung.** Bảy bản chép nguyên văn tới từng ký tự, và đây là bề mặt **a11y** — bảy bản nghĩa là bảy chỗ để một bản vá bỏ sót | **Dev** | F6 |
| **AI-12** | ⚠️ **Gộp guard làm mới dấu Glossary.** Ba bản, và bản ở `src/main.ts:530-533` **không gọi hàm nào** — đó là bản sẽ lệch trước | **Dev** | F6 |
| **AI-13** | 📌 **Sửa `src/panels/glossaryMarksMap.ts:17`**: `core/segment/import.rs` → `core/segment/split.rs`. Một dòng, nhưng đoạn đó chở đúng ràng buộc dễ bị nới nhất | **Dev** | F17 |
| **AI-14** | 📌 **Tách tiêu đề sổ nợ**: 22/28 mục dưới `## Deferred from: 3-10b-…` thuộc vòng rà cụm A–F. Mỗi mục có `source_spec` đúng nên không mất dấu — chỉ tiêu đề sai. Sửa tại chỗ kèm 🔵 và ngày | **Dev** | F12 |
| **AI-15** | 📌 **Ghi một cạnh chưa ai canh vào sổ nợ**: `core/glossary/store.rs:1219 → core::segment::split::LANG_CHINESE`. Không tệp `*_boundary.rs` nào canh chiều đó, và `core/glossary/exchange.rs:61-62` làm **ngược lại** (chép hằng thay vì `use`) — hai chính sách trong cùng một module, không nơi nào nói cái nào đúng | **Dev** | F7 |

---

## 7. Phán quyết nghiệm thu

### **accepted-with-open-items**

**Tiêu chí: ĐÃ KHAI** *(`epics.md:2780–3316` — 12 story, AC dạng Given/When/Then)*, không phải
tiêu chí suy ra từ diff.

**Vì sao KHÔNG phải `rejected`:**

- `pending_stories` **rỗng** — 12/12 story `done`, `detect-epic --epic 3` xác nhận. Luật cứng
  *"một story chưa xong ⇒ máy phán rejected"* không kích hoạt.
- Rà trọn 12 story theo bốn ô: **ô "yêu cầu bị âm thầm bỏ" RỖNG**. Mọi chỗ "thiếu" đều đã được
  phân loại là *"năng lực chưa dựng ≠ lệch spec"* và ghi nợ **có chủ**.
- Bốn trụ định vị được nghiệm thu bằng **cấu trúc** chứ không bằng kỷ luật: AD-20/FR55 ·
  AD-36 · cạnh `glossary/→dict/` *(có cả phép tự kiểm bằng mutation)* · `capabilities` giữ
  đúng ba quyền.
- Trạng thái cây đo lại hôm nay: **13/13 cổng · 567/567 vitest · 723 ca Rust xanh, 0 đỏ.**
- **0 mục lệch khuôn trụ được** qua 17 luật của `AGENTS.md` — sáu nghi vấn đều bị bác bằng một
  khuôn đúng đối chứng.

**Vì sao KHÔNG phải `accepted` — bốn mục còn mở, cả bốn có tên:**

1. **F14** — một quyết định sản phẩm **chưa ai ra** đang nằm trong mã sản phẩm (`TakeTheirs`
   giữ `term_origin`), và không phép kiểm nào quan sát nó.
2. **F13** — **28 mục nợ** giao chủ cho story đã `done`, trong đó có một đường **mất dữ liệu
   người dùng vĩnh viễn** mà vị từ giải nó chưa bao giờ được dựng.
3. **F1** — **sáu sàn quần thể** đã trôi dưới dải mà một luật Ice ký buộc phải giữ; theo cấu
   tạo thì không cổng nào đỏ được vì chuyện đó.
4. **F9 + F3** — ba AC đóng mà **không ai canh**, và **năm** AC *"làm được hoàn toàn bằng bàn
   phím"* đóng bằng ngữ nghĩa HTML với **0/13** spec e2e chạm bề mặt đánh dấu.

🔴 **Không mục nào trong bốn mục trên bác được thứ Epic 3 đã giao.** Cả bốn là *"đã dựng, chưa
nghiệm thu trọn"* hoặc *"đã dựng, một quyết định còn treo"* — không phải *"chưa dựng"*. Đó
đúng là nghĩa của **accepted-with-open-items**.

⚠️ **Ranh giới của phán quyết này, ghi ra thay vì để người sau tự phát hiện:** nó dựa trên
**test và mã**, không dựa trên một lượt dùng thật (§4). Một epic mà nửa giá trị là thứ người
dùng **NHÌN THẤY** — dấu thuật ngữ trên lưới — mà chưa ai nhìn, thì phán quyết này **không**
nói được rằng nó đẹp hay đúng chỗ. Nó chỉ nói: mã làm đúng điều AC khai, ở tầng đo được.

🔴 **Ice là người chốt.** Phán quyết máy ở đây là một đề nghị; một quyết định của Ice đè lên nó.

---

## 8. Câu hỏi còn mở

Bốn câu, và mỗi câu **đổi việc phải làm** tuỳ câu trả lời — không phải câu hỏi tu từ.

1. 🔴 **`TakeTheirs` có đặt lại `term_origin` không?**
   - *Có* ⇒ mục nhập-đè khai `file_import`; màn lọc-theo-xuất-xứ (AC 3.9) và `RagInjector`
     (Epic 4) đọc đúng nguồn thật; nhưng người dùng **mất dấu vết** rằng chính họ từng gõ mục đó.
   - *Không* ⇒ giữ nguyên hôm nay; nhãn nói *"tôi gõ"* cho một chữ đến từ tệp.
   ⇒ Dù chọn gì, nó phải thành **một ca test** — hôm nay không ca nào nhìn trường đó sau
   `TakeTheirs`.

2. 🔴 **Số hiệu `AD` kế tiếp cho mô hình hoàn tác là bao nhiêu, và ai sửa mục B6?**
   Câu này chặn: chừng nào B6 còn viết `AD-48`, mọi người đọc sau sẽ tick nó xong bằng một
   `AD` nói về hộp thoại chọn tệp.

3. ⚠️ **`in-progress` có được phép không có hạn không?** Sáu khoá đã đậu ở đó qua ba epic, và
   với `2-3` thì tiền đề chặn đã hết đúng **tám ngày** trước. Story 2.13 đã giải đúng lớp vấn
   đề này cho sổ nợ bằng cách thêm một trạng thái nói thật (*"KHÔNG LÀM, và đây là lý do"*).
   Sprint status có cần thứ tương đương không?

4. ⚠️ **Lượt rà ranh giới đứng ở đâu trong nhịp?** Số đã có: **55 phát hiện · +8.741 dòng ·
   18,1 % epic**, tiêu sau khi mọi story đã `done`. Câu hỏi không phải *"có đáng không"* — nó
   đáng. Câu hỏi là **sớm hơn thì rẻ hơn bao nhiêu**, và đó là thứ Epic 5 đo được nếu đổi nhịp.

### Thứ lượt rà này KHÔNG trả lời được

- **Bài học quy trình từ bản ghi phiên** — kho **không có session log** nào. Mọi bài học ở §3
  rút từ tệp story, thông điệp commit và sổ nợ. Chỗ nào cần biết *"phiên đó đã thử gì rồi bỏ"*,
  lượt này **không nói được**.
- **Vế thị giác và vế hiệu năng thật** — xem §4.
- **Nửa Windows** — CI có chạy `windows-2025` cho job `check`, nhưng **0** lượt e2e, và hộp
  thoại chọn tệp đi qua một cài đặt hệ điều hành khác hẳn.

---

## 9. Đối chiếu lại 2026-12-23

Cây đo: `e796078b`. Lượt này không làm lại §1–§3. Nó kiểm từng action item và phát hiện của
2026-08-26 trên mã hôm nay, rồi đo lại phán quyết theo `Done when` của `epic-glossary.md`.

### 9.1 Trạng thái epic

- 18/18 ticket `done` (12 story, 6 bug cụm A–F); không ticket nào dừng ở `built`, `pending_tickets` rỗng.
- `tickets.py trace`: sạch, 18/18 ticket có plan. Epic không khai `INV` hay `OKR`, và trace trả `declared_ids` rỗng, nên nó không chứng minh độ phủ FR. Độ phủ FR lấy từ `covers` và §2.
- Thư mục chạy: chỉ có `evidence-fix-review-findings/` (Story 3.5, `done`), đã đọc.
- Dải diff của epic giữ nguyên như §1. Các commit chạm Glossary sau đó thuộc epic khác nên không rà lại ở đây.
- Không có session log. Bài học quy trình vẫn bị thu hẹp như §8 đã ghi.

### 9.2 Mười lăm action item của §6

| # | Hôm nay | Bằng chứng |
|---|---|---|
| AI-1 | ✅ Xong | Mô hình hoàn tác là AD-49 trong spine |
| AI-2 | ✅ Xong | Kiểm C của `scripts/check-debt-owner.mjs`; `check:debt-owner` xanh hôm nay |
| AI-3 | ✅ Xong | Ice đóng 2026-09-24. Mất kết quả quét nay cứu được bằng Quét lại (`rescan_open_work_glossary`, commit `cc1c6352`); phần còn lại là N2 |
| AI-4 | ✅ Xong | `scripts/lib/floor-judge.mjs` đỏ khi sàn dưới 80 %; Kiểm G của `check:gates` buộc mọi hằng `*_FLOOR` đi qua nó |
| AI-5 | Còn mở | Nhánh `TakeTheirs` vẫn chỉ ghi `translation`; không ca nào trong `glossary_exchange_contract.rs` đọc `term_origin` sau nhánh đó |
| AI-6 | Không thấy bằng chứng | Các epic sau có story rà ranh giới (11-8, 13-9, 14-10) nhưng đều ở cuối epic. Không thấy quyết định nào về nhịp sớm hơn |
| AI-7 | ✅ Xong | Ice chốt 2026-09-24: một lượt dùng thật cuối mỗi epic; đã vào `AGENTS.md` §Tests |
| AI-8 | Còn mở | `glossary-confirmed` và `glossary-pending` xuất hiện 0 lần trong `e2e/`. 21/97 spec có nhắc Glossary nhưng không spec nào nhìn dấu trên lưới |
| AI-9 | Không thấy bằng chứng | Không tìm được số đo mở Chương nào mới hơn ba số ở F16 |
| AI-10 | 🟡 Một nửa | Doc đầu `commands/project/mod.rs` nay có nêu lượt quét Glossary, nhưng không nói vì sao nó ở đó. Khối quét đã dài hơn, từ khoảng dòng 403 tới 1073, vì thêm Quét lại |
| AI-11 | Nặng hơn | `function trapTab` ở 25 tệp, so với 7 |
| AI-12 | Nặng hơn | Cùng điều kiện ở 5 chỗ, so với 3: `glossaryQuickAddState.ts:412`, `glossaryManageState.ts:530`, `main.ts:1024`, `main.ts:1031`, `editorPanelState.ts:115` |
| AI-13 | Còn mở | `glossaryMarksMap.ts:17` vẫn trỏ `import.rs`; hàm nằm ở `split.rs:428` |
| AI-14 | ✅ Hết đối tượng | Tiêu đề đó không còn trong `deferred-work.md` |
| AI-15 | Còn mở, đề nghị chấp nhận | Vẫn không cổng nào canh và sổ nợ không có mục. Nhưng doc của `match_lang_for_source_lang` (`core/glossary/store.rs`) đã nêu lý do cạnh đó tồn tại |

Trong các phát hiện không có action item riêng, F10 ✅ đã đóng: `editorPanelState.ts:112` làm mới dấu
khi bật hoặc tắt một nguồn từ điển, có ca test canh.

Action item của Epic 2 (§5) không được lần lại ở đây; chúng thuộc retro của các epic sau.

### 9.3 Phát hiện mới

**N1. Đổi thứ tự nguồn từ điển không làm mới gợi ý Hán Việt trong dấu Glossary.** Từ AD-71, thứ tự
nguồn quyết định âm Hán Việt, và `suggest_han_viet_batch` nhận `order`. Nhưng `placeDictSource`
(`src/panels/dictSourcesState.ts:387`) chỉ gọi `refreshHanViet()`, còn watcher của dấu chỉ theo dõi
`dictSourcesDisabled`. Đo bằng một ca vitest tạm: sau khi đổi thứ tự, tab Hán Việt được đọc lại, còn
`glossaryMarksForChapter` đứng ở 2 lượt gọi; ca đối chứng bật/tắt nguồn vẫn xanh.
Hệ quả: dải chờ chốt giữ gợi ý theo thứ tự cũ, có thể khác tab Hán Việt, tới lần làm mới dấu kế tiếp.
Đây là cùng hình dạng với F10, lặp lại khi AD-71 thêm một đầu vào mới. **Sửa ngay.**

**N2. Bảng chờ nói "đã sạch" cả khi lượt quét chưa chạy xong.** Mở Tác phẩm khác giữa lúc quét thì
lượt cũ dừng mà không để lại dấu vết. `queueEmptyReasonFor` (`src/glossaryQueueState.ts:427`) trả
`all_reviewed` cho mọi danh sách rỗng, và không tệp nào trong `src/` nghe sự kiện
`aura://glossary-import-scan-completed`, nên `scan_failed` và `dictionary_inconclusive` cũng không tới
người dùng. Nút Quét lại cứu được dữ liệu nhưng câu trên màn hình không gợi ý bấm nó. Kết luận này từ
đọc mã, chưa tái hiện trong app. **Sửa ngay, mức vừa.**

**N3. Nhịp đêm e2e đã tắt mà `AGENTS.md` vẫn bảo đọc nó.** Commit `946d7e74` (2026-11-25) comment dòng
`schedule` và không ghi lý do; bảy lượt đêm liền trước đó đều đỏ. Lượt e2e gần nhất trên CI là lượt bấm
tay 2026-12-10 trên `779e9242`, xanh. Các bản 1.5.2 tới 1.5.5 phát hành sau đó không có lượt e2e nào
trên CI, trong đó 1.5.5 đổi phím xác nhận câu. Lượt chạy tại máy, nếu có, không để lại bằng chứng ở đây.
✅ Ice chốt 2026-12-23, xem §9.5 mục 3.

**Bài học chung.** Trong 15 mục, các mục có cổng hoặc có Ice chốt đều xong. Năm mục giao Dev mà không có
cổng (AI-11 tới AI-15) thì không mục nào được làm, và hai mục về chép mã đã nặng lên.

### 9.4 Nghiệm thu hành vi

| Đã chạy | Kết quả |
|---|---|
| 23 tệp vitest có tên Glossary | 467/467 xanh |
| 13 target Rust `glossary_*` | 338/338 xanh |
| `check:debt-owner` | Xanh |
| CI bấm tay 48473275541 (2026-12-10, `779e9242`) | e2e macOS, check macOS và check Windows đều xanh |

Lượt này không mở app và không chạy e2e tại máy. Dấu thuật ngữ trên lưới vẫn chưa có phép kiểm nào trên
WebKit thật. Không chạy trọn bộ test.

### 9.5 Action items còn hiệu lực

Danh sách này thay cho §6. 🔵 2026-12-23: cả chín mục đã đóng.

| # | Việc | Chủ | Nguồn |
|---|---|---|---|
| 1 | ✅ 2026-12-23: dấu đọc lại sau mỗi lượt đổi thứ tự hoặc bật/tắt nguồn đã ghi xuống đĩa (`dictSourcesRevision`). Bản cũ đọc lại lúc bật/tắt trước khi ghi xong, nên có thể nhận tập nguồn cũ | Amelia | N1 |
| 2 | ✅ 2026-12-23: bảng trống sau một lượt quét dở hoặc lỗi nói rõ điều đó và chỉ tới Quét lại. Nhớ cả sau khi thoát app, theo từng Chương, ở bảng `glossary_scan_pending` (bước di trú 47) | Amelia | N2 |
| 3 | ✅ Ice chốt 2026-12-23: e2e chạy khi Ice cần hoặc khi agent đề xuất, không có nhịp đêm. Đã sửa `AGENTS.md` và `e2e/AGENTS.md` | Ice | N3 |
| 4 | ✅ Ice chốt 2026-12-23: không đặt lại `term_origin`, giữ hành vi hiện tại | Ice | AI-5 |
| 5 | ✅ 2026-12-23: `e2e/specs/glossary-mark-offset.e2e.mjs` xanh trên máy Ice; bỏ phép đếm ký tự nối thì dấu lệch một chữ ở câu hai, hai chữ ở câu ba và ca đỏ | Amelia | AI-8, F15 |
| 6 | ✅ 2026-12-23: 26 bản chép về `src/commands/focusTrap.ts`; `check:commands` chặn bản chép mới. `ReadingMode.vue::trapOverlayTab` là miễn trừ có tên vì hành vi khác | Amelia | AI-11 |
| 7 | ✅ 2026-12-23: năm bản về `settledOpenChapter()` ở `src/panels/openChapterMarks.ts`; tên tệp đã sửa | Amelia | AI-12, AI-13 |
| 8 | ✅ 2026-12-23: đã đo phần Rust, số ở bảng dưới. Chưa đo khung hình trong webview | Amelia | AI-9 |
| 9 | ✅ 2026-12-23: khối quét chuyển sang `commands/project/glossary_scan.rs`, đường dẫn công khai giữ nguyên | Amelia | AI-10 |

Số của mục 8: bản `bench-release`, i9-9980HK, 3 tiến trình, 50.595 ký tự / 1.946 câu dựng từ từ hai chữ
của VietPhrase, 5.000 mục Glossary, 4 lớp từ điển (`tests/glossary_measure_open_chapter.rs`). Mỗi ô là
trung vị thấp nhất và cao nhất của ba tiến trình, 15 lượt mỗi trung vị.

| Quần thể | Mọi mục đã chốt | Nửa chờ chốt | Mọi mục chờ chốt |
|---|---|---|---|
| 824 dấu trong Chương | 502–572 ms | 519–569 ms | 529–585 ms |
| 14.285 dấu trong Chương | 621–714 ms | 768–784 ms | 798–882 ms |

- Lượt khớp đầu tiên của tiến trình, gồm nạp Jieba: 1.195–2.183 ms. Đọc segment: 4 ms.
- Gợi ý Hán Việt (thứ AI-9 hỏi) thêm 13–27 ms ở Chương 824 dấu, 169–178 ms ở Chương 14.285 dấu.
- Lượt khớp chạy ngoài luồng giao diện, nên người dùng thấy dấu hiện trễ chứ không thấy khựng ở bước này.
- ⚠️ Lượt khớp trơn cao hơn số cũ 169–218 ms (2026-08-21). Văn bản và mục Glossary của lượt cũ không còn
  để chạy lại, và từ đó có thêm gấp phồn/giản (AD-63), nên chưa kết luận được phần nào là chậm đi thật.

✅ Ice đồng ý đóng 2026-12-23: AI-14 (hết đối tượng), AI-15 (chấp nhận, lý do đã có trong mã) và AI-6
(các epic sau đã có story rà ranh giới riêng).

### 9.6 Decision records

Không quyết định nào qua phép thử. Các quyết định khó đảo của epic đã nằm trong spine: AD-20, AD-36,
AD-48, và AD-54 cho lượt gỡ chốt về sau. Quyết định `TakeTheirs` chỉ ghi `translation` thì dễ đảo và đã
có lý do ngay tại mã.

### 9.7 Phán quyết

**accepted-with-open-items**, theo tiêu chí đã khai (`Done when`). Ice ký 2026-12-23.

| `Done when` | Kết quả |
|---|---|
| 1. Không đường nào tự ghi vào Glossary | Đạt: `glossary_boundary` 13/13 |
| 2. Tầng Tác phẩm đè Global, mục chờ chốt không được chèn | Đạt: `glossary_contract` 85/85 |
| 3. Quét, xếp theo tần suất, duyệt một phím, gợi ý Hán Việt | Đạt; còn N1 và N2 |
| 4. Thêm nhanh từ mọi panel, dấu hiện trên lưới | Đạt ở tầng test; phần nhìn thấy của dấu chưa kiểm trên WebKit |
| 5. Xuất rồi nhập lại cho đúng tập mục | Đạt: `glossary_exchange_contract` 61/61; nhãn xuất xứ giữ nguyên theo Ice chốt |

Không mục mở nào làm trượt một tiêu chí.

### 9.8 Câu hỏi còn mở

Không còn. Ice đã trả lời cả bốn câu ngày 2026-12-23: ký phán quyết và đóng epic; giữ `term_origin` khi
lấy bản của tệp; e2e chạy theo yêu cầu; đóng AI-6, AI-14 và AI-15.
