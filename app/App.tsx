// The app's entry. In a browser it is setup; the macOS app shows the notice of phase 2.
//
// In the browser the app talks to the origin that served the page: the server serves the app and
// the API from one address, so the client's origin is "" and every path stays relative.

import { mount, platform } from "nsh";
import { createClient } from "./api/client";
import { DesktopNotice } from "./desktop/DesktopNotice";
import { SetupApp } from "./setup/SetupApp";
import "./ui/fonts";
import { restoreAppearance } from "./ui/appearance";

restoreAppearance();

mount(() => (platform.os === "web" ? <SetupApp client={createClient({ origin: "" })} /> : <DesktopNotice />));
