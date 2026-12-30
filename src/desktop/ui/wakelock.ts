/** Keeps the screen on, as long as the window is visible. */
export class WakeLock {
  #isWanted = false;
  #sentinel: WakeLockSentinel | undefined;

  constructor() {
    // The system releases the lock when the window disappears.
    document.addEventListener("visibilitychange", () => void this.#update());
  }

  set(isWanted: boolean): void {
    if (isWanted === this.#isWanted) return;
    this.#isWanted = isWanted;
    void this.#update();
  }

  async #update(): Promise<void> {
    if (!this.#isWanted) {
      await this.#sentinel?.release();
      this.#sentinel = undefined;
      return;
    }
    if (document.visibilityState !== "visible" || (this.#sentinel && !this.#sentinel.released)) return;
    try {
      const sentinel = await navigator.wakeLock.request("screen");
      if (this.#isWanted) this.#sentinel = sentinel;
      else await sentinel.release();
    } catch (error) {
      console.error("wakeLock failed", error);
    }
  }
}
