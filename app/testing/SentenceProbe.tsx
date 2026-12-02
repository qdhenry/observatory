// A test entry that shows the sentences which name a command, one under the other, each in a
// column as wide as the window less its padding of 16 points, as a screen's text stands.
// Nothing in App.tsx imports it.
//
// It shows every sentence of the wording file that names a command, and then two that no screen
// has: one whose command is wider than a phone's line, and one with two commands. Under each
// sentence stands what its laid-out lines are, as JSON, so that a test reads the lines exactly:
// "lines-3" holds the lines of "sentence-3". A headless run reports each text as one line.

import { mount, signal, Text, View } from "nsh";
import { Sentence } from "../ui/Sentence";
import { errorSentences, words } from "../wording";

function texts(of: unknown): string[] {
  if (typeof of === "string") return [of];
  if (typeof of !== "object" || of === null) return [];
  return Object.values(of).flatMap(texts);
}

/** A command wider than a phone's line: it cannot stand on one line, and is left to wrap. */
export const TOO_WIDE = "Run `observatory install --local --dir /srv/observatory --images observatory-images-1.0.0-arm64.tar` on the server.";
/** Two commands in one sentence. */
export const TWO = "Run `observatory setup-code` on the server for a setup code, or `observatory reset-admin` for a reset code.";

/** Every sentence of the wording file that names a command, each once, then the two above. */
export const SHOWN: readonly string[] = [...new Set([...texts(errorSentences), ...texts(words)].filter((text) => text.includes("`"))), TOO_WIDE, TWO];

function SentenceProbe() {
  return (
    <View class="gap-4 p-4">
      {SHOWN.map((text, index) => {
        const lines = signal<string[]>([]);
        return (
          <View class="gap-1">
            <Sentence text={text} testID={`sentence-${index}`} class="text-[15px] leading-normal text-foreground" onLines={lines.set} />
            <Text testID={`lines-${index}`} class="text-[10px] text-subtle">
              {JSON.stringify(lines())}
            </Text>
          </View>
        );
      })}
    </View>
  );
}

mount(SentenceProbe);
