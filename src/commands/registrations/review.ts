import { portMissing } from '../deps.ts'
import type { CommandDeps } from '../deps.ts'
import type { Registry } from '../registry.ts'

export function registerReview(target: Registry, deps: CommandDeps): void {
  target.register({
    id: 'review.open',
    labelKey: 'command.review.open',
    keys: ['Mod+Alt+3'],
    run: () => {
      if (deps.openReviewMode === undefined) return portMissing('review.open', 'openReviewMode')
      deps.openReviewMode()
    },
  })
  target.register({
    id: 'review.close',
    labelKey: 'command.review.close',
    keys: undefined,
    run: () => {
      if (deps.closeReviewMode === undefined) return portMissing('review.close', 'closeReviewMode')
      deps.closeReviewMode()
    },
  })
  target.register({
    id: 'review.diff_next',
    labelKey: 'command.review.diff_next',
    keys: ['Alt+ArrowDown'],
    run: () => {
      if (deps.reviewDiffNext === undefined) return portMissing('review.diff_next', 'reviewDiffNext')
      deps.reviewDiffNext()
    },
  })
  target.register({
    id: 'review.diff_prev',
    labelKey: 'command.review.diff_prev',
    keys: ['Alt+ArrowUp'],
    run: () => {
      if (deps.reviewDiffPrev === undefined) return portMissing('review.diff_prev', 'reviewDiffPrev')
      deps.reviewDiffPrev()
    },
  })
  target.register({
    id: 'review.accept_change',
    labelKey: 'command.review.accept_change',
    keys: ['Alt+Enter'],
    run: () => {
      if (deps.reviewAcceptChange === undefined) return portMissing('review.accept_change', 'reviewAcceptChange')
      deps.reviewAcceptChange()
    },
  })
  target.register({
    id: 'review.skip_change',
    labelKey: 'command.review.skip_change',
    keys: ['Alt+Backspace'],
    run: () => {
      if (deps.reviewSkipChange === undefined) return portMissing('review.skip_change', 'reviewSkipChange')
      deps.reviewSkipChange()
    },
  })
  target.register({
    id: 'review.accept_overwrite',
    labelKey: 'command.review.accept_overwrite',
    keys: undefined,
    run: () => {
      if (deps.reviewConfirmAccept === undefined) return portMissing('review.accept_overwrite', 'reviewConfirmAccept')
      deps.reviewConfirmAccept()
    },
  })
  target.register({
    id: 'review.accept_keep',
    labelKey: 'command.review.accept_keep',
    keys: undefined,
    run: () => {
      if (deps.reviewCancelAccept === undefined) return portMissing('review.accept_keep', 'reviewCancelAccept')
      deps.reviewCancelAccept()
    },
  })
}
