// Undo steps for work that is not in the library yet: a gradient being edited, a contrast pair.
//
// A step is one thing the person did, not one change: a drag along a slider sends dozens of values,
// and Ctrl+Z should take back the drag. While the pointer is down every change belongs to one step;
// typing and arrow keys make one step until they pause.
const LIMIT = 100;
const PAUSE = 700;

export class Steps {
  private past: string[] = [];
  private future: string[] = [];
  /** Where the step still being made started. */
  private from: string | null = null;
  private held = false;
  private timer: ReturnType<typeof setTimeout> | undefined;
  canUndo = $state(false);
  canRedo = $state(false);

  constructor(private now: string) {}

  private settle() {
    this.canUndo = this.past.length > 0 || this.from !== null;
    this.canRedo = this.future.length > 0;
  }
  /** The state as it now stands; the same state again is not a change. */
  change(next: string) {
    if (next === this.now) return;
    if (this.from === null) this.from = this.now;
    this.now = next;
    this.future = [];
    clearTimeout(this.timer);
    if (!this.held) this.timer = setTimeout(() => this.close(), PAUSE);
    this.settle();
  }
  /** Ends the step being made, so the next change starts another. */
  close() {
    clearTimeout(this.timer);
    if (this.from !== null && this.from !== this.now) {
      this.past.push(this.from);
      if (this.past.length > LIMIT) this.past.shift();
    }
    this.from = null;
    this.settle();
  }
  /** The pointer went down: whatever it does until `release` is one step. */
  hold() {
    this.close();
    this.held = true;
  }
  release() {
    this.held = false;
    this.close();
  }
  /** Steps back and returns the state to show, or null when there is none. */
  undo(): string | null {
    this.close();
    const state = this.past.pop();
    if (state === undefined) return null;
    this.future.push(this.now);
    this.now = state;
    this.settle();
    return state;
  }
  redo(): string | null {
    this.close();
    const state = this.future.pop();
    if (state === undefined) return null;
    this.past.push(this.now);
    this.now = state;
    this.settle();
    return state;
  }
  /** Starts over from `state`: another document is open. */
  reset(state: string) {
    clearTimeout(this.timer);
    this.past = [];
    this.future = [];
    this.from = null;
    this.now = state;
    this.settle();
  }
}
