import { describe, expect, it, vi } from "vitest";
import { createBackStack } from "./backStack";

/** A fake back-button source: records listen/unlisten calls and can press back. */
function fakeButton() {
  let handler: (() => void) | null = null;
  const unlisten = vi.fn(() => {
    handler = null;
  });
  const listen = vi.fn((onBack: () => void) => {
    handler = onBack;
    return unlisten;
  });
  return { listen, unlisten, press: () => handler?.(), listening: () => handler !== null };
}

describe("createBackStack", () => {
  it("closes the most recently opened layer first", () => {
    const button = fakeButton();
    const stack = createBackStack(button.listen);
    const closed: string[] = [];
    stack.push(() => closed.push("dialog"));
    stack.push(() => closed.push("menu"));

    button.press();
    expect(closed).toEqual(["menu"]);
  });

  it("keeps the others in order when a layer under the top closes on its own", () => {
    const button = fakeButton();
    const stack = createBackStack(button.listen);
    const closed: string[] = [];
    stack.push(() => closed.push("bottom"));
    const removeMiddle = stack.push(() => closed.push("middle"));
    const removeTop = stack.push(() => closed.push("top"));

    removeMiddle();
    button.press();
    removeTop();
    button.press();
    expect(closed).toEqual(["top", "bottom"]);
  });

  it("listens only while something is open, so the system's back works otherwise", () => {
    const button = fakeButton();
    const stack = createBackStack(button.listen);
    expect(button.listen).not.toHaveBeenCalled();

    const removeA = stack.push(() => {});
    const removeB = stack.push(() => {});
    expect(button.listen).toHaveBeenCalledTimes(1);

    removeA();
    expect(button.unlisten).not.toHaveBeenCalled();
    removeB();
    expect(button.unlisten).toHaveBeenCalledTimes(1);
    expect(button.listening()).toBe(false);
  });

  it("listens again when a layer opens after the stack emptied", () => {
    const button = fakeButton();
    const stack = createBackStack(button.listen);
    stack.push(() => {})();
    const closed: string[] = [];
    stack.push(() => closed.push("again"));

    expect(button.listen).toHaveBeenCalledTimes(2);
    button.press();
    expect(closed).toEqual(["again"]);
  });

  it("does nothing on back with nothing open", () => {
    const stack = createBackStack(fakeButton().listen);
    expect(() => stack.closeTop()).not.toThrow();
  });

  it("closes only one layer when the top one removes itself while closing", () => {
    const button = fakeButton();
    const stack = createBackStack(button.listen);
    const closed: string[] = [];
    stack.push(() => closed.push("dialog"));
    const removeMenu = stack.push(() => {
      closed.push("menu");
      removeMenu();
    });

    button.press();
    expect(closed).toEqual(["menu"]);
    button.press();
    expect(closed).toEqual(["menu", "dialog"]);
  });

  it("keeps a layer that refuses to close, so the next back tries it again", () => {
    const button = fakeButton();
    const stack = createBackStack(button.listen);
    let tries = 0;
    // e.g. the shop backing out of a pending purchase instead of closing
    stack.push(() => {
      tries += 1;
    });

    button.press();
    button.press();
    expect(tries).toBe(2);
    expect(button.unlisten).not.toHaveBeenCalled();
  });

  it("closes one layer per press while the previous listener is still unregistering", () => {
    // Like Tauri: every registration is its own callback, and it keeps firing until its
    // async unregister lands. A press reaches every callback still registered.
    const registered = new Set<() => void>();
    const landUnregisters: (() => void)[] = [];
    const listen = (onBack: () => void) => {
      const callback = () => onBack();
      registered.add(callback);
      return () => landUnregisters.push(() => registered.delete(callback));
    };
    const press = () => {
      for (const callback of [...registered]) callback();
    };
    const stack = createBackStack(listen);
    const closed: string[] = [];
    const removers: Record<string, () => void> = {};
    const open = (name: string) => {
      removers[name] = stack.push(() => {
        closed.push(name);
        removers[name]();
      });
    };

    open("A");
    removers.A();
    open("B");
    open("C");

    press();
    expect(closed).toEqual(["C"]);
    for (const land of landUnregisters) land();
    press();
    expect(closed).toEqual(["C", "B"]);
  });

  it("ignores removing the same layer twice", () => {
    const button = fakeButton();
    const stack = createBackStack(button.listen);
    const closed: string[] = [];
    stack.push(() => closed.push("dialog"));
    const removeMenu = stack.push(() => closed.push("menu"));

    removeMenu();
    removeMenu();
    button.press();
    expect(closed).toEqual(["dialog"]);
    expect(button.unlisten).not.toHaveBeenCalled();
  });
});
