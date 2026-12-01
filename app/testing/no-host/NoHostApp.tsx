// Setup in an app whose nsh.json names no page host. The macOS app never opens setup (App.tsx), so
// this is how a test reaches step 2 where passkeys cannot be made:
//
// - In a browser (`nsh test app --target web`) the page gives this app no host, as the macOS app
//   has none: `host.available()` is `false`.
// - Headless (`nsh test app`) NSH 0.7.2 gives every app the page host script that ships
//   (app/web/host.js), which finds no browser there: no `navigator`, no `PublicKeyCredential`. That
//   is a browser without passkeys, through the real script: the plan's check of step F3.
//
// Either way step 2 must say so plainly, and ask the server for no passkey.

import { mount } from "nsh";
import { createClient } from "../../api/client";
import { SetupApp } from "../../setup/SetupApp";
import { TEST_ORIGIN } from "../origin";

mount(() => <SetupApp client={createClient({ origin: TEST_ORIGIN })} />);
