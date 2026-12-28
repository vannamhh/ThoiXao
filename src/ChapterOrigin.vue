<script setup lang="ts">
// Bốn ô xuất xứ tài liệu — Story 6.15, FR128/AD-43.
//
// ─────────────────────────────────────────────────────────────────────────────
// 🔴 MỘT BẢN CÀI ĐẶT, DÙNG CHUNG BỞI MÀN XEM TRƯỚC NHẬP VÀ DANH SÁCH CHƯƠNG
// ─────────────────────────────────────────────────────────────────────────────
// `ImportPreviewOverlay.vue` (đầu Chương con trỏ, trong màn xem trước nhập) và
// `LibraryMode.vue` (cạnh cụm `chapter-reorg`, cho Chương con trỏ) đều dựng khối này —
// component PHẲNG, thuần props-xuống, không tự gọi IPC (cùng khuôn `ChapterImage.vue`, kho
// không có `src/components/`). Chỗ gọi tự quyết định LƯU đi đâu: `ImportPreviewOverlay` ghi
// vào state ghi đè (draft, chưa xuống đĩa); `LibraryMode` gọi thẳng lệnh ghi (`update_chapter_
// origin`, xuống đĩa ngay).
//
// ─────────────────────────────────────────────────────────────────────────────
// MỘT NHÃN DUY NHẤT CHO Ô RỖNG — "không tìm thấy" (Ice chốt 2026-09-10)
// ─────────────────────────────────────────────────────────────────────────────
// Dùng CHO MỌI Chương, kể cả Chương nhập từ tệp/dán tay nơi hệ thống chưa từng tìm — xem
// §Design Notes spec 6.15 "Cái giá đã nhận của một nhãn duy nhất". Không nhãn thứ hai.
//
// ⚠️ Kho KHÔNG có tiền lệ `font-style: italic` cho trạng thái rỗng (EXPERIENCE.md nói "chữ
// nghiêng", nhưng đây là lượt ĐẦU TIÊN dựng nó) — quy ước thật đang dùng khắp kho là chữ nhỏ
// (`--font-ui-sm`) + màu phụ (`--color-on-surface-variant`), áp qua `::placeholder` bên dưới.
import { t } from './i18n'

type OriginField = 'author' | 'siteName' | 'url' | 'publishedAt'

const props = defineProps<{
  author: string | null
  siteName: string | null
  url: string | null
  publishedAt: string | null
  /** Vô hiệu hoá cả bốn ô trong lúc một lượt lưu khác đang bay — cùng khuôn `<fieldset
   * :disabled>` của `ImportPreviewOverlay.vue` (form sửa luật làm sạch). */
  disabled?: boolean
  hideHeading?: boolean
}>()

/**
 * Phát ra bốn trường, nhưng chỉ ô VỪA GÕ mang chuỗi — ba ô còn lại đi `null` ("chưa chạm",
 * giữ nguyên giá trị máy/đĩa hiện có phía chỗ gọi). Chỗ gọi tự gộp lượt phát này vào draft/
 * bản ghi tích luỹ của nó — component ở đây không giữ trạng thái "đã chạm những ô nào" qua
 * hai lượt `@commit`.
 */
const emit = defineEmits<{
  commit: [chapterOrigin: { author: string | null; siteName: string | null; url: string | null; publishedAt: string | null }]
}>()

function commitField(field: OriginField, event: Event): void {
  const value = (event.target as HTMLInputElement).value
  emit('commit', {
    author: field === 'author' ? value : null,
    siteName: field === 'siteName' ? value : null,
    url: field === 'url' ? value : null,
    publishedAt: field === 'publishedAt' ? value : null,
  })
}
</script>

<template>
  <div class="chapter-origin">
    <h4 v-if="!hideHeading" class="chapter-origin-heading">{{ t('chapter.origin.heading') }}</h4>
    <div class="chapter-origin-grid">
      <label class="chapter-origin-field">
        <span class="chapter-origin-label">{{ t('chapter.origin.author_label') }}</span>
        <input
          class="chapter-origin-input ui-field ui-field--full"
          type="text"
          :value="author ?? ''"
          :placeholder="t('chapter.origin.empty')"
          :disabled="disabled === true"
          @change="(e) => commitField('author', e)"
        />
      </label>
      <label class="chapter-origin-field">
        <span class="chapter-origin-label">{{ t('chapter.origin.site_name_label') }}</span>
        <input
          class="chapter-origin-input ui-field ui-field--full"
          type="text"
          :value="siteName ?? ''"
          :placeholder="t('chapter.origin.empty')"
          :disabled="disabled === true"
          @change="(e) => commitField('siteName', e)"
        />
      </label>
      <label class="chapter-origin-field">
        <span class="chapter-origin-label">{{ t('chapter.origin.url_label') }}</span>
        <input
          class="chapter-origin-input ui-field ui-field--full"
          type="text"
          :value="url ?? ''"
          :placeholder="t('chapter.origin.empty')"
          :disabled="disabled === true"
          @change="(e) => commitField('url', e)"
        />
      </label>
      <label class="chapter-origin-field">
        <span class="chapter-origin-label">{{ t('chapter.origin.published_at_label') }}</span>
        <input
          class="chapter-origin-input ui-field ui-field--full"
          type="text"
          :value="publishedAt ?? ''"
          :placeholder="t('chapter.origin.empty')"
          :disabled="disabled === true"
          @change="(e) => commitField('publishedAt', e)"
        />
      </label>
    </div>
  </div>
</template>

<style scoped>
.chapter-origin {
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.chapter-origin-heading {
  margin: 0;
  font-family: var(--face-ui-md-strong);
  font-size: var(--font-ui-md-strong);
  line-height: var(--leading-ui-md-strong);
  color: var(--color-on-surface);
}

.chapter-origin-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(182px, 1fr));
  gap: 7px 14px;
}

.chapter-origin-field {
  display: flex;
  flex-direction: column;
  gap: 7px;
}

.chapter-origin-label {
  font-family: var(--face-ui-sm);
  font-size: var(--font-ui-sm);
  line-height: var(--leading-ui-sm);
  color: var(--color-on-surface-variant);
}

.chapter-origin-input::placeholder {
  font-size: var(--font-ui-sm-italic);
  color: var(--color-on-surface-variant);
  font-style: var(--style-ui-sm-italic);
}
</style>
