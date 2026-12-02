// What went wrong, in plain words, with what to do and, when an answer came, where to look in
// the server's log.
//
// The sentence is an alert unless the screen says otherwise: a screen reader reads it as it
// appears, and again when its words change. The request's id stands beside it, outside the alert:
// each answer has an id of its own, and an id inside the alert would make the same sentence be
// read again on every answer. A problem screen moves the focus to its own heading (see `Screen`).
// The form of step 1 makes the message no alert: it moves the focus to its button, which the
// problem describes, so the move itself reads it (see SetupCodeScreen.tsx).
//
// The message is 560 points wide at most, as a form's card is, wherever a screen puts it: about
// 80 characters a line. The screens put it in a column of that width already; this holds for a
// place that does not.
//
// The id stands on a line of its own, in the monospaced font, as text that can be selected: a
// triple click, or a long press on a phone, selects the whole id and nothing else.

import { effect, Text, View } from "nsh";
import { words } from "../wording";
import { sayToScreenReader } from "./attention";
import { plain, Sentence } from "./Sentence";

interface ProblemMessageProps {
  /** What happened and what to do, from the wording file. */
  readonly sentence: string;
  /**
   * The server's answer, when there was one. Its request id points to the request in the server's
   * log. Leave it out when no answer came: then there is no id to give.
   */
  readonly answer?: { readonly requestId: string | null };
  /** Whether the sentence is an alert, read by itself as it appears (the default). */
  readonly alert?: boolean;
  readonly testID?: string;
}

export function ProblemMessage(props: ProblemMessageProps) {
  const alert = props.alert ?? true;
  effect(() => {
    if (alert) sayToScreenReader(plain(props.sentence));
  });
  return (
    <View testID={props.testID} class="max-w-[560px] gap-2">
      <View role={alert ? "alert" : undefined} testID="problem-sentence">
        <Sentence text={props.sentence} class="text-[15px] leading-normal text-danger-foreground" />
      </View>
      <If when={props.answer}>
        {(given) => (
          <If
            when={given().requestId}
            else={<Text class="text-sm leading-normal text-danger-foreground">{words.problems.noRequestId}</Text>}
          >
            {(id) => (
              <View class="gap-1">
                <Text class="text-sm leading-normal text-danger-foreground">{words.problems.searchLog}</Text>
                <Text testID="request-id" style={{ userSelect: "text" }} class="font-mono text-sm text-danger-foreground">
                  {id()}
                </Text>
              </View>
            )}
          </If>
        )}
      </If>
    </View>
  );
}
