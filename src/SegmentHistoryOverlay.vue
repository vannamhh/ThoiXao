<script setup lang="ts">
// Bề mặt **lịch sử phiên bản segment** — Story 2.6 · FR101 · AC1 · AC2 · AC3 · AC5.
//
// ─────────────────────────────────────────────────────────────────────────────
// 🔴 MỘT LỚP PHỦ CẤP `App.vue` — Quyết định #3 đường (a), Ice ký 2026-08-16
// ─────────────────────────────────────────────────────────────────────────────
// Ba đường đã cân, và hai đường kia bị loại bằng phép đo chứ không bằng sở thích:
// - **tab thứ hai trong panel Lookup** — cột thật của bố cục Ⓑ-2 rộng **238,5 px**
//   (`deferred-work.md §*Deferred from: 2-5-xac-nhan-segment-va-may-trang-thai (2026-08-14)*`), còn mockup vẽ một cột danh sách 270 px **cộng** một cột
//   nội dung. Và panel Lookup sẽ mang một khái niệm không thuộc tra cứu.
// - **mở ra trong chính hàng của lưới** — 🔴 **một hàng KHÔNG phải một phần tử DOM**
//   (`GridPanel.vue:5-24`): năm cột là năm `subgrid` chia chung một tập track, nên chèn một
//   khối vào giữa một track là thứ hình dạng đó **không diễn đạt được**.
//
// ⇒ Khuôn `ShortcutsOverlay.vue`/`AttributionOverlay.vue`: con trực tiếp của `App.vue`,
// `role="dialog"`, bẫy `Tab` tự viết, `Escape` **cục bộ**, nút đóng đi qua `dispatch`.
//
// ⚠️ **Không** một `z-index` thứ ba: cả hai lớp phủ đang sống dùng **cùng giá trị `10`** và
// cùng câu miễn trừ có tên `aura-allow-z-index`. Đo 2026-08-16 chứ không đoán.
// ⚠️ **Không** thêm mục vào `FOCUS_OWNERS` — hai lớp phủ đang sống đều không có mục nào ở đó
// (`commands/index.ts`), và đây là tiền lệ đã đo, không một lượt quên.
import { computed, nextTick, useTemplateRef, watch } from 'vue'

import type { VersionTranslationOrigin } from './config/segment'
import { dispatch } from './commands'
import { focusReturnTargetOnOpen } from './commands/focus'
import { t } from './i18n'
import ReviewSpans from './panels/ReviewSpans.vue'
import { historyTimeLabel } from './panels/segmentHistoryTime'
import { useSelectionSurface } from './panels/selectionContract'
import {
  aimHistoryVersion,
  closeSegmentHistory,
  historyAimedVersionId,
  historyCompareOn,
  historyCurrentVersionId,
  historyIsOpen,
  historyLoadError,
  historyPending,
  historyPendingRestore,
  historyRestoreError,
  historyRestoreNotice,
  historySegmentId,
  historySourceText,
  historyVersions,
  moveHistoryAim,
} from './panels/segmentHistoryState'
import { trapTab } from './commands/focusTrap'

const panel = useTemplateRef<HTMLElement>('panel')

// 🔴 Vai `'display'`, **không** `'source'` — cùng lý do Bẫy 1 của Story 1.18 và cùng chữ ký
// mà `AttributionOverlay.vue` đã mang: bôi đen một bản dịch cũ để đọc kỹ mà phát ra một lượt
// tra cứu là thay chính đoạn đang đọc dưới tay người đọc. Và AC23 của Story 2.3 đã chốt bằng
// chữ: **Editor không phát lượt tra từ điển**.
useSelectionSurface(panel, 'display')

/**
 * 🔴 UX-DR17 — trả tiêu điểm về chỗ cũ. Xem `AttributionOverlay.vue` cho lý do đầy đủ:
 * `document.activeElement` trần **không** dùng được, vì trên WKWebView tiêu điểm rơi lên
 * `section.panel[tabindex="-1"]` ngay trong cùng một tick.
 */
let returnFocusTo: HTMLElement | null = null

watch(historyIsOpen, (open) => {
  if (open) {
    returnFocusTo = focusReturnTargetOnOpen('[data-history-open]')
    // Sau `nextTick`: `v-if` mới dựng node ở lượt render này.
    void nextTick(() => panel.value?.focus())
    return
  }

  const back = returnFocusTo
  returnFocusTo = null

  // 🔴 `isConnected` chứ không `back?.focus()` trần: một node đã rời DOM vẫn nhận được lời
  // gọi `focus()` mà **không** ném và **không** có tác dụng — tiêu điểm rơi về `body`, đúng
  // thứ UX-DR17 cấm, và không một dấu hiệu nào báo.
  if (back !== null && back.isConnected) {
    back.focus()
    return
  }

  const opener = document.querySelector<HTMLElement>('[data-history-open]')
  if (opener !== null) {
    opener.focus()
    return
  }
  // ⚠️ Chẩn đoán viết bằng **tiếng Anh** — Kiểm A của `check:i18n` cấm chữ tiếng Việt có dấu
  // ở vị trí mã trong `.vue`. Chuỗi HIỂN THỊ đi qua `t()`; đây là một dòng cho console.
  console.warn('[history] focus-return target is gone; focus falls back to body.')
})

/**
 * Mốc "bây giờ" cho phép định dạng tương đối.
 *
 * ⚠️ Đọc **một lần mỗi lượt render**, không một `setInterval`. Khác `StatusBar.vue` — thanh
 * đó đếm giây trong lúc người dùng nhìn, còn danh sách này đứng yên: một mốc *"12 phút
 * trước"* không cần thành *"13 phút trước"* trong lúc lớp phủ đang mở. Một bộ đếm ở đây là
 * một lượt render mỗi giây cho một thứ không ai chờ.
 *
 * 🔴 `historyTimeLabel` **không** tự đọc đồng hồ — mốc đi vào qua tham số, và đó là thứ làm
 * phép kiểm của nó **tất định**. Chỗ đọc đồng hồ là đây, một chỗ duy nhất.
 */
const nowMs = computed(() => {
  // Phu thuoc vao danh sach de moc duoc doc lai moi luot nap lich su.
  void historyVersions.value
  return Date.now()
})

// 🔵 2026-08-16 (code review): `currentText` ĐÃ GỠ cùng `hist-current`. Nó là chỗ đọc duy nhất
// của phép so nội dung mà Quyết định #5 gọi là không an toàn; giữ lại một `computed` không ai
// đọc là đúng thứ lượt tự rà Ⓠ của story này vừa gỡ ở `reloadHistory()` — mã không ai dùng, và
// `check:lint` KHÔNG bắt được nó. Vế "hàng nào đang dùng" ghi nợ, chủ Story 2.7.

const aimedVersion = computed(
  () => historyVersions.value.find((v) => v.id === historyAimedVersionId.value) ?? null,
)

function originKey(stored: VersionTranslationOrigin | null): string {
  return `history.origin_${stored ?? 'unknown'}`
}

function labelFor(createdAt: string): string {
  const { key, params } = historyTimeLabel(createdAt, nowMs.value)
  return t(key, params)
}

/**
 * Nhắm một hàng phiên bản — gọi từ `@mousedown` và `@focusin`.
 *
 * 🔴 Cả hai sự kiện, và cả hai đều cần (cùng lý do đã đo ở bảng phím của Story 1.21):
 * `mousedown` một mình để hàng đang nhắm sống dai hơn ý định; `focusin` một mình thì một cú
 * bấm chuột lên vùng trống của hàng không nhắm được gì.
 *
 * ⚠️ Kiểm A của `check:commands` nói nguyên văn *"chỉ `@click`"*, nên hai sự kiện này được xử
 * lý tự do — và chúng **phải** được, vì đây là chỗ duy nhất mang một tham số theo hàng.
 */
function aimRow(id: number): void {
  aimHistoryVersion(id)
}

function aimAndReveal(delta: 1 | -1): void {
  moveHistoryAim(delta)
  void nextTick(() => panel.value?.querySelector('.hist-aimed')?.scrollIntoView({ block: 'nearest' }))
}
</script>

<template>
  <!--
    🔴 `Escape` là một lượt **huỷ trong ngữ cảnh**, không một thao tác toàn cục — `@keydown.esc`
    chứ không một hợp âm trong `CommandRegistry`. Đăng ký `Escape` toàn cục là chiếm phím đó
    cho **cả** ứng dụng, và Story 1.21 sẽ hiện nó ra như một phím gán lại được trong khi nó chỉ
    có nghĩa khi lớp phủ đang mở. Cùng lý do đã ghi trong hai lớp phủ đang sống.

    Nút đóng thì ĐI QUA command — Kiểm A của `check:commands` đòi mọi `@click` là đúng một
    `dispatch('<id>')`.
  -->
  <div
    v-if="historyIsOpen"
    class="hist-scrim ui-overlay-scrim"
    @mousedown.self.prevent
    @keydown.esc="closeSegmentHistory()"
    @keydown.up.prevent="aimAndReveal(-1)"
    @keydown.down.prevent="aimAndReveal(1)"
    @keydown.tab="trapTab($event, panel)"
  >
    <section ref="panel" class="hist-panel ui-overlay" tabindex="-1" role="dialog" aria-modal="true">
      <div class="hist-top ui-overlay__head">
      <header class="hist-head">
        <h2 class="hist-title">{{ t('history.title') }}</h2>
        <button type="button" class="hist-close ui-btn ui-btn--quiet" @click="dispatch('history.close')">
          {{ t('history.close') }}
        </button>
      </header>
      </div>

      <div class="hist-scroll ui-overlay__body">
      <!--
        🔴 BA TRẠNG THÁI RỖNG KHÁC NHAU, BA CÂU KHÁC NHAU — và thứ tự các nhánh là cả điểm.

        Gộp chúng lại là đúng §*"Rỗng IM LẶNG bị cấm; rỗng CÓ LÝ DO thì không"*: ba nguyên nhân
        khác nhau dẫn tới ba việc khác nhau cho người dùng.
        ① chưa nhắm được câu nào ⇒ đặt con trỏ vào một câu;
        ② đọc hỏng ⇒ không phải "chưa có phiên bản", và bản dịch **không bị đụng**;
        ③ chưa từng xác nhận ⇒ đây là AC3, và câu này phải **nói ra cơ chế**.
      -->
      <p v-if="historySegmentId === null" class="hist-empty">{{ t('history.no_segment') }}</p>
      <p v-else-if="historyLoadError !== null" class="hist-empty">
        {{ t('history.load_failed') }}
      </p>
      <p v-else-if="!historyPending && historyVersions.length === 0" class="hist-empty">
        {{ t('history.empty') }}
      </p>

      <!--
        🔴 CÂU HỎI CỦA CHỮ KÝ #2(a) — và nó sống NGAY TRONG lớp phủ này.

        Không `window.confirm()` *(một dialog CHẶN của trình duyệt: chuỗi nằm ngoài `vi.json`
        và ngoài Kiểm A/D, không token hoá được, và `check:layout` Kiểm C là một danh sách CHO
        PHÉP cho mọi thành viên của `window` mà `src/**` chạm tới)*. Không một lớp phủ thứ hai
        chồng lên lớp phủ này — đó mới là một tầng `z-index` thứ ba thật sự.

        ⚠️ Bản nháp được **hiện ra**, không chỉ được nhắc tới: người dùng phải nhìn thấy thứ
        họ sắp mất mới quyết định được.
      -->
      <div v-if="historyPendingRestore !== null" class="hist-confirm">
        <p class="hist-confirm-title">{{ t('history.confirm_title') }}</p>
        <p class="hist-confirm-body">{{ t('history.confirm_body') }}</p>
        <!-- aura-allow-text: DỮ LIỆU NGƯỜI DÙNG — chính bản dịch họ vừa gõ, không một chuỗi giao diện. Nó phải hiện NGUYÊN VĂN; đẩy nó qua `t()` là vô nghĩa và sẽ hỏng ở ký tự `{`. -->
        <p class="hist-draft">{{ historyPendingRestore.draft }}</p>
        <div class="hist-confirm-acts">
          <button type="button" class="hist-act ui-btn ui-btn--lg ui-btn--pair" @click="dispatch('history.confirm_restore')">
            {{ t('history.confirm_accept') }}
          </button>
          <button type="button" class="hist-act ui-btn ui-btn--lg ui-btn--pair" @click="dispatch('history.cancel_restore')">
            {{ t('history.confirm_cancel') }}
          </button>
        </div>
      </div>

      <p v-if="historyRestoreError !== null" class="hist-empty">
        {{ t('history.restore_failed') }}
      </p>
      <p v-else-if="historyRestoreNotice === 'restored'" class="hist-notice">
        {{ t('history.restored') }}
      </p>
      <p v-else-if="historyRestoreNotice === 'unchanged'" class="hist-notice">
        {{ t('history.unchanged') }}
      </p>
      <!--
        🔵 2026-08-16 (code review) — HAI KẾT QUẢ TỪNG KHÔNG CÓ ĐƯỜNG RA NÀO.

        `'flush-failed'` và `'still-dirty'` `return` trước khi đặt một ô nào, và nơi gọi vứt giá
        trị trả về ⇒ người dùng bấm khôi phục và **không một pixel nào đổi**. Đúng lớp *"rỗng im
        lặng"* mà code review 2026-08-15 đã bắt cho `confirmSegment`.

        ⚠️ Cả hai nói cùng một điều quan trọng nhất: **bản dịch không bị đụng tới**. Chúng tách
        nhau vì việc người dùng phải làm khác nhau — một cái là thử lại, một cái là chờ một nhịp.
      -->
      <p v-else-if="historyRestoreNotice === 'flush-failed'" class="hist-notice">
        {{ t('history.flush_failed') }}
      </p>
      <p v-else-if="historyRestoreNotice === 'still-dirty'" class="hist-notice">
        {{ t('history.still_dirty') }}
      </p>

      <p
        v-if="historyLoadError === null && historyVersions.length > 0 && historyCurrentVersionId === null"
        class="hist-notice"
        data-history-unsigned
      >
        {{ t('history.unsigned_current') }}
      </p>

      <div v-if="historyVersions.length > 0" class="hist-two">
        <div class="hist-vlist">
          <p class="hist-vh">{{ t('history.versions_count', { count: String(historyVersions.length) }) }}</p>
          <ol class="hist-list">
            <li
              v-for="version in historyVersions"
              :key="version.id"
              class="hist-item"
              :class="{ 'hist-aimed': historyAimedVersionId === version.id }"
              data-history-row
              :data-history-current="historyCurrentVersionId === version.id ? 'true' : 'false'"
              :data-history-origin="version.translation_origin ?? 'unknown'"
              @mousedown="aimRow(version.id)"
              @focusin="aimRow(version.id)"
            >
              <div class="hist-row">
                <!-- aura-allow-text: KẾT QUẢ của `t()` — `labelFor` chỉ chọn nhánh rồi gọi `t(key, params)`. -->
                <span class="hist-when">{{ labelFor(version.created_at) }}</span>
                <span v-if="historyCurrentVersionId === version.id" class="hist-badge">{{
                  t('history.badge_current')
                }}</span>
              </div>
              <p class="hist-origin">{{ t(originKey(version.translation_origin)) }}</p>
            </li>
          </ol>
        </div>

        <div class="hist-detail" data-history-detail>
          <template v-if="aimedVersion !== null">
            <p class="hist-label">{{ t('history.source_label') }}</p>
            <!-- aura-allow-text: DỮ LIỆU NGƯỜI DÙNG — nguyên văn của segment, hiện nguyên văn. -->
            <p class="hist-text" data-history-source>{{ historySourceText }}</p>

            <p v-if="historyCompareOn" class="hist-label">{{ t('history.detail_diff') }}</p>
            <p v-else class="hist-label">{{ t('history.detail_full') }}</p>
            <p v-if="historyCompareOn && historyCurrentVersionId === null" class="hist-notice">
              {{ t('history.unsigned_current') }}
            </p>
            <p v-else-if="historyCompareOn" class="hist-text" data-history-diff>
              <ReviewSpans :spans="aimedVersion.spans" />
            </p>
            <!-- aura-allow-text: DỮ LIỆU NGƯỜI DÙNG — một bản dịch cũ, hiện nguyên văn. -->
            <p v-else class="hist-text" data-history-full>{{ aimedVersion.target_text }}</p>
            <p
              v-if="historyCompareOn && historyCurrentVersionId === aimedVersion.id"
              class="hist-notice"
            >
              {{ t('history.detail_current') }}
            </p>

            <p class="hist-origin">
              {{ t('history.origin_line', { label: t(originKey(aimedVersion.translation_origin)) }) }}
            </p>

            <div class="hist-confirm-acts">
              <button
                type="button"
                class="hist-act ui-btn"
                :disabled="historyPending || historyPendingRestore !== null"
                @click="dispatch('history.restore')"
              >
                {{ t('history.act_restore_version') }}
              </button>
              <button type="button" class="hist-act ui-btn" @click="dispatch('history.toggle_compare')">
                {{ t('history.act_compare') }}
              </button>
            </div>
            <p class="hist-origin">{{ t('history.keys_hint') }}</p>
          </template>
          <p v-else class="hist-empty">{{ t('history.pick_version') }}</p>
        </div>
      </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
/*
 * ⚠️ Màu VÀ cỡ chữ **chỉ** đến từ token (Kiểm B + B2 của `check:tokens`). Không bóng đổ,
 * không gradient (Kiểm F). Không `opacity` trung gian (Kiểm D).
 */
.hist-scrim {
  /* aura-allow-z-index: xếp lớp CƠ HỌC — dockview dựng ngữ cảnh xếp lớp riêng cho mỗi nhóm panel, nên thứ tự tài liệu một mình không đủ để lớp phủ nằm TRÊN lưới. */
  z-index: 10;
}

.hist-scroll {
  padding-bottom: var(--space-panel-block);
}

.hist-head {
  display: flex;
  align-items: baseline;
  height: 35px;
  justify-content: space-between;
  gap: var(--space-panel-inline);
}

.hist-head > :last-child {
  align-self: center;
}

.hist-title {
  margin: 0;
  font-family: var(--face-read-title);
  font-size: var(--font-read-title);
  font-weight: var(--weight-read-title);
  line-height: var(--leading-read-title);
  color: var(--color-on-surface);
}

.hist-empty,
.hist-notice {
  margin: 0 0 var(--space-panel-block) 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface-variant);
}

.hist-confirm {
  margin-bottom: var(--space-panel-block);
  padding: 13px; /* aura-allow-spacing: 1px border sits inside the 14px inset */
  border: 1px solid var(--color-outline);
}

.hist-confirm-title {
  margin: 0 0 var(--space-panel-block) 0;
  font-family: var(--face-ui-md);
  font-size: var(--font-ui-md);
  line-height: var(--leading-ui-md);
  color: var(--color-on-surface);
}

.hist-confirm-body {
  margin: 0 0 var(--space-panel-block) 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.hist-draft {
  margin: 0 0 var(--space-panel-block) 0;
  padding: var(--space-panel-block) var(--space-panel-block) var(--space-panel-block) 12px; /* aura-allow-spacing: left border sits inside the 14px inset */
  border-left: 2px solid var(--color-draft);
  font-family: var(--face-read-sm);
  font-size: var(--font-read-sm);
  line-height: var(--leading-read-sm);
  color: var(--color-on-surface);
}

.hist-confirm-acts {
  display: flex;
  gap: var(--space-unit);
}

.hist-two {
  display: grid;
  grid-template-columns: 273px 1fr;
  gap: var(--space-panel-inline);
}

.hist-vlist {
  border-right: 1px solid var(--color-outline);
  padding-right: 13px; /* aura-allow-spacing: 1px right border sits inside the 14px inset */
}

.hist-vh,
.hist-label,
.hist-origin,
.hist-badge {
  margin: 0;
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.hist-label {
  margin-top: var(--space-panel-block);
}

.hist-badge {
  border-bottom: 1px solid var(--color-primary);
  color: var(--color-primary);
}

.hist-detail {
  min-width: 0;
}

.hist-list {
  margin: 0;
  padding: 0;
  list-style: none;
}

.hist-item {
  padding: 13px 0 var(--space-panel-block); /* aura-allow-spacing: top border sits inside the 14px inset */
  border-top: 1px solid var(--color-outline);
}

/*
 * Hàng **đang nhắm** — thứ ba command không-tham-số tác động lên. Khuôn `sc-aimed` của bảng
 * phím tắt. ⚠️ Nền chứ không viền: một đường kẻ lề ở đây từng mang nghĩa khác (`hist-current`,
 * 🔵 gỡ 2026-08-16 — xem chú thích trong template), và giữ nền thì lượt sau thêm lại một nghĩa
 * thứ hai cho viền trái sẽ không âm thầm đâm vào cái này.
 */
.hist-aimed {
  background: var(--color-surface-accent);
}

.hist-row {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: var(--space-panel-inline);
}

.hist-when {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.hist-text {
  margin: var(--space-panel-block) 0 0 0;
  /* Same whitespace contract as the grid's translation cell: this shows the same target_text. */
  white-space: pre-wrap;
  font-family: var(--face-read-sm);
  font-size: var(--font-read-sm);
  line-height: var(--leading-read-sm);
  color: var(--color-on-surface);
}
</style>
