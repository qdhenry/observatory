// A sentence of the wording file, with what a person types set apart.
//
// In app/wording.ts a command to type stands between backticks: "Run `observatory setup-code` on
// the server". `Sentence` shows that part in the monospaced font, and never shows the backticks;
// `plain` gives the sentence without them, for what is read out but not shown (an announcement, a
// button's hint). So every sentence stays in the one wording file, as one string.

import { Text, type WebElement } from "nsh";

/** The sentence without its backticks: what a screen reader is given to read. */
export function plain(sentence: string): string {
  return sentence.replaceAll("`", "");
}

interface SentenceProps {
  readonly text: string;
  /** The classes of the sentence: its size and colour. The command takes the monospaced font. */
  readonly class?: string;
  readonly testID?: string;
  readonly element?: WebElement;
}

export function Sentence(props: SentenceProps) {
  return (
    <Text web={{ element: props.element ?? "p" }} class={props.class} testID={props.testID}>
      {() =>
        props.text
          .split("`")
          .map((part, index) => (index % 2 === 1 ? <Text class="font-mono">{part}</Text> : part))
          .filter((part) => part !== "")
      }
    </Text>
  );
}
