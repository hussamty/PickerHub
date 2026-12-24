import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Steps } from "./steps.svelte";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

describe("undo steps", () => {
  it("take back a whole drag at once", () => {
    // The audit's case (Q1): dragging the angle from 90 to 210 filled the 40 steps, and undo stopped at 170.
    const steps = new Steps("90");
    steps.hold();
    for (let angle = 91; angle <= 210; angle++) steps.change(String(angle));
    vi.advanceTimersByTime(5000); // Holding still does not split the drag.
    steps.change("211");
    steps.release();
    expect(steps.undo()).toBe("90");
    expect(steps.undo()).toBeNull();
    expect(steps.redo()).toBe("211");
    expect(steps.redo()).toBeNull();
  });
  it("group typing until it pauses", () => {
    const steps = new Steps("");
    for (const text of ["S", "Su", "Sun"]) steps.change(text);
    vi.advanceTimersByTime(800);
    for (const text of ["Suns", "Sunset"]) steps.change(text);
    expect(steps.canUndo).toBe(true);
    expect(steps.undo()).toBe("Sun");
    expect(steps.undo()).toBe("");
  });
  it("keep two quick clicks apart", () => {
    const steps = new Steps("a");
    for (const next of ["b", "c"]) {
      steps.hold();
      steps.release();
      steps.change(next);
    }
    expect(steps.undo()).toBe("b");
    expect(steps.undo()).toBe("a");
  });
  it("forget the way forward after a new change", () => {
    const steps = new Steps("1");
    steps.change("2");
    expect(steps.undo()).toBe("1");
    steps.change("3");
    expect(steps.canRedo).toBe(false);
    expect(steps.undo()).toBe("1");
    steps.reset("9");
    expect(steps.canUndo).toBe(false);
    expect(steps.undo()).toBeNull();
  });
  it("ignore a drag that ends where it began", () => {
    const steps = new Steps("5");
    steps.hold();
    steps.change("6");
    steps.change("5");
    steps.release();
    expect(steps.canUndo).toBe(false);
  });
});
