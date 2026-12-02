// A sentence with a command: the command stays on one line (ui/Sentence.tsx).
//
// The rule is proven in a browser only (`nsh test app/ui/Sentence.test.tsx --target web`): a
// headless run reports every text as one line, so there the tests of the laid-out lines say that
// they are skipped, and why. The two functions that decide are tested in every run.

import { describe, expect, open, test, type App } from "nsh/test";
import { HEADLESS_ONLY } from "../testing/headless";
import { SHOWN, TOO_WIDE, TWO } from "../testing/SentenceProbe";
import { cutCommands, partsWithBreaks, plain } from "./Sentence";

const ENTRY = "../testing/SentenceProbe.tsx";
const LOST = "Is the passkey lost? Run `observatory reset-admin` on the server for a reset code.";

/** Whether the tests run headless (`nsh test app`) rather than in a browser (`--target web`), which refuses stand-ins. */
async function isHeadless(): Promise<boolean> {
  try {
    (await open(ENTRY, { platform: "web", modules: HEADLESS_ONLY })).dispose();
    return true;
  } catch (error) {
    if ((error as { code?: string }).code !== "ERR_NSH_TEST_UNSUPPORTED") throw error;
    return false;
  }
}

function commandsOf(sentence: string): string[] {
  return sentence.split("`").filter((_, index) => index % 2 === 1);
}

/**
 * The laid-out lines of each shown sentence, once a sentence that had a cut command has been laid
 * out again. The probe shows each sentence and then its lines, so the texts come in pairs.
 */
async function linesAt(app: App): Promise<string[][]> {
  await app.wait(200);
  const texts = app.texts();
  expect(texts.length).toBe(SHOWN.length * 2);
  return SHOWN.map((_, index) => JSON.parse(texts[index * 2 + 1]!) as string[]);
}

describe("the functions that decide", () => {
  test("a command is cut when no line holds it whole, and each command is counted by its place", () => {
    expect(cutCommands(LOST, ["Is the passkey lost? Run observatory reset-admin on the", "server for a reset code."])).toEqual([]);
    expect(cutCommands(LOST, ["Is the passkey lost? Run observatory reset-", "admin on the server for a reset code."])).toEqual([0]);
    expect(cutCommands(LOST, ["Is the passkey lost? Run observatory ", "reset-admin on the server for a reset code."])).toEqual([0]);
    expect(cutCommands(TWO, ["Run observatory setup-code on the server for a setup code, or observatory reset-", "admin for a reset code."])).toEqual([1]);
    expect(cutCommands("No command here.", ["No command", "here."])).toEqual([]);
    // A headless run reports the whole text as one line: nothing is cut there.
    expect(cutCommands(LOST, [plain(LOST)])).toEqual([]);
  });

  test("a held command gets a line break in the place of the space before it, and its own characters never change", () => {
    expect(partsWithBreaks(LOST, [])).toEqual(["Is the passkey lost? Run ", "observatory reset-admin", " on the server for a reset code."]);
    expect(partsWithBreaks(LOST, [0])).toEqual(["Is the passkey lost? Run\n", "observatory reset-admin", " on the server for a reset code."]);
    expect(partsWithBreaks(TWO, [1])).toEqual(["Run ", "observatory setup-code", " on the server for a setup code, or\n", "observatory reset-admin", " for a reset code."]);
    // A command at the start of its sentence, or after a bracket, has no space to replace.
    expect(partsWithBreaks("`observatory status` says what runs.", [0])).toEqual(["", "observatory status", " says what runs."]);
    expect(partsWithBreaks("Run it (`observatory status`).", [0])).toEqual(["Run it (", "observatory status", ")."]);
    for (const sentence of SHOWN) {
      const all = commandsOf(sentence).map((_, place) => place);
      expect(partsWithBreaks(sentence, all).filter((_, index) => index % 2 === 1)).toEqual(commandsOf(sentence));
      expect(partsWithBreaks(sentence, all).join("").replaceAll("\n", " ")).toBe(plain(sentence));
    }
  });
});

describe("in a browser", () => {
  // From a narrow phone to a desktop window. 390 is where step F5 found `observatory reset-admin` cut after "reset-".
  const WIDTHS = [320, 340, 360, 375, 390, 400, 414, 430, 480, 540, 600, 768, 1024, 1440];

  test("the probe shows every sentence of the wording file that names a command", () => {
    expect(SHOWN.length).toBeGreaterThanOrEqual(8);
    expect(SHOWN.filter((sentence) => sentence.includes("`observatory reset-admin`")).length).toBeGreaterThanOrEqual(4);
    expect(SHOWN.filter((sentence) => sentence.includes("`observatory setup-code`")).length).toBeGreaterThanOrEqual(2);
  });

  test("from 320 to 1440 points wide, each command of each sentence is whole on one line, and its characters are as the wording file has them", async () => {
    if (await isHeadless()) {
      console.log("skipped headless: a headless run reports every text as one line, so it cannot show a cut command");
      return;
    }
    let breaks = 0;
    for (const width of WIDTHS) {
      const app = await open(ENTRY, { platform: "web", width, height: 3000 });
      const lines = await linesAt(app);
      SHOWN.forEach((sentence, index) => {
        if (sentence === TOO_WIDE) return;
        expect([width, sentence, lines[index]!.length > 0]).toEqual([width, sentence, true]);
        for (const command of commandsOf(sentence)) {
          expect([width, sentence, command, lines[index]!.some((line) => line.includes(command))]).toEqual([width, sentence, command, true]);
        }
        // Nothing but the place of a line's end changed: the lines, joined, are the sentence.
        expect(lines[index]!.join(" ").replace(/\s+/g, " ").trim()).toBe(plain(sentence));
      });
      breaks += app.texts().filter((text) => text.includes("\n")).length;
      app.dispose();
    }
    // The test can fail: at some of these widths a command would be cut, and a line break stands before it.
    expect(breaks).toBeGreaterThan(0);
  });

  test("a command wider than the line is left to wrap, and nothing runs past the edge", async () => {
    if (await isHeadless()) {
      console.log("skipped headless: a headless run reports every text as one line");
      return;
    }
    const app = await open(ENTRY, { platform: "web", width: 390, height: 3000 });
    const lines = (await linesAt(app))[SHOWN.indexOf(TOO_WIDE)]!;
    expect(lines.length).toBeGreaterThan(2);
    // It may be cut after a hyphen, so the lines are compared without their spaces: no character is lost or added.
    expect(lines.join("").replace(/\s+/g, "")).toBe(plain(TOO_WIDE).replace(/\s+/g, ""));
    const box = app.layout(`id:sentence-${SHOWN.indexOf(TOO_WIDE)}`)!;
    expect([box.x >= 0, box.x + box.width <= 390]).toEqual([true, true]);
    app.dispose();
  });
});
