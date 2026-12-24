import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerPromptLibrary(target: Registry, deps: CommandDeps): void {
  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.4 — "THƯ VIỆN PROMPT" (FR69)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Hai chỗ gọi `prompt.library.open`: mục `prompt` của `SettingsOverlay.vue` VÀ Panel AI
   * Translation (`AiTranslationPanel.vue`) — cùng hình dạng "hai cửa, một lớp phủ" của
   * `settings.privacy.open`. Cả hai command giữ 0 hợp âm mặc định: `Mod+Alt+…` đã kín chỗ
   * có nghĩa cho các lớp phủ khác, và cả hai tới được bằng nút + Tab/Enter bên trong.
   */
  target.register({
    id: 'prompt.library.open',
    palette: true,
    labelKey: 'command.prompt.library.open',
    keys: undefined,
    run: () => {
      if (deps.openPromptLibrary === undefined) {
        return portMissing('prompt.library.open', 'openPromptLibrary')
      }
      deps.openPromptLibrary()
    },
  })
  target.register({
    id: 'prompt.library.close',
    labelKey: 'command.prompt.library.close',
    keys: undefined,
    run: () => {
      if (deps.closePromptLibrary === undefined) {
        return portMissing('prompt.library.close', 'closePromptLibrary')
      }
      deps.closePromptLibrary()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.5 — HỘP THOẠI CHỌN TỆP NỐI VÀO NHẬP MỘT BỘ PROMPT (AD-48)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * Ba lệnh, KHÔNG hợp âm mặc định — cùng khuôn bốn lệnh xuất/nhập Glossary (Story 3.10b):
   * mở hộp thoại là một thao tác bấm nút, không phải một thao tác gõ phím. `dispatch()` là
   * chỗ DUY NHẤT frontend chạm tới chúng. `prompt.library.export_selected` KHÔNG có mặt ở
   * đây — Xuất mang tham số (`tier`, `id` của hàng đang chọn) nên nó là một `<form>+submit`
   * gọi hàm cục bộ trong `PromptLibraryOverlay.vue`, cùng khuôn Đổi tên/Sửa thân/Xoá của
   * chính màn đó, không một command id.
   */
  target.register({
    id: 'prompt.import.open',
    labelKey: 'command.prompt.import.open',
    keys: undefined,
    run: () => {
      if (deps.openPromptImportPreview === undefined) {
        return portMissing('prompt.import.open', 'openPromptImportPreview')
      }
      deps.openPromptImportPreview()
    },
  })
  target.register({
    id: 'prompt.import.confirm',
    labelKey: 'command.prompt.import.confirm',
    keys: undefined,
    run: () => {
      if (deps.confirmPromptImportPreview === undefined) {
        return portMissing('prompt.import.confirm', 'confirmPromptImportPreview')
      }
      deps.confirmPromptImportPreview()
    },
  })
  target.register({
    id: 'prompt.import.cancel',
    labelKey: 'command.prompt.import.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelPromptImportPreview === undefined) {
        return portMissing('prompt.import.cancel', 'cancelPromptImportPreview')
      }
      deps.cancelPromptImportPreview()
    },
  })
}

export function registerAiRuns(target: Registry, deps: CommandDeps): void {
  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.7 — "XEM PROMPT CUỐI CÙNG ĐÃ GỬI" (FR71, AD-14)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * BA command, cùng hình dạng `prompt.library.open`/`close` (`keys: undefined`, guarded qua
   * `deps.…` bằng `portMissing`). Decision 2 spec 4.7 là lý do có BA, không HAI: mở lớp phủ
   * (`ai.prompt_inspector.open`, chỉ ĐỌC) và lắp+ghi (`ai.prompt.assemble`, KHÔNG mở lớp phủ)
   * là hai command riêng — một command đăng ký phải hành xử GIỐNG NHAU bất kể nguồn kích hoạt
   * (bấm nút, hay một hợp âm rebind sau này), nên nếu mở-và-lắp gộp vào MỘT command thì một
   * hợp âm rebind vào `ai.prompt_inspector.open` cũng sẽ lắp ráp — đúng thứ AC4 cấm ("đúng
   * chuỗi đã gửi, không phải bản dựng lại"). `ai.prompt.assemble` không có hợp âm mặc định:
   * đây là "một nút bấm người dùng thấy được mà Story 4.8 sẽ thay thế" (§Consequences
   * accepted, Decision 2) — không đáng một ô nhớ phím tắt cho một nút sẽ biến mất.
   */
  target.register({
    id: 'ai.prompt_inspector.open',
    labelKey: 'command.ai.prompt_inspector.open',
    keys: undefined,
    run: () => {
      if (deps.openAiPromptInspector === undefined) {
        return portMissing('ai.prompt_inspector.open', 'openAiPromptInspector')
      }
      deps.openAiPromptInspector()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.close',
    labelKey: 'command.ai.prompt_inspector.close',
    keys: undefined,
    run: () => {
      if (deps.closeAiPromptInspector === undefined) {
        return portMissing('ai.prompt_inspector.close', 'closeAiPromptInspector')
      }
      deps.closeAiPromptInspector()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.resend',
    labelKey: 'command.ai.prompt_inspector.resend',
    keys: undefined,
    run: () => {
      if (deps.resendAiPrompt === undefined) {
        return portMissing('ai.prompt_inspector.resend', 'resendAiPrompt')
      }
      deps.resendAiPrompt()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.copy',
    labelKey: 'command.ai.prompt_inspector.copy',
    keys: undefined,
    run: () => {
      if (deps.copyAiPrompt === undefined) {
        return portMissing('ai.prompt_inspector.copy', 'copyAiPrompt')
      }
      deps.copyAiPrompt()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.tab_result',
    labelKey: 'command.ai.prompt_inspector.tab_result',
    keys: undefined,
    run: () => {
      if (deps.selectAiPromptResultTab === undefined) {
        return portMissing('ai.prompt_inspector.tab_result', 'selectAiPromptResultTab')
      }
      deps.selectAiPromptResultTab()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.tab_prompt',
    labelKey: 'command.ai.prompt_inspector.tab_prompt',
    keys: undefined,
    run: () => {
      if (deps.selectAiPromptPromptTab === undefined) {
        return portMissing('ai.prompt_inspector.tab_prompt', 'selectAiPromptPromptTab')
      }
      deps.selectAiPromptPromptTab()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.tm_concordance',
    labelKey: 'command.ai.prompt_inspector.tm_concordance',
    keys: undefined,
    run: () => {
      if (deps.openAiPromptTmConcordance === undefined) {
        return portMissing('ai.prompt_inspector.tm_concordance', 'openAiPromptTmConcordance')
      }
      deps.openAiPromptTmConcordance()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.confirm_now',
    labelKey: 'command.ai.prompt_inspector.confirm_now',
    keys: undefined,
    run: () => {
      if (deps.confirmAiPromptTermNow === undefined) {
        return portMissing('ai.prompt_inspector.confirm_now', 'confirmAiPromptTermNow')
      }
      deps.confirmAiPromptTermNow()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.open_glossary_entry',
    labelKey: 'command.ai.prompt_inspector.open_glossary_entry',
    keys: undefined,
    run: () => {
      if (deps.openAiPromptGlossaryEntry === undefined) {
        return portMissing('ai.prompt_inspector.open_glossary_entry', 'openAiPromptGlossaryEntry')
      }
      deps.openAiPromptGlossaryEntry()
    },
  })
  target.register({
    id: 'ai.prompt_inspector.open_work_prompts',
    labelKey: 'command.ai.prompt_inspector.open_work_prompts',
    keys: undefined,
    run: () => {
      if (deps.openAiPromptWorkPrompts === undefined) {
        return portMissing('ai.prompt_inspector.open_work_prompts', 'openAiPromptWorkPrompts')
      }
      deps.openAiPromptWorkPrompts()
    },
  })
  target.register({
    id: 'ai.prompt.assemble',
    labelKey: 'command.ai.prompt.assemble',
    keys: undefined,
    run: () => {
      if (deps.assembleAiPrompt === undefined) {
        return portMissing('ai.prompt.assemble', 'assembleAiPrompt')
      }
      deps.assembleAiPrompt()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.8 — "DỊCH MỘT SEGMENT VỚI KẾT QUẢ CHẢY DẦN" (FR72/FR74, AD-22, AD-47①/③)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * BA command, cùng hình dạng ba command của Story 4.7 ngay trên (`keys` guarded qua
   * `deps.…` bằng `portMissing`).
   *
   * 🔴 **`ai.translate.promote` mang `keys: ['Mod+Shift+Enter']`** — `⌘⇧↵` là hợp âm mà
   * `keys.ts:92-95` đã RESERVED BY NAME cho đúng thao tác này từ trước khi story này tồn tại
   * (UX-DR35, *"⌘⇧↵ đưa bản dịch AI sang"*) — đo 2026-09-21: `grep 'Mod+Shift+Enter'` trên bản
   * TRƯỚC lượt sửa này của tệp này cho **0**, hợp âm còn trống, đúng như tài liệu đã hứa.
   *
   * ⚠️ **`ai.translate.run` và `ai.translate.cancel` giữ `keys: undefined`, LỆCH với mockup —
   * đo được, không bỏ sót.** `key-screen-workspace.html:162` vẽ `⌘↵` cho dịch và `Esc` cho
   * huỷ, và §Code Map spec 4.8 đọc `⌘↵` thành `'Mod+Enter'`. Nhưng đo trên CHÍNH tệp này
   * TRƯỚC lượt sửa: `'Mod+Enter'` đã bị `editor.confirm_segment` chiếm (dòng ~2464, Story 2.5)
   * và `'Escape'` đã bị `editor.clear_source_cuts` chiếm (Story 2.9, không mang `Mod`) —
   * `createKeymap` **NÉM** khi hai command trùng hợp âm (`index.ts:3459`'s doc-comment), nên
   * gán một trong hai hợp âm đó ở đây sẽ làm toàn bộ `installCommands()` sập ngay lúc khởi
   * động, không phải một cổng đỏ đọc được — một mức giá cao hơn hẳn việc thiếu phím tắt mặc
   * định. Đây là ĐÚNG lớp xung đột mà `deferred-work.md`/Story 6.2 đã ghi cho một cặp `⌘↵`
   * khác (`index.ts:2441-2444`); nó không tự giải quyết chỉ vì people đọc đúng mockup. Cả hai
   * lệnh vẫn tới được bằng nút bấm trên panel VÀ bằng màn hình gán phím (Story 1.21, FR22) —
   * người dùng tự chọn một hợp âm rảnh nếu muốn. Việc chọn đâu là chủ nhân của `'Mod+Enter'`/
   * `'Escape'` giữa ba command đang tranh nhau nó là một quyết định của Ice, không phải một
   * lượt "ai viết trước thắng" — ghi nợ, không đoán.
   */
  target.register({
    id: 'ai.translate.run',
    labelKey: 'command.ai.translate.run',
    keys: undefined,
    run: () => {
      if (deps.runAiTranslate === undefined) {
        return portMissing('ai.translate.run', 'runAiTranslate')
      }
      deps.runAiTranslate()
    },
  })
  target.register({
    id: 'ai.translate.cancel',
    labelKey: 'command.ai.translate.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelAiTranslate === undefined) {
        return portMissing('ai.translate.cancel', 'cancelAiTranslate')
      }
      deps.cancelAiTranslate()
    },
  })
  target.register({
    id: 'ai.proofread.run',
    labelKey: 'command.ai.proofread.run',
    keys: ['Mod+P'],
    run: () => {
      if (deps.runAiProofread === undefined) {
        return portMissing('ai.proofread.run', 'runAiProofread')
      }
      deps.runAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.run_selection',
    labelKey: 'command.ai.proofread.run_selection',
    keys: undefined,
    run: () => {
      if (deps.runAiProofreadSelection === undefined) {
        return portMissing('ai.proofread.run_selection', 'runAiProofreadSelection')
      }
      deps.runAiProofreadSelection()
    },
  })
  target.register({
    id: 'ai.proofread.run_chapter',
    labelKey: 'command.ai.proofread.run_chapter',
    keys: ['Mod+Shift+P'],
    run: () => {
      if (deps.runAiProofreadChapter === undefined) {
        return portMissing('ai.proofread.run_chapter', 'runAiProofreadChapter')
      }
      deps.runAiProofreadChapter()
    },
  })
  target.register({
    id: 'ai.proofread.scope.open',
    labelKey: 'command.ai.proofread.scope.open',
    keys: undefined,
    run: () => {
      if (deps.openAiProofreadScope === undefined) {
        return portMissing('ai.proofread.scope.open', 'openAiProofreadScope')
      }
      deps.openAiProofreadScope()
    },
  })
  target.register({
    id: 'ai.proofread.scope.close',
    labelKey: 'command.ai.proofread.scope.close',
    keys: undefined,
    run: () => {
      if (deps.closeAiProofreadScope === undefined) {
        return portMissing('ai.proofread.scope.close', 'closeAiProofreadScope')
      }
      deps.closeAiProofreadScope()
    },
  })
  target.register({
    id: 'ai.proofread.cancel',
    labelKey: 'command.ai.proofread.cancel',
    keys: undefined,
    run: () => {
      if (deps.cancelAiProofread === undefined) {
        return portMissing('ai.proofread.cancel', 'cancelAiProofread')
      }
      deps.cancelAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.accept',
    labelKey: 'command.ai.proofread.accept',
    keys: undefined,
    run: () => {
      if (deps.acceptAiProofread === undefined) {
        return portMissing('ai.proofread.accept', 'acceptAiProofread')
      }
      deps.acceptAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.dismiss',
    labelKey: 'command.ai.proofread.dismiss',
    keys: undefined,
    run: () => {
      if (deps.dismissAiProofread === undefined) {
        return portMissing('ai.proofread.dismiss', 'dismissAiProofread')
      }
      deps.dismissAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.ignore',
    labelKey: 'command.ai.proofread.ignore',
    keys: undefined,
    run: () => {
      if (deps.ignoreAiProofread === undefined) {
        return portMissing('ai.proofread.ignore', 'ignoreAiProofread')
      }
      deps.ignoreAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.memory.open',
    palette: true,
    labelKey: 'command.ai.proofread.memory.open',
    keys: undefined,
    run: () => {
      if (deps.openAiProofreadMemory === undefined) {
        return portMissing('ai.proofread.memory.open', 'openAiProofreadMemory')
      }
      deps.openAiProofreadMemory()
    },
  })
  target.register({
    id: 'ai.proofread.memory.close',
    labelKey: 'command.ai.proofread.memory.close',
    keys: undefined,
    run: () => {
      if (deps.closeAiProofreadMemory === undefined) {
        return portMissing('ai.proofread.memory.close', 'closeAiProofreadMemory')
      }
      deps.closeAiProofreadMemory()
    },
  })
  target.register({
    id: 'ai.proofread.memory.forget',
    labelKey: 'command.ai.proofread.memory.forget',
    keys: undefined,
    run: () => {
      if (deps.forgetAiProofreadMemory === undefined) {
        return portMissing('ai.proofread.memory.forget', 'forgetAiProofreadMemory')
      }
      deps.forgetAiProofreadMemory()
    },
  })
  target.register({
    id: 'ai.proofread.memory.clear',
    labelKey: 'command.ai.proofread.memory.clear',
    keys: undefined,
    run: () => {
      if (deps.clearAiProofreadMemory === undefined) {
        return portMissing('ai.proofread.memory.clear', 'clearAiProofreadMemory')
      }
      deps.clearAiProofreadMemory()
    },
  })
  target.register({
    id: 'ai.proofread.hide',
    labelKey: 'command.ai.proofread.hide',
    keys: undefined,
    run: () => {
      if (deps.hideAiProofread === undefined) {
        return portMissing('ai.proofread.hide', 'hideAiProofread')
      }
      deps.hideAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.next',
    labelKey: 'command.ai.proofread.next',
    keys: undefined,
    run: () => {
      if (deps.nextAiProofread === undefined) {
        return portMissing('ai.proofread.next', 'nextAiProofread')
      }
      deps.nextAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.prev',
    labelKey: 'command.ai.proofread.prev',
    keys: undefined,
    run: () => {
      if (deps.prevAiProofread === undefined) {
        return portMissing('ai.proofread.prev', 'prevAiProofread')
      }
      deps.prevAiProofread()
    },
  })
  target.register({
    id: 'ai.proofread.revert',
    labelKey: 'command.ai.proofread.revert',
    keys: undefined,
    run: () => {
      if (deps.revertAiProofread === undefined) {
        return portMissing('ai.proofread.revert', 'revertAiProofread')
      }
      deps.revertAiProofread()
    },
  })
}

export function registerAiPromotion(target: Registry, deps: CommandDeps): void {
  target.register({
    id: 'ai.translate.promote',
    labelKey: 'command.ai.translate.promote',
    keys: ['Mod+Shift+Enter'],
    run: () => {
      if (deps.promoteAiTranslate === undefined) {
        return portMissing('ai.translate.promote', 'promoteAiTranslate')
      }
      deps.promoteAiTranslate()
    },
  })
  for (const [id, number] of [
    ['ai.translate.promote_variant_1', 1],
    ['ai.translate.promote_variant_2', 2],
    ['ai.translate.promote_variant_3', 3],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        if (deps.promoteAiTranslateVariant === undefined) {
          return portMissing(id, 'promoteAiTranslateVariant')
        }
        deps.promoteAiTranslateVariant(number)
      },
    })
  }

  /**
   * Same shape as `history.confirm_restore`/`history.cancel_restore`: two commands, no default
   * keys — the dialog only appears after a held `⌘⇧↵`, reachable by Tab on its own buttons.
   */
  for (const [id, port] of [
    ['ai.translate.confirm_promote', 'confirmPendingPromote'],
    ['ai.translate.cancel_promote', 'cancelPendingPromote'],
  ] as const) {
    target.register({
      id,
      labelKey: `command.${id}`,
      keys: undefined,
      run: () => {
        const handler = deps[port]
        if (handler === undefined) return portMissing(id, port)
        handler()
      },
    })
  }

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.9, PHASE 3 — `ai.translate.batch_run` (FR73, AD-22, Decision 1/2)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `keys: undefined` — cùng lý lẽ đã ghi cho `ai.translate.run`/`ai.translate.cancel` ngay
   * trên: `Mod+Enter`/`Escape` đã bị hai command khác chiếm, và một chuỗi hợp âm còn rảnh cho
   * riêng lệnh này là quyết định của Ice, không phải một lượt đoán. Tới được bằng nút bấm
   * trên panel VÀ bằng màn hình gán phím (Story 1.21, FR22).
   *
   * `ai.translate.cancel` KHÔNG có một command riêng cho lô — §Tasks spec 4.9 Phase 3: "reuse
   * the existing `ai.translate.cancel` for both call shapes". Cổng LOẠI TRỪ LẪN NHAU ("a batch
   * refuses while a single run streams, and the reverse") sống trong THÂN handler thật ở
   * `main.ts`, không ở đây — dep này chỉ là một cổng tiêm `() => void`, không biết gì về
   * `aiTranslateState.ts`.
   */
  target.register({
    id: 'ai.translate.batch_run',
    labelKey: 'command.ai.translate.batch_run',
    keys: undefined,
    run: () => {
      if (deps.runAiTranslateBatch === undefined) {
        return portMissing('ai.translate.batch_run', 'runAiTranslateBatch')
      }
      deps.runAiTranslateBatch()
    },
  })

  target.register({
    id: 'ai.translate.chapter_run',
    labelKey: 'command.ai.translate.chapter_run',
    keys: undefined,
    run: () => {
      if (deps.runAiTranslateChapter === undefined) {
        return portMissing('ai.translate.chapter_run', 'runAiTranslateChapter')
      }
      deps.runAiTranslateChapter()
    },
  })

  /**
   * ═══════════════════════════════════════════════════════════════════════════════
   * 🔴 STORY 4.10, PHASE 2 — NÚT "THỬ LẠI" (FR75, AD-22, Decision 2)
   * ═══════════════════════════════════════════════════════════════════════════════
   *
   * `keys: undefined` cho cả hai — cùng lý lẽ đã ghi cho `ai.translate.run`/`.cancel` ở trên:
   * không hợp âm mặc định rảnh chỗ có nghĩa, tới được bằng nút bấm trên panel VÀ bằng màn hình
   * gán phím (Story 1.21, FR22). `retryable` chỉ cấp quyền HIỆN nút (Panel ẩn nó khi
   * `retryable !== true`, §Always spec 4.10) — bản thân handler thật ở `main.ts` gác lại LẦN
   * NỮA bằng chính cờ đó, cùng khuôn hai lớp phòng thủ mọi command AI khác trong tệp này dùng.
   */
  target.register({
    id: 'ai.translate.retry',
    labelKey: 'command.ai.translate.retry',
    keys: undefined,
    run: () => {
      if (deps.retryAiTranslate === undefined) {
        return portMissing('ai.translate.retry', 'retryAiTranslate')
      }
      deps.retryAiTranslate()
    },
  })
  target.register({
    id: 'ai.translate.batch_retry',
    labelKey: 'command.ai.translate.batch_retry',
    keys: undefined,
    run: () => {
      if (deps.retryAiTranslateBatch === undefined) {
        return portMissing('ai.translate.batch_retry', 'retryAiTranslateBatch')
      }
      deps.retryAiTranslateBatch()
    },
  })

  target.register({
    id: 'ai.translate.batch_discard',
    labelKey: 'command.ai.translate.batch_discard',
    keys: undefined,
    run: () => {
      if (deps.discardAiTranslateBatch === undefined) {
        return portMissing('ai.translate.batch_discard', 'discardAiTranslateBatch')
      }
      deps.discardAiTranslateBatch()
    },
  })
  target.register({
    id: 'ai.translate.promote_batch',
    labelKey: 'command.ai.translate.promote_batch',
    keys: ['Mod+Alt+Shift+Enter'],
    run: () => {
      if (deps.promoteAiTranslateBatch === undefined) {
        return portMissing('ai.translate.promote_batch', 'promoteAiTranslateBatch')
      }
      deps.promoteAiTranslateBatch()
    },
  })
}
