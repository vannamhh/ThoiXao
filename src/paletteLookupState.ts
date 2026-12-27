import { readonly, ref } from 'vue'
import type { DeepReadonly, Ref } from 'vue'
import { createQuickLookup } from './quickLookupState'

const active = ref(false)

export const paletteLookupActive: DeepReadonly<Ref<boolean>> = readonly(active)

export const paletteLookup = createQuickLookup()

export const {
  cursor: paletteLookupCursor,
  rows: paletteLookupRows,
  status: paletteLookupStatus,
  run: queryPaletteLookup,
  aim: aimPaletteLookupRow,
  selectNext: selectNextPaletteLookupRow,
  selectPrev: selectPrevPaletteLookupRow,
  selectedHeadword: selectedPaletteLookupHeadword,
} = paletteLookup

export function enterPaletteLookup(): void {
  paletteLookup.clear()
  active.value = true
}

export function leavePaletteLookup(): void {
  paletteLookup.clear()
  active.value = false
}
