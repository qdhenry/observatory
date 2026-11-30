// The browser app as the tests open it: App.tsx's setup, with the tests' origin (see origin.ts).
// It is a test entry: nothing in App.tsx imports it, so it is never part of the app that ships.
//
// This folder is an app of its own (app/testing/nsh.json), and an app may import only files inside
// its folder, so this entry does not load the fonts of app/assets/: its texts fall back to the
// system font that the theme names after DM Sans. App.test.tsx opens App.tsx, which loads them.

import { mount } from "nsh";
import { createClient } from "../api/client";
import { SetupApp } from "../setup/SetupApp";
import { restoreAppearance } from "../ui/appearance";
import { TEST_ORIGIN } from "./origin";

restoreAppearance();

mount(() => <SetupApp client={createClient({ origin: TEST_ORIGIN })} />);
