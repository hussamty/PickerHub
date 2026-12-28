import { describe, expect, it } from "vitest";
import { MENU_ICONS } from "./menu-icons";

const code = import.meta.glob<string>(["../**/*.svelte", "../**/*.ts", "!./menu-icons*"], { query: "?raw", import: "default", eager: true });
const source = Object.values(code).join("\n");
const icons = Object.keys(import.meta.glob("../icons/*.svg", { query: "?raw" })).map((file) => file.split("/").pop()!.replace(".svg", ""));

describe("the icons of a phone's menus", () => {
  it("belong to actions the app has", () => {
    expect(Object.keys(MENU_ICONS).filter((label) => !source.includes(`"${label}"`))).toEqual([]);
  });
  it("are icons the app has", () => {
    expect([...new Set(Object.values(MENU_ICONS))].filter((icon) => !icons.includes(icon))).toEqual([]);
  });
});
