// What went wrong, in plain words, with what to do and, when an answer came, where to look in
// the server's log.
//
// The message is an alert: a screen reader reads it as it appears, and again when its words
// change. The screen that shows it moves the focus to its own heading (see `Screen`), so the
// keyboard is where the person reads.
//
// The id stands on a line of its own, in the monospaced font, as text that can be selected: a
// triple click, or a long press on a phone, selects the whole id and nothing else.

import { effect, Text, View } from "nsh";
import { words } from "../wording";
import { sayToScreenReader } from "./attention";

interface ProblemMessageProps {
  /** What happened and what to do, from the wording file. */
  readonly sentence: string;
  /**
   * The server's answer, when there was one. Its request id points to the request in the server's
   * log. Leave it out when no answer came: then there is no id to give.
   */
  readonly answer?: { readonly requestId: string | null };
  readonly testID?: string;
}

export function ProblemMessage(props: ProblemMessageProps) {
  effect(() => sayToScreenReader(props.sentence));
  return (
    <View role="alert" testID={props.testID} class="gap-2">
      <Text web={{ element: "p" }} class="text-[15px] leading-normal text-danger-foreground">
        {props.sentence}
      </Text>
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
