// A sentence of the wording file, with what a person types set apart.
//
// In app/wording.ts a command to type stands between backticks: "Run `observatory setup-code` on
// the server". `Sentence` shows that part in the monospaced font, and never shows the backticks;
// `plain` gives the sentence without them, for what is read out but not shown (an announcement, a
// button's hint). So every sentence stays in the one wording file, as one string.
//
// A command stays on one line. NSH 0.7.2 may end a line after a hyphen, and takes no
// `whitespace-nowrap` on a part of a text, so on a narrow window `observatory reset-admin` was
// cut after "reset-" (found in step F5, at 390 points wide). The command's own characters must
// not change: a person selects and copies them. So the sentence reads its laid-out lines, and
// when a command is not whole on one of them it puts a line break in the place of the space
// before that command. The command then starts a line. A break holds for the sentence and the window
// width it was found for: at another width the sentence is laid out without it, and read again.
//
// What this does not do: a command that is wider than a whole line still wraps where NSH wraps
// it, at a space or after a hyphen, because a line break inside a command would be copied with
// it. No command of the wording file is that long. A headless run (`nsh test app`) reports a
// text as one line, so nothing moves there; Sentence.test.tsx proves the rule in a browser.

import { signal, Text, windowSize, type WebElement } from "nsh";

/** The sentence without its backticks: what a screen reader is given to read. */
export function plain(sentence: string): string {
  return sentence.replaceAll("`", "");
}

/**
 * The commands of `sentence` that are whole on none of `lines`, by their place among the
 * sentence's commands (0 for the first). `lines` are the texts of the laid-out lines.
 */
export function cutCommands(sentence: string, lines: readonly string[]): number[] {
  return sentence
    .split("`")
    .filter((_, index) => index % 2 === 1)
    .flatMap((command, place) => (lines.some((line) => line.includes(command)) ? [] : [place]));
}

/**
 * The parts of `sentence` in turn, the commands at the odd places, with a line break in the place
 * of the space before each command that `held` names. A command at the sentence's start, or after
 * anything but a space, is left where it is.
 */
export function partsWithBreaks(sentence: string, held: readonly number[]): string[] {
  const parts = sentence.split("`");
  return parts.map((part, index) => {
    const next = index / 2;
    const breaks = index % 2 === 0 && index + 1 < parts.length && held.includes(next) && part.endsWith(" ");
    return breaks ? `${part.slice(0, -1)}\n` : part;
  });
}

interface SentenceProps {
  readonly text: string;
  /** The classes of the sentence: its size and colour. The command takes the monospaced font. */
  readonly class?: string;
  readonly testID?: string;
  readonly element?: WebElement;
  /** Hears the texts of the laid-out lines after each layout. For the test entry SentenceProbe.tsx. */
  readonly onLines?: (lines: string[]) => void;
}

export function Sentence(props: SentenceProps) {
  /** The commands that start a line of their own, and the sentence and window width they were found for. */
  const held = signal<{ readonly text: string; readonly width: number; readonly places: readonly number[] }>({ text: "", width: 0, places: [] });
  const places = () => {
    const now = held();
    return now.text === props.text && now.width === windowSize().width ? now.places : [];
  };
  return (
    <Text
      web={{ element: props.element ?? "p" }}
      class={props.class}
      testID={props.testID}
      onTextLayout={(event) => {
        const lines = event.lines.map((line) => line.text);
        props.onLines?.(lines);
        const before = places();
        // A command that already starts a line and is still cut is wider than the line: it is left.
        const cut = cutCommands(props.text, lines).filter((place) => !before.includes(place));
        if (cut.length > 0) held.set({ text: props.text, width: windowSize().width, places: [...before, ...cut] });
      }}
    >
      {() =>
        partsWithBreaks(props.text, places())
          .map((part, index) => (index % 2 === 1 ? <Text class="font-mono">{part}</Text> : part))
          .filter((part) => part !== "")
      }
    </Text>
  );
}
