<script setup lang="ts">
// Ngăn kéo Tra cứu — Story 4.12, Phase 3a, Task 6, Decision 2.
//
// ─────────────────────────────────────────────────────────────────────────────────
// 🔴 MỘT NGĂN KÉO, KHÔNG MỘT HỘP THOẠI GIỮA MÀN HÌNH (Decision 2, Ice ký)
// ─────────────────────────────────────────────────────────────────────────────────
// `src/` đã có mười hai lớp phủ và cả mười hai là hộp thoại CĂN GIỮA — UX-DR16 cấm hộp thoại
// cho thao tác THƯỜNG XUYÊN, và tra cứu là thao tác thường xuyên nhất của ứng dụng. Ngăn kéo
// này trượt vào từ CẠNH PHẢI, đè lên lưới chứ không thay chỗ nó — cùng khuôn scrim/focus-trap
// của mười hai lớp phủ kia (chép từ `AttributionOverlay.vue`, lớp phủ ĐƠN GIẢN NHẤT trong đó),
// chỉ đổi hình dạng của `.panel`: neo một cạnh, cao trọn, rộng có trần — không đè kín màn hình.
//
// ─────────────────────────────────────────────────────────────────────────────────
// 🔴 NỘI DUNG LÀ `LookupPanel.vue` THẬT, KHÔNG MỘT BẢN TÓM TẮT
// ─────────────────────────────────────────────────────────────────────────────────
// AC của spec: "ngăn kéo mở ra với Tra cứu HOÀN TOÀN dùng được — ở không kích thước cửa sổ
// nào Tra cứu không tới được". Component này VỐN đã mang trọn state module-level của Tra cứu
// (`lookupPanelState.ts`, `lookupHistoryState.ts`, …), nên mount lại nó ở đây không nhân đôi
// dữ liệu — nó chỉ là MỘT CHỖ THỨ HAI để đúng một state đó render ra.
//
// `PanelFrame.vue` (lồng bên trong `LookupPanel.vue`) tự gọi `declareFocus('panel.lookup', …)`
// lúc mount và `releaseFocus('panel.lookup', resolve)` lúc tháo — TÁI DÙNG đúng cơ chế AD-34
// §2 đã có, nên `enter('panel.lookup')` (từ `focus.next_panel`, hay bất kỳ chỗ gọi tên panel
// này) vẫn trỏ vào một phần tử THẬT đang trong DOM, dù Tra cứu đang sống trong lưới hay trong
// ngăn kéo — ĐÓ CHÍNH LÀ điều "giữ `declareFocus('panel.lookup')` trung thực" mà phase file đòi.
//
// 🔵 SỬA 2026-09-23 — ca "tầng nhảy thẳng từ `narrow`/`unsupported` về `short`/`full` trong
// MỘT sự kiện trong khi ngăn kéo đang mở" nay ĐÃ ĐÓNG TẬN GỐC, không còn là giới hạn ghi nợ.
// `WorkspaceDock.vue::applyTier` gọi `lookupDrawerState.ts::syncLayoutTier` ĐỒNG BỘ trước khi
// `restoreAllAutoHidden` có cơ hội `addPanel` lại `panel.lookup`; hàm đó đóng ngăn kéo VÀ nhả
// `panel.lookup` ngay tại chỗ trước khi dock kịp khai lại. Lượt `releaseFocus` MUỘN mà
// `PanelFrame.vue::onBeforeUnmount` của bản sao này gọi sau đó (khi Vue tháo nó bất đồng bộ)
// so `resolve` bằng THAM CHIẾU với đăng ký hiện tại và thoát êm khi không còn khớp — không xoá
// nhầm đăng ký mới của bản sao ở lưới. Xem doc-comment đầu `lookupDrawerState.ts` cho lý lẽ đầy
// đủ và vì sao `owner` vẫn là đúng MỘT chuỗi `'panel.lookup'` ở cả hai nơi nó sống.
import { nextTick, useTemplateRef, watch } from 'vue'
import { t } from '../i18n'
import { dispatch } from '../commands'
import { focusReturnTargetOnOpen } from '../commands/focus'
import { closeLookupDrawer, consumeLookupDrawerFocusReturnSuppressed, lookupDrawerIsOpen } from './lookupDrawerState'
import { attributionIsOpen } from '../panels/dictSourcesState'
import LookupPanel from '../panels/LookupPanel.vue'
import type { DockviewPanelProps } from './panelProps'
import { trapTab } from '../commands/focusTrap'

/**
 * `LookupPanel.vue` chỉ khai `defineProps<DockviewPanelProps>()` để khớp hình dạng mà
 * `dockview-vue` mount bằng — bản thân component KHÔNG đọc `params` (xem `panelProps.ts`).
 * Một object RỖNG hợp lệ về kiểu (`PanelParams.titleKey` là tuỳ chọn) và KHÔNG được dựng lại
 * mỗi lần render — hằng số module-level, không một biểu thức object literal trong template.
 */
const LOOKUP_PANEL_PARAMS: DockviewPanelProps['params'] = { params: {} }

const panel = useTemplateRef<HTMLElement>('panel')

/** 🔴 UX-DR17 — trả tiêu điểm về chỗ cũ. Khuôn và lý lẽ chép nguyên từ `AttributionOverlay.vue`. */
let returnFocusTo: HTMLElement | null = null

watch(lookupDrawerIsOpen, (open) => {
  if (open) {
    returnFocusTo = focusReturnTargetOnOpen('[data-lookup-drawer-open]')
    void nextTick(() => panel.value?.focus())
    return
  }

  const back = returnFocusTo
  returnFocusTo = null
  if (consumeLookupDrawerFocusReturnSuppressed()) return

  if (back !== null && back.isConnected) {
    back.focus()
    return
  }

  const opener = document.querySelector<HTMLElement>('[data-lookup-drawer-open]')
  if (opener !== null) {
    opener.focus()
    return
  }
  // Chẩn đoán viết bằng tiếng Anh — Kiểm A của `check:i18n` cấm chuỗi tiếng Việt ở vị trí mã.
  console.warn('[lookup-drawer] focus-return target is gone; focus falls back to body.')
})

</script>

<template>
  <!--
    ⚠️ `@keydown.esc` là DOM thường, KHÔNG một command — cùng lý lẽ `ShortcutsOverlay.vue`:
    `Escape` ở đây là một lượt huỷ TRONG NGỮ CẢNH, chỉ có nghĩa khi ngăn kéo đang mở.
    Nút đóng thì ĐI QUA command — Kiểm A của `check:commands` đòi mọi `@click` là đúng một
    `dispatch('<id>')`.
  -->
  <div
    v-if="lookupDrawerIsOpen"
    v-show="!attributionIsOpen"
    class="ld-scrim"
    @keydown.esc="closeLookupDrawer()"
    @keydown.tab="trapTab($event, panel)"
  >
    <section ref="panel" class="ld-panel" tabindex="-1" role="dialog" aria-modal="true">
      <header class="ld-head">
        <h2 class="ld-title">{{ t('panel.lookup.title') }}</h2>
        <button type="button" class="ld-close ui-btn ui-btn--quiet" @click="dispatch('layout.lookup_drawer_close')">
          {{ t('command.layout.lookup_drawer_close') }}
        </button>
      </header>
      <div class="ld-body">
        <LookupPanel :params="LOOKUP_PANEL_PARAMS" />
      </div>
    </section>
  </div>
</template>

<style scoped>
/* Anchored to the right edge; colours via tokens only. */
.ld-scrim {
  position: fixed;
  inset: 0;
  /* aura-allow-z-index: dockview builds a stacking context per group; .modeport isolates it. */
  z-index: 10;
  display: flex;
  justify-content: flex-end;
  align-items: stretch;
  background: var(--color-background);
}

/* `min(420px, 100%)`: đủ rộng cho một kết quả tra cứu thật, không tràn khỏi một cửa sổ đang ở
   tầng `unsupported` (< 860px). Không `max-width` cứng hơn — 420px đã là trần. */
.ld-panel {
  width: min(420px, 100%);
  height: 100%;
  overflow: auto;
  display: flex;
  flex-direction: column;
  border-left: 1px solid var(--color-outline);
  background: var(--color-surface);
}

.ld-panel:focus-visible {
  outline: none;
  border-left-color: var(--color-primary);
}

.ld-head {
  flex: none;
  display: flex;
  align-items: baseline;
  box-sizing: content-box;
  height: 35px;
  justify-content: space-between;
  gap: var(--space-panel-inline);
  padding: var(--space-panel-block) var(--space-panel-inline) 0;
}

.ld-head > :last-child {
  align-self: center;
}

.ld-title {
  margin: 0;
  font-family: var(--face-read-title);
  font-size: var(--font-read-title);
  font-weight: var(--weight-read-title);
  line-height: var(--leading-read-title);
  color: var(--color-on-surface);
}

/* Thân co giãn, `LookupPanel.vue` tự lo cuộn/bố cục bên trong nó (`PanelFrame.vue::.panel`
   đã khai `height: 100%`), đúng khuôn nó vốn chạy trong một ô dockview. */
.ld-body {
  flex: 1;
  min-height: 0;
}
</style>
