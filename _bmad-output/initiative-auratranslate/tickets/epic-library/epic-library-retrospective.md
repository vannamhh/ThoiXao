---
epic: epic-library
date: 2026-09-03
verdict: accepted-with-open-items
criteria: declared
headless: false
---

🔵 **Phán quyết của người (Ice, 2026-12-24): accepted-with-open-items**, thay phán quyết `rejected` ngày 2026-09-03 ghi trong phần dưới. Ice xác nhận đã dùng thật trong app; mọi story của epic đã `done`. Các tiêu chí không được đo lại trong lượt này.

# Retrospective — Epic 5: Library (kho tác phẩm, tìm kiếm, và đọc lại thành quả)

Câu hỏi Ice đặt ra khi mở lượt này — *"tại sao mất hết từ điển tra cứu"* — đã được đo và trả
lời ở §Behavior verification. Nó **không** phải hồi quy của Epic 5. Nhưng chính lượt chạy đo
nó đã phơi ra ba thứ khác thuộc về Epic 5, và một trong ba thứ ấy làm số đo NFR của Story 5.14
mất phần lớn ý nghĩa.

---

## Epic summary

| Mục | Giá trị |
|---|---|
| Dải diff | `95b54e3^..ff90e2a` (tức `7d1165f..ff90e2a`) |
| Số commit | 25 · 0 merge |
| Tệp chạm | 129 · +44.715 / −2.139 dòng (net +42.576) |
| Story `done` | 13/14 |
| Story CHƯA xong | `5-6-lưới-tác-phẩm-lọc-và-sắp-xếp` — sprint-status ghi `in-progress`, tệp story ghi `status: blocked` |

Ice đã xem danh sách chưa xong và chọn chạy retro với 5.6 ghi là mục còn treo (câu hỏi cổng,
2026-09-03).

### Story 5.6 dừng ở đâu, và vì sao

`5-6-…md` §Auto Run Result: dừng ở **step-03 Matrix Test Audit** sau khi mọi lệnh §Verification
đã xanh. Chỗ chặn là **mâu thuẫn trong chính spec**: hàng ma trận *"`updated_at` chưa dựng lại"*
đòi lưới *"ghi rõ đó là mốc tạo"*, mà dấu hiệu duy nhất phân biệt được là bump
`META_SCHEMA_VERSION` 3→4 — điều §Never của cùng spec cấm tường minh. Agent trình hai đường
gỡ (A) hạ vế thứ hai / (B) bump phiên bản, và **không tự sửa hàng ma trận cho khớp mã** —
đúng giao thức. Chờ Ice.

⚠️ Một chỗ lệch cần biết: tệp story viết *"Mã đã dựng nằm nguyên trên đĩa, chưa commit"*, nhưng
mã ấy **đã ở master** — commit `6b2cb24` (2026-08-29) mang cả `commands/library.rs` +73,
`indexer.rs` +207, `meta.rs` +45, `libraryWorks.test.ts` +912 và spec e2e `story-5-6-library-grid`.
Câu trong tệp story đã hết đúng.

### Kho bằng chứng đã đọc

| Nguồn | Có | Ghi chú |
|---|---|---|
| Đặc tả epic | Có | `epics.md:915-941` (tóm tắt) + `:3883` (thân) — **có tiêu chí khai báo** |
| 14 tệp story | 13/14 | Không có tệp `5-13-…md` và `5-14-…md` rời; thay bằng `spec-5-13-…md`, `spec-5-14-…md` và thư mục `5-14-ban-do/` |
| Diff + commit | Có | `git_evidence.py`, dải trên |
| Sprint status | Có | `sprint-status.yaml` |
| Retro trước | Có | `epic-3-retro-2026-08-26.md` + 15 mục `action_items` id `epic-3-retro-item-*` |
| Nhật ký phiên | **Không** | Không tệp nhật ký nào cho các story Epic 5 ⇒ phần "bài học quy trình" dưới đây rút từ commit, tệp story và CI, **không** từ nhật ký phiên |
| CI thật | Có | 7 lượt `schedule` (job `e2e`) + các lượt `push` (job `check`), đọc qua `gh run` |
| Ứng dụng chạy thật | Có | Nhị phân debug + `.app` release của bàn đo 5.14 |

### Phạm vi bị thu hẹp, ghi ra thay vì giấu

- **Quy nạp commit theo story tự động hỏng.** `git_evidence.py --stories 5-1,…,5-14` chỉ khớp
  **1/25** commit, vì kho viết `story-5.9` (dấu chấm) còn id là `5-9` (dấu gạch). Bảng quy nạp
  dưới đây làm **bằng tay** từ tiêu đề commit.
- **Không chạy `bmad-review` trên toàn dải.** Thay bằng một lượt rà có mục tiêu vào **các chỗ
  nối giữa story** (5.2/5.3 ↔ 5.9, 5.8 ↔ 5.9, 5.9 ↔ 5.14, segment ↔ chỉ mục) cộng đối chiếu
  spec. Các lớp rà tổng quát (adversarial, edge-case) **chưa chạy** trên dải này.
- **Chưa đo Windows.** Mọi số ở đây đo trên macOS 15.7.9 của Ice và trên runner `macos-26`.

---

## Behavior verification

Đã chạy sản phẩm thật, không chỉ đọc mã.

### Lượt chạy 1 — nhị phân debug, đọc stderr

```
$ AURA_SCOPE_SELFTEST=1 ./src-tauri/target/debug/auratranslate
dict[layers] 0 layer(s) loaded from /Users/hoangnam/.../src-tauri/target/debug/dict
library[index:startup] 35 Tac pham bi bo qua phan van ban khi thu hoach -- vd. work_id=06f3136a-… (… no such table: segment)
```

Hai dòng đó là hai phát hiện hạng cao nhất của lượt này. Chi tiết ở F1 và F2.

### Lượt chạy 2 — đối chiếu kho dẫn xuất với đĩa

```
library_work        = 47
library_segment     = 90 hàng, thuộc 12 work_id
⇒ 35/47 Tác phẩm (74,5%) không có một dòng văn bản nào trong chỉ mục tìm kiếm
```

Tương quan với `PRAGMA user_version` của từng `project.db` (đo 47/47):

| `user_version` | Số Tác phẩm | Kết quả thu hoạch |
|---:|---:|---|
| 3 | 21 | bỏ qua — `no such table: segment` |
| 5 | 1 | bỏ qua — `no such column: is_omitted` |
| 6 | 10 | bỏ qua — `no such column: is_omitted` |
| 7 | 3 | bỏ qua — `no such column: is_omitted` |
| 11 · 12 · 13 · 15 · 17 · 18 | 12 | thu hoạch được |

Ranh giới sạch, không nhiễu: **v ≤ 7 trượt, v ≥ 11 xanh**, đích của `PROJECT_MIGRATIONS` là **18**.

### Lượt chạy 3 — bộ e2e trong CI (`gh run`)

7 lượt `schedule` liên tiếp kể từ khi Epic 5 bắt đầu, **đỏ cả 7**. Chi tiết ở F4.

### Lượt chạy 4 — một spec Epic 5 chạy lẻ trên máy Ice

`npm run test:e2e -- --spec e2e/specs/story-5-4-lifecycle.e2e.mjs` ⇒ **1 passed, 2 passing
(2m 1.2s)**. Đúng hai ca đang đỏ trên runner. Giới hạn của phép đo này ghi ở F4 — nó đổi hai
biến cùng lúc nên **không** phân xử được nguyên nhân.

### Chưa chạy

Chưa chạy **trọn bộ 24 spec một lượt** trên máy Ice — đó là phép đo còn thiếu để tách nguyên
nhân của F4, và nó là bước đầu của AI-5.

Chưa lái giao diện để tái lập tay cảnh *"dịch xong rồi tìm ngay"* (F3). Kết luận F3 dựa trên
đường mã cộng chính phép đo của Story 5.9, ghi rõ ở đó.

---

## Findings

Sáu phát hiện. Mỗi mục có nguồn trỏ được và một phán quyết.

### F1 — Ứng dụng không thấy một tệp từ điển nào, và chưa từng thấy

**Phán quyết: không phải hồi quy Epic 5. Là chỗ hở đứng từ đầu dự án, có chủ (Story 10.1).**

Câu trả lời cho câu hỏi Ice mở lượt này.

Đường tra cứu tìm từ điển ở `resource_dir()/dict` (`lib.rs:948-949`, `DICT_RESOURCE_DIR = "dict"`
ở `lib.rs:258`). Trên macOS trong cây dev, `resource_dir()` phân giải về **thư mục output của
cargo** (`tauri-utils-2.9.3/src/platform.rs:284-302` — kiểm `parts[len-2] == "target"` cộng
`.cargo-lock`), tức `src-tauri/target/debug`. Thư mục ấy được Tauri đổ đầy từ
`tauri.conf.json::bundle.resources`, và khối đó khai **đúng hai thứ**:

```
"resources/fonts/*.otf|ttf|txt": "fonts/",
"resources/license/*.txt":       "license/"
```

Không có `resources/dict/`. Đo trên đĩa: `src-tauri/target/debug/` có `fonts/` và `license/`,
**không** có `dict/`. Bốn tệp `.db` (tổng ~373 MB) nằm nguyên ở `src-tauri/resources/dict/`,
lược đồ v3 đúng, `dict_meta('layer')` đúng — chúng lành lặn, chỉ là ở sai chỗ so với chỗ ứng
dụng nhìn.

`git log -p --all -- src-tauri/tauri.conf.json` (4 commit, đọc hết): chuỗi `dict` chỉ từng xuất
hiện trong `assetProtocol.scope`, **chưa bao giờ** trong `bundle.resources` — và
`resources/dict/README.md` đã ghi đúng điều đó bằng chữ: *"Đóng gói vào `bundle.resources` (và
lưới nghiệm thu thay thế) là **Story 10.1**"*. `lib.rs:931-935` cũng nói y hệt.

⚠️ Điều tài liệu **chưa** nói ra, và là chỗ đáng ghi: hệ quả không chỉ là *"bản phát hành chưa
có từ điển"* mà là **máy dev cũng không có** — nên toàn bộ FR19/FR20/FR21 (Panel Lookup,
auto-lookup, bật tắt nguồn, ghi công) chưa từng được chạy tay trên dữ liệu thật qua đường của
sản phẩm. Bộ test Rust chạm được dữ liệu vì chúng đi `env!("CARGO_MANIFEST_DIR")/resources/dict`
(`dict_sources.rs:33`, `glossary_han_viet_suggestion_contract.rs:486`) — một đường **chỉ tồn tại
trong cây nguồn**.

*Disposition:* **defer** (chủ: Story 10.1, đã có chủ từ trước). Nhưng xem AI-1: món nợ này vừa
sinh ra một hệ quả mới mà Story 10.1 không biết — F5.

*Bài học ngược dòng:* một đường đọc tài nguyên có **hai** cách phân giải (test đi
`CARGO_MANIFEST_DIR`, sản phẩm đi `resource_dir()`) mà không cổng nào so hai đường ấy với nhau,
thì bộ test xanh không nói gì về việc sản phẩm có đọc được tài nguyên hay không.

### F2 — Tìm kiếm Library câm với 74,5% thư viện, và con số ấy được đếm rồi bỏ vào ngăn kéo

**Phán quyết: khuyết tật Epic 5 (Story 5.9). Fix now.**

`harvest_work_text` (`core/library/indexer.rs:1286-1300`) chặn **một chiều**:

```rust
let target = schema::target_version(PROJECT_MIGRATIONS);   // = 18
if found > target { return Err("… AD-30 cam doc sau vao mot luoc do chua biet"); }
```

Không có sàn dưới. Một `project.db` **cũ hơn** lọt qua phép kiểm rồi mới gãy ở câu SQL ngay bên
dưới (`:1307` đọc bảng `chapter`, `:1328-1332` đọc `segment.is_omitted`) bằng một lỗi SQLite thô.
Đo ở §Behavior verification: 35/47 Tác phẩm của Ice trượt đúng như thế.

🔴 Kho này **đã viết sẵn bài học ấy, ở đúng hình dạng ấy, cho đường từ điển** —
`core/dict/layer.rs:60-73`:

> *"CẢNH BÁO — phép kiểm dưới đây KHÔNG chặn tệp CŨ, chỉ chặn tệp MỚI. […] rồi mới gãy ở
> `DictLayer::attributions` bằng `no such column: lang`. […] Đường bịt thật là một **sàn phiên
> bản** ở đây."*

Đường từ điển đã cài sàn ấy (`MINIMUM_SCHEMA_VERSION`, Story 1.19). Story 5.9 dựng lại đúng cái
bẫy vừa được gỡ, ở một module khác, trong một kho đã chép sẵn cả chẩn đoán lẫn thuốc.

Ba vế hỏng, không phải một:

1. **Không có sàn phiên bản.** Lỗi ra dưới dạng chuỗi SQL thô, không phải một lý do có tên.
   Đường từ điển trả một **giá trị** (`SkipReason`, `layer.rs:104-120`, kèm lý lẽ AD-44 ④
   *"Rỗng im lặng bị cấm; rỗng có lý do thì không"*); đường Library trả `String`.
2. **Con số không đi tới đâu.** `RebuildOutcome::text_skipped` được đếm tử tế
   (`indexer.rs:1565-1571`) — và `grep -rn "text_skipped\|textSkipped" src/` cho **0**. Nó chỉ
   ra `eprintln!` (`indexer.rs:410`, `:1630`). Người dùng gõ một câu vào ô tìm kiếm, nhận
   *"không có kết quả"*, và không một pixel nào nói rằng ba phần tư thư viện chưa được đánh chỉ mục.
3. **Không cổng nào canh chiều cũ.** `library_index_contract.rs:2490` có
   `a_project_db_at_a_newer_schema_version_skips_only_its_own_text_and_the_rebuild_does_not_fail`
   — chiều MỚI. Chiều CŨ không có ca nào. Đáng chú ý: cùng tệp đó canh **cả hai chiều** cho
   `library-index.db` (`:260` newer, `:324` version 0, `:362` v4→6, `:443` v6→7) — người viết
   biết hình dạng đối xứng, và áp nó cho tệp chỉ mục nhưng không áp cho `project.db`.

⚠️ Mục này **đã bị nêu trong vòng rà của chính Story 5.9 rồi bị bác** — `5-9-…md:518`:

> *"`project.db` cũ hơn đích cho một lỗi SQL chung thay vì một lý do có tên"* — lỗi đó ĐÃ được
> bắt theo từng Tác phẩm và dồn vào `RebuildOutcome::text_skipped`, tức đã là một lượt bỏ qua có đếm.

Lý do bác đúng về mặt sự kiện (nó **có** được đếm) nhưng trả lời sai câu hỏi: mục nêu ra là
*"một lỗi SQL chung thay vì một lý do có tên"*, còn câu trả lời là *"nó có được đếm"*. Và
"được đếm" bị coi là đủ — trong khi con số ấy không có bề mặt nào đọc nó. Đây là chỗ đắt nhất
của cả epic: một mục rà **gọi đúng tên khuyết tật** bị đóng bằng một tiền đề hẹp hơn kết luận
nó đỡ.

*Disposition:* **fix now** — AI-2, AI-3.

*Bài học ngược dòng:* khi một mục rà bị bác, ghi lại **mệnh đề bị bác**, không chỉ phán quyết.
Ở đây mệnh đề bị bác lẽ ra là *"lỗi này có tên không?"* và câu trả lời *"nó được đếm"* không
chạm tới nó.

### F3 — Chỉ mục tìm kiếm chỉ tươi tới lần khởi động gần nhất

**Phán quyết: khuyết tật thật, nhưng hẹp hơn nó thoạt nhìn. Defer, có chủ.**

`library_segment` và ba chỉ mục FTS5 chỉ được nạp lại ở **ba** chỗ:

- khởi động (`lib.rs:1089`),
- nút *"Quét lại"* người dùng bấm (`LibraryMode.vue:346`),
- sau một lượt ghi vòng đời (`commands/lifecycle.rs:260`) — tạo Tác phẩm, tổ chức lại Chương,
  đổi trạng thái Chương.

`commands/segment.rs` **không** reindex: `grep -n "reindex" src-tauri/src/commands/segment.rs`
cho **0** — chính Story 5.9 đã chạy phép đo này (`5-9-…md:515`). Nên mọi lượt ghi bản dịch
thường (flush 2.3, xác nhận 2.5, gộp/tách 2.8/2.9, cắt câu 2.5c, khôi phục 2.6) đi vào
`project.db` mà không chạm chỉ mục.

`LibraryMode.vue:128-138` (`onActivated`) chỉ gọi `loadWorks` / `loadOpenWorkLifecycle` /
`loadChapters` — ba lượt **đọc** chỉ mục, không một lượt dựng lại. Nên quay về Library không
làm chỉ mục tươi lại.

⚠️ Mục này cũng đã bị nêu và bác ở `5-9-…md:515`, và lần này **lý do bác đúng cho câu hỏi nó
trả lời**: mục nêu là *"`rebuild` toàn thư viện chạy sau MỖI lượt sửa segment"* — một lo ngại
về **chi phí** — và phép đo `grep = 0` bác đúng lo ngại ấy. Nhưng cùng con số 0 đó là bằng
chứng cho vấn đề **ngược lại**, và vế ngược không ai hỏi.

Vì sao hẹp hơn thoạt nhìn: đánh dấu một Chương `done` **có** đi qua đường vòng đời, nên nó kéo
theo một lượt dựng lại. Cửa sổ nói dối thật là *"từ lần done/quét lại/khởi động gần nhất tới
bây giờ"* — đúng cảnh người dịch tìm một câu mình vừa gõ trong một Chương chưa xong.

*Disposition:* **defer** — AI-4. Không phải fix-now vì đường sửa (chỉ mục tăng dần, hoặc một
lượt dựng lại khi vào Library) là một quyết định thiết kế, không một bản vá; và Story 5.9
§Design Notes đã cân nhắc `index_one` rồi chọn hình dạng hiện tại có lý lẽ.

### F4 — Bộ e2e đỏ suốt cả Epic 5, và 13 story vẫn lên `done`

**Phán quyết: khuyết tật quy trình hạng cao nhất của epic. Fix now.**

Đọc CI thật (`gh run list --workflow=ci.yml --event=schedule`):

| Ngày | Kết luận | HEAD | Ghi chú |
|---|---|---|---|
| 2026-08-26 | **success** | `7d1165f` | commit ngay TRƯỚC Story 5.1 |
| 2026-08-28 | failure | `e11004f` | Story 5.3 |
| 2026-08-29 | failure ×2 | `6b2cb24` | Story 5.6 |
| 2026-08-30 | failure | `e36599e` | Story 5.11 |
| 2026-08-31 · 09-01 · 09-02 | failure ×3 | `af47030` | Story 5.13 |

Bảy đêm liên tiếp đỏ, bắt đầu đúng ở đêm đầu tiên sau khi mã Epic 5 vào. Trong cả bảy lượt,
job `check` **xanh trên cả hai nền tảng**; chỉ job `e2e (macos-26)` đỏ.

Lượt gần nhất (run `33679346901`, 2026-09-02):

```
Spec Files:  14 passed, 10 failed, 24 total (100% completed) in 00:12:36
```

Mười tệp đỏ là `#0-14` … `#0-23` — **mọi spec Epic 5 trừ `story-5-10-diacritic-modes`**:
5.11 · 5.12 · 5.13 · 5.3 · 5.4 · 5.5 · 5.6 · 5.7 · 5.8 · 5.9. Mười bốn spec cũ (Epic 1–3) xanh
trong cùng lượt.

Lỗi **không** đồng nhất, nên không phải một chỗ hỏng duy nhất của bàn đo:

```
#0-14 #0-15  Error: trang doc khong len cot doc sau 15s
#0-16        Error: Chế độ đọc không dựng segment sau 15 giây
#0-17        TypeError: Cannot read properties of undefined (reading 'getText')
#0-17        Error: ENOENT: … rename '…/e2e-rescan-probe-….atproj' -> '…/e2e-parking-lot/…'
#0-18 #0-19  Error: Can't call $ on element with selector ".import-form" because element wasn't found
#0-20        Error: khởi động xong mà khối "Tác phẩm" (Library) không có mặt sau 30 giây
#0-23        Error: không tìm thấy ô nhập tìm kiếm
```

⚠️ `e2e/AGENTS.md` cảnh báo đúng rằng *"Nhịp đêm ĐỎ không có nghĩa là sản phẩm hồi quy"*, và
lượt log này **có** đầy cảnh báo `Tauri core.invoke not available after 5s` — đúng chữ ký của
lỗi chập chờn đã có tên. Khớp một lỗi đã có tên chưa chứng minh được gì: cùng cảnh báo ấy
xuất hiện ở các spec **xanh** trong cùng lượt.

Nên tôi đã chạy một đối chứng thay vì suy đoán. Chạy **một** spec Epic 5 trên máy Ice, hôm nay:

```
$ npm run test:e2e -- --spec e2e/specs/story-5-4-lifecycle.e2e.mjs
[webkit 605.1.15 macos #0-0]    ✓ ghi đè thủ công hiện dấu phân biệt …
[webkit 605.1.15 macos #0-0]    ✓ một bộ lọc trạng thái lọc RIÊNG RẼ …
Spec Files:  1 passed, 1 total (100% completed) in 00:02:03
```

**Đúng hai ca ấy XANH ở đây, và ĐỎ trên runner** với `Can't call $ on element with selector
".import-form"`. Và `.import-form` **có tồn tại** trong nguồn, luôn hiện (`LibraryMode.vue:1168`,
không `v-if` bao ngoài).

🔴 Nhưng phép đo này **không** phân xử được câu hỏi, và phải nói ra thay vì để nó nghe như một
lời bác. Nó đổi **hai** biến cùng lúc: ① lượt lẻ so với lượt đầy đủ 24 spec trong một phiên,
② macOS 15.7.9 của Ice so với `macos-26` của runner. Vế ① đúng là cái bẫy mà chính kho đã đặt
tên — `e2e/wdio.conf.mjs` §Giới hạn: *"một bộ e2e cho kết quả khác nhau giữa lượt đầy đủ và
lượt lẻ là một bộ KHÔNG dùng được"*, và retro Epic 1 đã ghi đúng hình dạng ấy một lần rồi.

Vậy điều phép đo này **cho phép** kết luận: lớp "hồi quy sản phẩm thuần tuý" yếu đi rõ rệt —
mã của Story 5.4 chạy đúng trong WKWebView thật. Điều nó **không** cho phép kết luận: rằng CI
đỏ là chuyện của runner. Muốn phân xử phải chạy **trọn bộ 24 spec một lượt** trên máy Ice; đó
là bước đầu của AI-5, không phải việc của retro này.

Điều retro này khẳng định được, và là phát hiện: **13 story lên `done` (hai trong số đó có chữ
ký của Ice ở `b4baa1f`, `2b837fe`) trong một cửa sổ mà cổng duy nhất chạm được hành vi webview
thật chưa xanh một lần nào** — và không tệp story nào, không dòng `deferred-work.md` nào ghi
lại điều đó. `check` xanh, `pre-push` xanh, và cả hai đều không phủ đường này.

Có một vế đối trọng phải ghi cho công bằng: Epic 5 là epic **thêm nhiều e2e nhất** của dự án —
10 spec mới, đưa bộ từ 14 lên 24. Ý định đúng; thứ thiếu là một lượt đọc CI sau khi push.

*Disposition:* **fix now** — AI-5.

*Bài học ngược dòng:* đây là lần thứ ba cùng một lớp lỗi. Retro Epic 1 §B7 ghi *"Epic 2 khép
lại với 0 bằng chứng Windows"*; retro Epic 3 AI-8 ghi *"grep e2e cho Glossary = 0"*; nay là
*"e2e đỏ 7 đêm, 13 story vẫn done"*. Ba lần, một cơ chế: **trạng thái `done` được quyết bằng
những cổng chạy lúc push, còn cổng chạy ngoài lúc push thì không ai đọc.**

### F5 — Số đo NFR4/NFR5 của Story 5.14 đo trên một ứng dụng không có từ điển

**Phán quyết: khuyết tật Epic 5, hệ quả của F1. Fix now (ghi lại giới hạn), đo lại ở Story 6.18.**

`5-14-ban-do/build.sh` dựng ứng dụng đo bằng `npx tauri build --bundles app` ra
`src-tauri/target/release/bundle/macos/AuraTranslate.app`. Đọc `.app` ấy trên đĩa (dựng
2026-09-02 22:54, khớp `environment.txt`):

```
AuraTranslate.app/Contents/Resources/
├── fonts/
├── license/
└── icon.icns
```

Không có `dict/`. Nên ứng dụng dùng để đo NFR4 và NFR5 khởi động với **0 lớp từ điển**.

Điều đó bỏ mất đúng thứ đắt nhất của đường khởi động. `lib.rs:917-928` nói bằng chữ vì sao
`open_dict_layers` nằm ở `setup()`: mở một lớp là **mở một pool kết nối SQLite**, và làm việc
đó lúc tra cứu đầu tiên sẽ vỡ ngân sách NFR1. Bản phát hành thật sẽ mở bốn tệp tổng ~373 MB
(`dict-core.db` một mình 195 MB) ngay trong `setup()` — trước khi cửa sổ lên.

Hệ quả trên hai con số đã ghi ở `REPORT.md`:

| NFR | Ngưỡng | Số đã ghi | Phán quyết đã ghi |
|---|---:|---:|---|
| NFR4 khởi động | < 3.000 ms | cold median 2.581 ms, max 4.365 ms | vượt ngưỡng (sơ bộ) |
| NFR5 bộ nhớ | < 300 MB | phys_footprint lớn nhất 894,6 MB | vượt ngưỡng (sơ bộ) |

Cả hai **đã** vượt ngưỡng, và cả hai sẽ **tệ hơn nữa** khi bốn lớp từ điển có mặt. Nghĩa là
phán quyết "vượt ngưỡng" đứng vững — nhưng khoảng vượt thì chưa ai biết, và một lượt tối ưu
dựa trên các số này sẽ nhắm sai chỗ.

⚠️ `REPORT.md` khai đúng **một** giới hạn (*"fixture tổng hợp, chưa phải thư viện 5.000 Chương
tạo qua FR14, nên mọi phán quyết đều sơ bộ"*) và `environment.txt` ghi 22 trường môi trường
kể cả `release_app_sha256`, `webkit`, `load_before/after` — nhưng **không** trường nào ghi số
lớp từ điển đã nạp. Bàn đo cẩn thận tới mức ấy mà bỏ sót đúng biến này thì đó không phải cẩu
thả; đó là F1 nằm ở một chỗ không ai nghĩ tới nó.

*Disposition:* **fix now** (ghi giới hạn vào `REPORT.md` và `environment.txt`) — AI-6.

### F6 — Năm commit của Epic 5 nằm ngoài quy ước tiêu đề của chính kho

**Phán quyết: khuyết tật quy trình, nhẹ. Fix now cho phần chuyển tiếp.**

20/25 commit theo khuôn `feat(story-N.M): …`. Năm commit còn lại không nêu story nào:

| Commit | Tiêu đề | Story thật |
|---|---|---|
| `95b54e3` | *Refactor error handling for work-related operations* | **5.1** — thêm `5-1-…md`, `epic-5-context.md`, `naming_boundary.rs` +1.020 |
| `6b2cb24` | *feat(libraryWorks): enhance filtering and sorting capabilities* | **5.6** |
| `af47030` | *feat(reading): marker giữ neo sống qua các lượt tổ chức lại* | **5.13** |
| `a27e58f` | *feat: add benchmarking feature for Story 5.14 …* | **5.14** |
| `ff90e2a` | *feat: update status of Story 5.14 …* | **5.14** |

`95b54e3` là ca nặng nhất: thân commit mô tả một lượt đổi mã lỗi
(`project.no_work_open` → `work.none_open`) trong khi diff mang **toàn bộ** Story 5.1 cộng một
cổng ranh giới 1.020 dòng. Một người đọc `git log` không có cách nào tìm ra Story 5.1 đã hạ
cánh ở đâu.

Hệ quả đo được ngay trong lượt retro này: `git_evidence.py --stories 5-1,…` khớp **1/25**
commit. Bốn story (5.1 · 5.6 · 5.13 · 5.14) không có commit nào quy nạp được bằng máy.

*Disposition:* **fix now** — AI-7 (một dòng ánh xạ trong tài liệu; không viết lại lịch sử).

---

## Điều Epic 5 làm đúng, ghi ra vì nó cũng là bằng chứng

- **Bộ e2e tăng gần gấp đôi.** 14 → 24 spec; 10 spec mới, mỗi story chính một spec. Không epic
  nào trước đó làm điều này.
- **Nhiều mệnh đề cũ được ĐO LẠI rồi khai tử tường minh**, thay vì được thừa kế. Ví dụ khối
  🔵 của Story 5.8 trong `src-tauri/AGENTS.md` lật chính phép đo của Story 5.5 (*"`INSERT INTO
  chapter` chỉ có một chỗ"*) và giải thích vì sao kết luận vẫn đứng — đó là hình dạng đúng của
  một lượt sửa tài liệu.
- **Story 5.6 dừng đúng chỗ.** Gặp một mâu thuẫn giữa hàng ma trận và §Never, agent trình hai
  đường gỡ và **không** sửa kỳ vọng cho khớp mã. Đó là hành vi mong muốn, không phải một lượt
  chạy hỏng.
- **Bàn đo 5.14 là một bàn đo thật**, có hàng rào cây sản phẩm, có `trap` dọn HOME nháp, có
  đối chứng RSS cho `phys_footprint`, có tiêu chí từ chối mẫu. Chỗ hở của nó (F5) đến từ bên
  ngoài chính nó.

---

## Previous-retro follow-through — retro Epic 3 (2026-08-26)

15 mục `action_items` id `epic-3-retro-item-35…49`, **cả 15 vẫn `open`**. Đã kiểm bằng nguồn
bốn mục rẻ nhất; không mục nào có bằng chứng đã hạ cánh.

| id | Mục | Bằng chứng đã kiểm | Trạng thái đề xuất |
|---|---|---|---|
| `epic-3-retro-item-36-ai-2-cap-cho-so-no-mot-cong-canh-chu-con` | Cổng `check:debt-owner` đối chiếu chủ với sprint-status | `grep -n "sprint-status" scripts/check-debt-owner.mjs` = 0 | không đổi |
| `epic-3-retro-item-45-ai-11-rut-focusablewithin-traptab-thanh` | Rút `focusableWithin`+`trapTab` về một chỗ | vẫn 8 tệp `src/` khai lại | không đổi |
| `epic-3-retro-item-46-ai-12-gop-guard-lam-moi-dau-glossary-ba` | Gộp 3 bản guard làm mới dấu Glossary | nay **5** bản (`grep -c "chapterId !== chapter.chapter_id" src/`) — tăng, không giảm | không đổi |
| `epic-3-retro-item-47-ai-13-sua-src-panels-glossarymarksmap-ts` | Sửa chú thích trỏ sai tệp | `src/panels/glossaryMarksMap.ts:17` vẫn trỏ `core/segment/import.rs::push_segment` | không đổi |

Mười một mục còn lại: **không tìm thấy bằng chứng** — chưa kiểm từng mục, không phải đã kiểm
và thấy chưa làm.

⚠️ Không đề xuất một chuyển trạng thái nào cho lượt này. `--set-action-status` **không** được
gọi.

Đây là phát hiện quy trình thứ hai của epic, và nó khớp F4: một retro sinh ra 15 mục có chủ,
epic kế tiếp chạy trọn 14 story, và **0** mục được chạm. Retro Epic 1 → Epic 2 đã có đúng
hình dạng ấy (mục B7, B8).

---

## Action items

Đề xuất, chưa thi hành. Ice quyết mục nào chạy.

| # | Mục | Chủ | Loại |
|---|---|---|---|
| AI-1 | **Cấp cho Story 10.1 một điều kiện khởi hành mới:** đóng gói `resources/dict/` phải kèm một cổng khẳng định *"số lớp nạp được > 0 trên bản dựng đóng gói"*, và một đường để **máy dev** cũng thấy từ điển (chép vào `target/{debug,release}/dict`, hoặc một biến môi trường trỏ thư mục — cùng khuôn hai lớp AD-45 mà `AURATRANSLATE_E2E_DATA_DIR` đã dựng). Không có vế thứ hai thì F1 còn nguyên tới ngày phát hành. | Ice → Story 10.1 | quy hoạch |
| AI-2 | **Cài sàn phiên bản cho `harvest_work_text`** (`indexer.rs:1289-1300`): từ chối `found < MINIMUM` bằng một biến thể `SkipReason` có tên, đúng khuôn `core/dict/layer.rs::MINIMUM_SCHEMA_VERSION`. Kèm ca đối chứng đỏ cho chiều CŨ ở `library_index_contract.rs`, đối xứng với `:2490`. | Dev | mã |
| AI-3 | **Nối `RebuildOutcome::text_skipped` lên giao diện.** Hôm nay `grep text_skipped src/` = 0. Màn hình tìm kiếm phải phân biệt được *"đã tìm, không khớp"* với *"N/M Tác phẩm chưa vào chỉ mục"* — đúng mệnh đề AD-44 ④ mà Panel Lookup đã phải phân biệt ở Story 1.17. | Dev | mã |
| AI-4 | **Quyết hình dạng làm tươi chỉ mục tìm kiếm** (F3): dựng lại khi vào Library, chỉ mục tăng dần, hay giữ nguyên và nói ra *"chỉ mục tính tới HH:MM"*. Ba đường ba giá; đây là quyết định thiết kế, không phải bản vá. | Ice | quyết định |
| AI-5 | **Chẩn đoán 10 spec e2e đỏ và đưa bộ về xanh**, TRƯỚC khi Epic 6 mở. Bước đầu bắt buộc là chạy **trọn bộ 24 spec một lượt trên máy Ice** — đó là phép duy nhất tách được "lượt đầy đủ so với lượt lẻ" khỏi "runner so với máy Ice"; một spec chạy lẻ đã xanh (F4) nên không được dùng làm bằng chứng. Đừng bắt đầu từ các cảnh báo `core.invoke`: chúng có mặt ở cả spec xanh. | Dev | mã / bàn đo |
| AI-6 | **Ghi giới hạn "0 lớp từ điển" vào `5-14-ban-do/REPORT.md` và `environment.txt`**, và thêm số lớp nạp được vào tập trường môi trường của bàn đo. Chuyển tiếp điều kiện ấy sang Story 6.18. | Dev | tài liệu |
| AI-7 | **Ánh xạ 5 commit không tên story** (`95b54e3`→5.1, `6b2cb24`→5.6, `af47030`→5.13, `a27e58f`/`ff90e2a`→5.14) vào một bảng trong `epic-5-context.md`. Không viết lại lịch sử. Và ghi vào quy ước kho rằng tiêu đề commit là **giao diện máy đọc**, không chỉ văn xuôi. | Dev | tài liệu |
| AI-8 | **Sửa câu đã hết đúng trong `5-6-…md`** (*"Mã đã dựng nằm nguyên trên đĩa, chưa commit"*) và chốt đường (A) hay (B) cho chỗ chặn `META_SCHEMA_VERSION`. Đây là mục duy nhất đứng giữa Epic 5 và một phán quyết `accepted`. | Ice | quyết định |
| AI-9 | **Đổi nhịp đọc CI: một lượt `gh run list` sau mỗi lần push story lên `review`**, và cấm ghi `done` khi lượt `schedule` gần nhất đỏ mà chưa có một dòng ghi lý do. Đây là mục lặp lần thứ ba (retro Epic 1 §B7, retro Epic 3 AI-8) — nó cần một **cổng**, không một lời nhắc. | Ice | quy trình |
| AI-10 | **Quyết số phận 15 mục retro Epic 3 đang `open`** trước khi retro này thêm 10 mục nữa. Một sổ 25 mục không ai đọc thì tệ hơn một sổ 5 mục có chủ. | Ice | quy trình |

---

## Acceptance verdict

**rejected** — tiêu chí **đã khai báo** (`epics.md:915-941`).

Phán quyết máy, theo `references/acceptance-verdict.md`: một `pending_stories` không rỗng buộc
phán quyết là `rejected`. Bằng chứng: `5-6-lưới-tác-phẩm-lọc-và-sắp-xếp` — sprint-status
`in-progress`, tệp story `blocked`.

Ba dữ kiện độc lập cùng đỡ phán quyết ấy, nên nó không chỉ là một luật hình thức:

1. **FR8 chưa đạt trên dữ liệu thật.** Đặc tả epic hứa *"tìm full-text xuyên toàn thư viện"*;
   đo được 12/47 Tác phẩm có mặt trong chỉ mục (F2).
2. **FR10 chính là Story 5.6** — *"lọc theo trạng thái, lĩnh vực, ngôn ngữ nguồn, ngày sửa"* —
   và vế "ngày sửa" là đúng chỗ chặn chưa gỡ.
3. **Cổng nghiệm thu hành vi chưa xanh một lần nào trong epic** (F4): 10/24 spec đỏ, 7 đêm liên
   tiếp. Nguyên nhân chưa phân xử — nhưng một cổng chưa xanh thì chưa nghiệm thu, bất kể vì sao.

Điều **đã** đạt, ghi cho cân: FR1–FR7, FR11, FR12, FR15, FR98, FR99, FR119, FR120 đều có mã,
có ca hợp đồng và có spec e2e. NFR10 (*mất chỉ mục không mất dữ liệu*) đứng vững — chỉ mục là
kho dẫn xuất trọn vẹn, cờ mồ côi đã chuyển sang `global.db` ở phán quyết Ice #1 (2026-08-27).
NFR3 đo được 57,981 ms so với trần 500 ms, dưới ngưỡng rộng rãi.

Ice có quyền lật phán quyết này bằng tay. Nếu lật, mục cần đóng trước là **AI-8** (Story 5.6),
rồi **AI-5** (e2e xanh) — hai mục ấy đóng thì `accepted-with-open-items` là đúng chỗ đứng.

---

## Open questions

1. **Từ điển đã từng lên trên máy Ice chưa?** Kho nói *"chưa bao giờ"* (`bundle.resources` chưa
   một lần khai `dict`, 4/4 commit của `tauri.conf.json`). Nhưng chữ Ice dùng là *"mất hết"*,
   hàm ý nó từng chạy. Nếu Ice từng **chép tay** `dict/` vào `target/debug/` thì một lượt
   `cargo clean` là đủ để xoá, và đường sửa tức thì là chép lại — trong khi đường sửa lâu dài
   vẫn là AI-1. Câu trả lời đổi mức khẩn của AI-1, không đổi nội dung.
2. **10 spec e2e đỏ: sản phẩm, thứ tự chạy, hay runner?** Đối chứng ở F4 (một spec chạy lẻ
   XANH trên máy Ice, cùng spec ĐỎ trên runner) đổi hai biến cùng lúc nên chưa phân xử được.
   Bảy hình dạng lỗi khác nhau nói là nhiều nguyên nhân; ranh giới trùng khít Epic 5 nói có thể
   là một chỗ dùng chung. Phép đo tiếp theo đã ghi ở AI-5.
3. **AI-4 chọn đường nào?** Chi phí một lượt dựng lại toàn thư viện mỗi khi vào Library chưa
   được đo trên thư viện 47 Tác phẩm của Ice — và Story 5.9 đã ghi vào sổ nợ rằng mỗi thao tác
   vòng đời nay mở `project.db` của **mọi** Tác phẩm (chủ: Story 6.18).
4. **Có nên đo lại NFR4/NFR5 ngay sau khi AI-1 xong, thay vì đợi Story 6.18?** Hai con số hiện
   tại đã vượt ngưỡng và sẽ vượt xa hơn; biết sớm khoảng vượt thật có thể đổi thứ tự công việc
   của Epic 6.
