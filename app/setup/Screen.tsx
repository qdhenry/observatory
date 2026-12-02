// One screen of setup: its heading, the one line under it, and its content.
//
// The heading is the page's only level-1 heading. When the screen appears, the focus moves to it,
// so a keyboard or screen reader user starts at the top of what changed, as the prototype does.
// The heading is a stop of Tab only until it loses the focus, as `tabindex="-1"` makes a heading
// on a web page: Tab then goes on to the screen's first control, and never comes back to it.
//
// The line under the heading is 720 points wide at most, about 100 characters, so that it stays
// readable on a wide window (step F5).

import { signal, Text, View, type JSX, type ViewRef } from "nsh";
import { Head } from "nsh/web";
import { words } from "../wording";
import { moveFocusTo } from "../ui/attention";

interface ScreenProps {
  readonly title: string;
  readonly line?: string;
  readonly testID: string;
  readonly children?: JSX.Element;
}

export function Screen(props: ScreenProps) {
  let heading: ViewRef | undefined;
  const stop = signal(true);
  moveFocusTo(() => heading);
  return (
    <View testID={props.testID} class="gap-6">
      <Head title={words.pageTitle(props.title)} />
      <View class="gap-2">
        <Text
          ref={(node: ViewRef) => (heading = node)}
          role="header"
          accessibilityLevel={1}
          focusable={stop()}
          onBlur={() => stop.set(false)}
          class="text-[32px] leading-[1.1] font-extrabold tracking-[-0.02em] text-heading outline-none max-md:text-[26px] max-md:leading-[1.15]"
        >
          {props.title}
        </Text>
        <If when={props.line}>
          {(line) => (
            <Text web={{ element: "p" }} testID="screen-line" class="max-w-[720px] text-[15px] leading-normal text-subtle">
              {line()}
            </Text>
          )}
        </If>
      </View>
      {props.children}
    </View>
  );
}

/** A card on a screen: the surface the prototype puts a step's form on. */
export function Card(props: { readonly children: JSX.Element; readonly tone?: "plain" | "problem" }) {
  const problem = props.tone === "problem";
  return (
    <View
      class="gap-4 rounded-(--radius-card) border p-6 max-md:p-4"
      classList={{ "border-border bg-card": !problem, "border-danger-border bg-danger-surface": problem }}
    >
      {props.children}
    </View>
  );
}
