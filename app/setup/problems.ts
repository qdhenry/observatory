// The sentence for a problem of a request, which every screen of setup shows the same way. It is
// a plain module, apart from the screens (screens.tsx), so that the logic of a form can use it
// without drawing anything (accountFlow.ts).

import type { Problem } from "../api/client";
import { sentenceForError, words } from "../wording";

/**
 * A problem with where setup stands: one of a request, or an answer that does not fit together, as
 * a signed-in browser whose first steps the server says are not done.
 */
export type SetupProblem = Problem | { readonly kind: "first-steps-missing"; readonly requestId: string | null };

/** The sentence for a problem, and the answer it came with, if any. */
export function describeProblem(problem: SetupProblem): { sentence: string; answer?: { requestId: string | null } } {
  switch (problem.kind) {
    case "first-steps-missing":
      return { sentence: words.problems.firstStepsMissing, answer: { requestId: problem.requestId } };
    case "unreachable":
      return { sentence: words.problems.unreachable };
    case "timeout":
      return { sentence: words.problems.timeout };
    case "unreadable":
      return { sentence: words.problems.unreadable, answer: { requestId: problem.requestId } };
    case "error":
      return { sentence: sentenceForError(problem.code), answer: { requestId: problem.requestId } };
  }
}
