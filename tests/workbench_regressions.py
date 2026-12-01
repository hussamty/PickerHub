"""Exercise review regressions through controls in the real Tauri WebView."""
import json

from ui_tauri import run

SCRIPT = r"""
(async () => {
  const {app, report} = __pickerhub;
  const invoke = window.__TAURI_INTERNALS__.invoke;
  const pause = () => new Promise(resolve => setTimeout(resolve, 35));
  async function until(test) {
    for (let i = 0; i < 100; i++) { if (test()) return; await pause(); }
    throw new Error("Timed out waiting for " + String(test));
  }
  const results = [];
  function check(name, actual) { if (!actual) throw new Error(name); results.push(name); }
  try {
    await __pickerhub.language("en");
    const colors = ["#000000","#FFFFFF"];
    const ratios = await invoke("matrix", {hexes:colors});
    const simulations = await invoke("visions", {hexes:colors});
    check("Batched matrix and CVD response shapes", ratios.length===2 && ratios[0][0]===1 &&
      Math.abs(ratios[0][1]-21)<0.001 && simulations.length===2 &&
      simulations.every(row=>row.length>2 && row.every(hex=>/^#[0-9A-F]{6}$/i.test(hex))));
    const boot = await invoke("boot");
    const patch = await invoke("edit_changes",{base:boot.revision, ops:[{op:"setColor",hex:"#122334"}]});
    check("Color edit returns a revisioned patch", patch.base===boot.revision && patch.changes.color==="#122334" &&
      patch.workspace===undefined && Array.isArray(patch.changes.history) && typeof patch.canUndo==="boolean");
    const full = await invoke("edit_changes",{base:boot.revision, ops:[{op:"setColor",hex:"#132435"}]});
    check("Stale base receives a full snapshot", full.workspace?.color==="#132435" && full.revision>patch.revision);
    await app.setting("reduceMotion", true);
    await app.edit([{op:"setColor",hex:"#FF0000"}]);
    await until(() => document.querySelector(".specimen .hex")?.textContent === "#FF0000");
    const hue = document.querySelector("input.hue");
    hue.value = "120";
    hue.dispatchEvent(new Event("input",{bubbles:true}));
    hue.dispatchEvent(new Event("change",{bubbles:true}));
    await until(() => app.ws.color === "#00FF00");
    check("Released hue is durable", (await invoke("boot")).workspace.color === "#00FF00");

    await app.edit([{op:"addPalette",name:"Regression",colors:["#FF0000","#00FF00"]}]);
    app.paletteId = app.ws.palettes.at(-1).id;
    await app.setting("libraryView","grid");
    await app.undo();
    check("Undo skips preferences", !app.ws.palettes.some(p => p.name==="Regression") && app.ws.libraryView==="grid");
    await app.redo();
    app.paletteId = app.ws.palettes.at(-1).id;
    app.page = 1;
    await until(() => document.querySelectorAll(".swatch .name input").length===2);
    document.querySelector(".swatch .name input").click();
    document.querySelector(".swatch .star").click();
    await until(() => app.palette.colors[0].favorite);
    check("Favorite preserves selection", document.querySelector(".swatch .name input").checked);

    app.page=4;
    await until(() => document.querySelector(".knob"));
    const stops = () => [...document.querySelectorAll(".knob")];
    const count=stops().length;
    stops()[1].focus();
    stops()[1].dispatchEvent(new MouseEvent("dblclick",{bubbles:true}));
    check("Stop double click does not add another stop", stops().length===count);
    await until(() => stops()[1].getAttribute("aria-pressed")==="true");
    const field=document.querySelector(".editor input.field");
    field.value="Draft from test";
    field.dispatchEvent(new Event("input",{bubbles:true}));
    await pause(); app.page=0; await pause(); app.page=4;
    await until(() => document.querySelector(".editor input.field")?.value==="Draft from test");
    check("Gradient draft survives navigation", true);
    window.dispatchEvent(new KeyboardEvent("keydown",{key:"z",ctrlKey:true}));
    await until(() => document.querySelector(".editor input.field")?.value!=="Draft from test");
    window.dispatchEvent(new KeyboardEvent("keydown",{key:"y",ctrlKey:true}));
    await until(() => document.querySelector(".editor input.field")?.value==="Draft from test");
    check("Ctrl+Z and Ctrl+Y travel the active draft", true);
    document.querySelector("button[aria-label='New gradient']").click();
    await until(() => document.querySelector("[role=menu] [role=menuitem]"));
    [...document.querySelectorAll("[role=menu] [role=menuitem]")].find(b=>b.textContent.trim()==="Discard edit").click();
    await until(() => document.querySelector(".editor input.field")?.value!=="Draft from test");
    check("New gradient resets the stop inspector",stops().length===2 && stops()[0].getAttribute("aria-pressed")==="true");

    app.page=0;
    await until(() => document.querySelector("#hex-field"));
    const color=document.querySelector("#hex-field");
    color.value="rgb(51 102 153)";
    color.dispatchEvent(new Event("input",{bubbles:true}));
    color.form.requestSubmit();
    await until(() => app.ws.color==="#336699");
    check("CSS color input commits parsed sRGB",true);
    window.dispatchEvent(new KeyboardEvent("keydown",{key:"k",ctrlKey:true}));
    await until(() => document.querySelector(".sheet input"));
    check("Command launcher opens with Ctrl+K",true);
    const launcher=document.querySelector(".sheet input");
    launcher.value="settings";
    launcher.dispatchEvent(new Event("input",{bubbles:true}));
    await until(()=>document.querySelector("#command-0 .label")?.textContent.trim()==="Settings");
    document.querySelector("#command-0").click();
    await until(()=>app.settingsOpen);
    app.settingsOpen=false;
    window.dispatchEvent(new KeyboardEvent("keydown",{key:"k",ctrlKey:true}));
    await until(()=>document.querySelector("#command-0 .label")?.textContent.trim()==="Settings");
    check("Launcher restores recent action and shows shortcut reference",document.querySelector(".sheet summary")?.textContent.trim()==="Keyboard shortcuts");
    check("No content policy refusals", __pickerhub.violations().length===0);
    await report(JSON.stringify({results}));
  } catch (e) { await report(JSON.stringify({results,error:String(e)})); }
})();
"""

if __name__ == "__main__":
    output = run(SCRIPT, wait=0, timeout=60)
    result = json.loads(output.strip().splitlines()[-1])
    for name in result["results"]:
        print("PASS", name)
    if "error" in result:
        raise AssertionError(result["error"])
