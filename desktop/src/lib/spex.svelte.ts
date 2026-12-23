// Whether Spex has an AI: asked at the start and each time the popover opens, since it is set up there.

import { onShown, spexReady } from "./backend";

export const spex = $state({ ready: false });

const look = () => void spexReady().then((ready) => (spex.ready = ready));

let started = false;
export function startSpex(): void {
  if (started) return;
  started = true;
  look();
  void onShown(look);
}
