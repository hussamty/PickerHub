#!/usr/bin/env python3
"""Exercise Liquid Glass in the actual Linux WebKit, on ui_tauri's isolated fixture.

Build as for tests/ui_tauri.py, then run under Xvfb:
    xvfb-run -a -s '-screen 0 1400x1000x24' python3 tests/glass_material.py --screens

The contrast sheets sample rendered pixels, not just alpha-token arithmetic. Solid
foreground swatches avoid text antialiasing: WCAG compares the intended foreground
with the composite behind it. This is a bounded black/white/busy-background probe,
not proof of every possible backdrop. CSSOM removal of backdrop-filter @supports
blocks exercises the shipped base fallback, not an invented replacement style.
Mobile snapshots use XResizeWindow only in this isolated Xvfb test; production
window constraints and permissions remain unchanged. They test narrow WebKit
layout, not a supported mobile package or touch-device behavior.
"""
import argparse
import ctypes
import json
import os
import re
import subprocess
import threading
import time

from PIL import Image, ImageGrab
from ui_tauri import ROOT, run

OUT = ROOT / "dist/qa-glass"

BEHAVIOR = r"""
(async () => {
  const h = __pickerhub, results = [];
  const wait = () => new Promise(r => setTimeout(r, 70));
  const check = (name, value) => { if (!value) throw new Error(name); results.push(name); };
  const filter = el => getComputedStyle(el).backdropFilter || getComputedStyle(el).webkitBackdropFilter;
  const alpha = el => { const c = getComputedStyle(el).backgroundColor; return !c.startsWith('rgba') || Number(c.split(',').at(-1).replace(')', '')) === 1; };
  try {
    await h.language('en'); await h.theme('dark');
    await h.setting('reduceMotion', true); await h.setting('reduceTransparency', false);
    await h.setting('fullGlass', true); h.page(0); await wait();
    const pane = document.querySelector('.card.glass');
    check('Full glass diffuses the page panel', filter(pane) !== 'none');
    check('Nested controls do not add backdrop filters', [...pane.querySelectorAll('button,input')].every(el => filter(el) === 'none'));
    const button = pane.querySelector('button.pill');
    window.dispatchEvent(new KeyboardEvent('keydown', {key:'Tab', bubbles:true})); button.focus(); await wait();
    check('Keyboard focus has a persistent visible outline', parseFloat(getComputedStyle(button).outlineWidth) >= 2 && getComputedStyle(button).outlineStyle !== 'none');
    check('Reduced motion retains the focus state without transition', getComputedStyle(button).transitionDuration.split(',').every(x => parseFloat(x) === 0));
    const disabled = document.createElement('button'); disabled.className = 'pill'; disabled.disabled = true; pane.append(disabled);
    check('Disabled control remains visibly distinct', Number(getComputedStyle(disabled).opacity) < 1); disabled.remove();
    const probe = document.createElement('div'); probe.className = 'glass glass-thin glass-live'; document.body.append(probe);
    const thin = filter(probe), normalShadow = getComputedStyle(probe).boxShadow;
    probe.classList.add('glass-floating');
    check('Elevation does not change material diffusion', filter(probe) === thin && getComputedStyle(probe).boxShadow !== normalShadow);
    probe.classList.remove('glass-thin'); probe.classList.add('glass-thick');
    check('Thickness changes material diffusion', filter(probe) !== thin); probe.remove();
    const trigger = document.querySelector('.select .trigger'); trigger.click(); await wait();
    const popup = document.querySelector('[role=listbox]');
    check('Nested dropdown uses its floating material', !!popup && filter(popup) !== 'none');
    const selected = popup.querySelector('[aria-selected=true]');
    check('Selected dropdown option keeps its state', !!selected && selected.classList.contains('on'));
    trigger.dispatchEvent(new KeyboardEvent('keydown', {key:'Escape', bubbles:true})); await wait();
    check('Escape closes the dropdown', !document.querySelector('[role=listbox]'));
    h.app.settingsOpen = true; await wait();
    const sheet = document.querySelector('[role=dialog]');
    check('Open overlay uses thick glass', !!sheet && sheet.classList.contains('glass-thick') && filter(sheet) !== 'none');
    const radio = sheet.querySelector('[role=radio][aria-checked=true]');
    check('Selected radio keeps its opaque accent', !!radio && getComputedStyle(radio).backgroundColor === 'rgb(255, 240, 0)');
    for (const language of ['ar','en']) {
      await h.language(language); await wait();
      check(language + ' reading direction survives the material migration', getComputedStyle(sheet).direction === (language === 'ar' ? 'rtl' : 'ltr'));
    }
    await h.setting('reduceTransparency', true); await wait();
    check('Reduced transparency removes every glass filter', [...document.querySelectorAll('.glass,.glass-surface')].every(el => filter(el) === 'none'));
    check('Reduced transparency supplies a solid sheet', alpha(sheet));
    await h.setting('reduceTransparency', false); await wait();
    let removed = 0;
    const removeEnhancement = rules => {
      for (let i=rules.cssRules.length-1; i>=0; i--) {
        const rule = rules.cssRules[i];
        if (rule.type === CSSRule.SUPPORTS_RULE && rule.conditionText.includes('backdrop-filter')) { rules.deleteRule(i); removed++; }
        else if (rule.cssRules && rule.deleteRule) removeEnhancement(rule);
      }
    };
    for (const css of document.styleSheets) removeEnhancement(css);
    await wait();
    check('Fallback exercised by removing actual feature-enhancement rules', removed > 0);
    check('No-filter fallback supplies a solid sheet', filter(sheet) === 'none' && alpha(sheet));
    check('No-filter fallback keeps keyboard focus visible', getComputedStyle(document.activeElement).outlineStyle !== 'none');
    check('No unexpected content-security-policy violations', h.violations().length === 0);
    await h.report(JSON.stringify({results}));
  } catch (error) { await h.report(JSON.stringify({results,error:String(error)})); }
})();
"""


def behavioral():
    result = json.loads(run(BEHAVIOR, wait=0, timeout=60).strip().splitlines()[-1])
    for name in result["results"]:
        print("PASS", name)
    if "error" in result:
        raise AssertionError(result["error"])
    return result


# A page that waits for the pointer paints its corner in one of these, so that neither has to guess the other's time.
READY, HOVERED, PRESSED = (255,0,255), (0,255,255), (0,255,0)
MARK = r"""
  const corner=document.createElement('div'); corner.style.cssText='position:fixed;left:0;top:0;width:12px;height:12px;z-index:10001';
  const say=color=>{corner.style.background=`rgb(${color})`;document.body.append(corner);};
  const until=async test=>{for(let i=0;i<400;i++){if(test())return;await new Promise(r=>setTimeout(r,50));}throw new Error('Pointer state timeout');};
  const READY='255,0,255', HOVERED='0,255,255', PRESSED='0,255,0';
"""

POINTER = r"""
(async () => {
  const h=__pickerhub, results=[];
  const check=(name,value)=>{if(!value)throw new Error(name);results.push(name);};
  MARK
  try {
    await h.setting('reduceMotion',true);
    const button=document.createElement('button'); button.className='pill'; button.textContent='Glass action';
    button.style.cssText='position:fixed;left:100px;top:100px;width:140px;height:40px;z-index:10000';
    document.body.append(button); say(READY);
    await until(()=>button.matches(':hover'));
    check('Hover-capable pointer reveals a local sheen',Number(getComputedStyle(button,'::after').opacity)>0);
    const hoverShadow=getComputedStyle(button).boxShadow; say(HOVERED);
    await until(()=>button.matches(':active'));
    check('Press tightens the shadow without reflow',getComputedStyle(button).boxShadow!==hoverShadow && button.offsetWidth===140);
    button.disabled=true;
    check('Disabled glass suppresses hover sheen',Number(getComputedStyle(button,'::after').opacity)===0);
    await h.report(JSON.stringify({results}));
  } catch(error){await h.report(JSON.stringify({results,error:String(error)}));}
})();
""".replace("MARK", MARK, 1)


def fixture_window():
    """Where the fixture's window is on the X screen (x, y, width, height), or None while the app has none."""
    tree=subprocess.check_output(['xwininfo','-root','-tree'],text=True)
    window=re.search(r'(0x[0-9a-f]+) "PickerHub"',tree)
    if not window:return None
    info=subprocess.run(['xwininfo','-id',window[1]],capture_output=True,text=True).stdout
    place=[re.search(name+r':\s+(-?\d+)',info) for name in ('Absolute upper-left X','Absolute upper-left Y','Width','Height')]
    return tuple(int(found[1]) for found in place) if all(place) else None


def said(image, color):
    """The page has painted its corner in this color."""
    return image is not None and image.convert('RGB').getpixel((5,5))==color


def point_and_press(stop):
    """Drive real :hover/:active rather than synthetic events that never set CSS states."""
    lib=ctypes.CDLL('libX11.so.6'); xt=ctypes.CDLL('libXtst.so.6')
    lib.XOpenDisplay.restype=ctypes.c_void_p
    lib.XSync.argtypes=[ctypes.c_void_p,ctypes.c_int]
    lib.XCloseDisplay.argtypes=[ctypes.c_void_p]
    xt.XTestFakeMotionEvent.argtypes=[ctypes.c_void_p,ctypes.c_int,ctypes.c_int,ctypes.c_int,ctypes.c_ulong]
    xt.XTestFakeButtonEvent.argtypes=[ctypes.c_void_p,ctypes.c_uint,ctypes.c_int,ctypes.c_ulong]
    display=lib.XOpenDisplay(None)
    if not display:return
    try:
        while not said(window_image(),READY):
            if stop.wait(.1):return
        x,y,_,_=fixture_window()
        for left in (161,160):xt.XTestFakeMotionEvent(display,0,x+left,y+120,0)  # it moves, wherever it was
        lib.XSync(display,False)
        while not said(window_image(),HOVERED):
            if stop.wait(.1):return
        xt.XTestFakeButtonEvent(display,1,True,0);lib.XSync(display,False)
        stop.wait()  # held until the page has seen it
    finally:
        xt.XTestFakeButtonEvent(display,1,False,0);lib.XSync(display,False)
        lib.XCloseDisplay(display)


def pointer_states():
    stop=threading.Event()
    thread=threading.Thread(target=point_and_press,args=(stop,),daemon=True);thread.start()
    try:
        result=json.loads(run(POINTER,wait=0,timeout=60).strip().splitlines()[-1])
    finally:
        stop.set();thread.join(timeout=2)
    for name in result['results']:print('PASS',name)
    if 'error' in result:raise AssertionError(result['error'])


def specimen_script(theme):
    return r"""
(async () => {
  const h = __pickerhub;
  await h.language('en'); await h.theme(THEME);
  await h.setting('reduceMotion', true); await h.setting('reduceTransparency', false);
  const room = document.createElement('div');
  room.style.cssText = 'position:fixed;inset:0;z-index:9999;background:var(--canvas);direction:ltr';
  document.body.append(room);
  const grounds = ['#000','#fff','repeating-conic-gradient(#fff000 0% 25%,#0088ff 0% 50%,#ff3355 0% 75%,#111 0% 100%) 0 0 / 48px 48px'];
  ['thin','regular','thick'].forEach((tier,row) => grounds.forEach((ground,col) => {
    const tile = document.createElement('div');
    tile.style.cssText = `position:absolute;left:${12+col*360}px;top:${12+row*240}px;width:336px;height:220px;background:${ground};`;
    const glass = document.createElement('div'); glass.className = `glass glass-${tier} glass-live`;
    glass.style.cssText = 'position:absolute;inset:12px;color:var(--ink);';
    const title = document.createElement('span'); title.textContent = tier+' / '+['black','white','busy'][col]; title.style.cssText='position:absolute;left:18px;top:12px;font-size:14px';
    const ink = document.createElement('span'); ink.style.cssText='position:absolute;left:20px;top:52px;width:24px;height:24px;background:var(--ink)';
    const muted = document.createElement('span'); muted.style.cssText='position:absolute;left:60px;top:52px;width:24px;height:24px;background:var(--muted)';
    const field = document.createElement('input'); field.className='field'; field.readOnly=true; field.value='Control'; field.setAttribute('aria-label','Contrast control'); field.style.cssText='position:absolute;left:20px;top:90px;width:250px;height:44px;min-height:44px;box-sizing:border-box';
    glass.append(title,ink,muted,field); tile.append(glass); room.append(tile);
  }));
})();
""".replace("THEME", json.dumps(theme))


def specimen_shown(img):
    """The specimen's black and white grounds are on screen, not the workbench they cover."""
    return [img.getpixel(p) for p in ((16,16),(376,16),(16,496),(376,496))]==[(0,0,0),(255,255,255)]*2


def luminance(rgb):
    def linear(v):
        v /= 255
        return v / 12.92 if v <= .04045 else ((v + .055) / 1.055) ** 2.4
    return sum(weight * linear(value) for weight, value in zip((.2126, .7152, .0722), rgb[:3]))


def contrast(a, b):
    x, y = sorted((luminance(a), luminance(b)))
    return (y + .05) / (x + .05)


def composite_contrast():
    results = []
    for theme in ("dark", "light"):
        shot = OUT / f"contrast-{theme}.png"
        sized_run(specimen_script(theme), shot, wait=9000, ready=specimen_shown)
        img = Image.open(shot).convert("RGB")
        for row, tier in enumerate(("thin", "regular", "thick")):
            for col, ground in enumerate(("black", "white", "busy")):
                x, y = 24+col*360, 24+row*240  # material border-box origin
                ink, muted = img.getpixel((x+32,y+64)), img.getpixel((x+72,y+64))
                # Unoccupied interior pixels include the full directional fill, and the busy image
                # after WebKit's real blur/saturation/brightness rather than an assumed flat color.
                backgrounds = [img.getpixel((x+px,y+py)) for px in range(20,292,8) for py in (36,84,144,156,168)]
                primary = min(contrast(ink,bg) for bg in backgrounds)
                secondary = min(contrast(muted,bg) for bg in backgrounds)
                # Flat midpoint of the input's 1px left border, adjacent outer material and inner fill.
                # The material's 1px border offsets its absolutely positioned child's padding-box origin.
                edge = img.getpixel((x+21,y+112))
                control = min(contrast(edge,img.getpixel((x+19,y+112))), contrast(edge,img.getpixel((x+24,y+112))))
                result = dict(theme=theme,tier=tier,backdrop=ground,primary=round(primary,2),muted=round(secondary,2),control=round(control,2))
                results.append(result)
                print(f"{'PASS' if primary>=4.5 and secondary>=4.5 and control>=3 else 'FAIL'} composite {theme}/{tier}/{ground}: text {primary:.2f}, muted {secondary:.2f}, control {control:.2f}")
    (OUT / "contrast.json").write_text(json.dumps(results,indent=2)+"\n")
    return results


def resize_xvfb(width, height, stop):
    """Resize only the fixture window in the private test display, bypassing WM size hints."""
    lib = ctypes.CDLL("libX11.so.6")
    lib.XOpenDisplay.restype = ctypes.c_void_p
    lib.XResizeWindow.argtypes = [ctypes.c_void_p,ctypes.c_ulong,ctypes.c_uint,ctypes.c_uint]
    lib.XSync.argtypes = [ctypes.c_void_p,ctypes.c_int]
    lib.XCloseDisplay.argtypes = [ctypes.c_void_p]
    # The fixture can quit between a tree query and resize. Xlib's default BadWindow handler exits
    # the test process; this isolated helper treats that expected shutdown race as a no-op.
    error_handler_type=ctypes.CFUNCTYPE(ctypes.c_int,ctypes.c_void_p,ctypes.c_void_p)
    ignore_gone_window=error_handler_type(lambda _display,_event:0)
    lib.XSetErrorHandler.argtypes=[ctypes.c_void_p]
    lib.XSetErrorHandler.restype=ctypes.c_void_p
    previous_handler=lib.XSetErrorHandler(ctypes.cast(ignore_gone_window,ctypes.c_void_p))
    display = lib.XOpenDisplay(None)
    if not display:
        return
    try:
        while not stop.wait(.15):
            tree = subprocess.run(["xwininfo","-root","-tree"],capture_output=True,text=True).stdout
            for window in re.findall(r'(0x[0-9a-f]+) "PickerHub"',tree):
                info=subprocess.run(['xwininfo','-id',window],capture_output=True,text=True).stdout
                if 'Map State: IsViewable' not in info:continue
                lib.XResizeWindow(display,int(window,16),width,height)
                lib.XSync(display,False)
    finally:
        lib.XCloseDisplay(display)
        lib.XSetErrorHandler(previous_handler)


def window_image():
    """The fixture window's pixels on the X screen, or None while the app has no window yet."""
    place=fixture_window()
    if not place:return None
    x,y,width,height=place
    return ImageGrab.grab(xdisplay=os.environ['DISPLAY']).crop((x,y,x+width,y+height))


def native_capture(shot, errors, ready=None, within=None):
    """WebKit's snapshot API omits composited backdrop filters; capture displayed X11 pixels.

    With ready, the capture waits until ready(image) holds and the picture has stopped changing,
    instead of a fixed 4.8 s: a slow runner can still be applying the script's settings then.
    """
    try:
        if ready is None:
            time.sleep(4.8)  # QA script starts at 2.5s; capture after state changes and paint settle.
            image=window_image()
            if image is None:raise RuntimeError('Fixture window not found for native capture')
            image.save(shot)
            return
        deadline=time.monotonic()+within
        time.sleep(2.5)
        last=None
        while True:
            image=window_image()
            image=image.convert('RGB') if image is not None else None
            shown=image is not None and ready(image)
            if shown and last is not None and image.tobytes()==last.tobytes():
                image.save(shot)
                return
            last=image if shown else None
            if time.monotonic()>deadline:
                raise RuntimeError(f'{shot.name}: ' + ('the page never settled on what the capture waits for' if image is not None else 'fixture window not found for native capture'))
            time.sleep(.3)
    except Exception as error:
        errors.append(error)


def sized_run(script, shot=None, mobile=False, wait=1600, ready=None):
    stop = threading.Event()
    resize = threading.Thread(target=resize_xvfb,args=(390,844,stop),daemon=True) if mobile else None
    if resize:resize.start()
    errors=[]
    wait=max(wait,3500) if shot else wait
    # The app quits wait ms after the script, which starts at 2.5 s; a waiting capture gives up 1 s earlier.
    capture=threading.Thread(target=native_capture,args=(shot,errors,ready,1.5+wait/1000),daemon=True) if shot else None
    if capture:capture.start()
    try:
        # Keep the API snapshot as evidence of its missing compositor layer; the unsuffixed PNG is
        # the actual displayed image used for visual review and composite-contrast measurements.
        api_shot=shot.with_stem(shot.stem+'-webview') if shot else None
        output=run(script,api_shot,wait=wait)
        if capture:capture.join(timeout=3)
        if errors:raise errors[0]
        if mobile and shot and Image.open(shot).width!=390:
            raise AssertionError('Narrow native capture did not retain its 390px viewport')
        return output
    finally:
        stop.set()
        if resize:resize.join(timeout=2)
        if capture:capture.join(timeout=3)


def screenshots():
    viewport = sized_run('__pickerhub.report(JSON.stringify({width:innerWidth,height:innerHeight}));',mobile=True,wait=0)
    size = json.loads(viewport.strip().splitlines()[-1])
    if size['width'] != 390:
        raise AssertionError(f"Narrow viewport was not applied: {size}")
    print("PASS actual narrow WebKit viewport",size)
    for theme in ('dark','light'):
        for mobile in (False,True):
            mode='mobile' if mobile else 'desktop'
            for state in ('picker','overlay'):
                action="h.page(0);" if state=='picker' else "h.app.settingsOpen=true;"
                script=f'''(async()=>{{const h=__pickerhub; await h.language('en'); await h.theme('{theme}'); await h.setting('reduceMotion',true); await h.setting('fullGlass',true); {action}}})();'''
                path=OUT/f'{theme}-{mode}-{state}.png'
                sized_run(script,path,mobile=mobile,wait=1600)
                print('PASS screenshot',path.relative_to(ROOT))
    script="""(async()=>{const h=__pickerhub; await h.language('ar'); await h.theme('dark'); await h.setting('reduceMotion',true); await h.setting('fullGlass',true); h.page(0); await new Promise(r=>setTimeout(r,100)); const t=document.querySelector('.select .trigger'); window.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true})); t.focus(); t.click();})();"""
    sized_run(script,OUT/'dark-rtl-nested-dropdown.png')
    # A colored child in an actually pressed glass button must not be tinted by its moving sheen.
    script="""(async()=>{const h=__pickerhub;await h.theme('dark');await h.setting('reduceMotion',true);const button=document.createElement('button');button.className='pill';button.textContent='Glass';button.style.cssText='position:fixed;left:100px;top:100px;width:140px;height:40px;z-index:10000;padding-left:48px';const chip=document.createElement('span');chip.style.cssText='position:absolute;left:12px;top:8px;width:24px;height:24px;background:#3179c9';button.append(chip);MARK document.body.append(button);say(READY);await until(()=>button.matches(':hover'));say(HOVERED);await until(()=>button.matches(':active'));say(PRESSED);})();""".replace("MARK",MARK,1)
    stop=threading.Event()
    pointer=threading.Thread(target=point_and_press,args=(stop,),daemon=True);pointer.start()
    shot=OUT/'dark-interactive-pressed.png'
    try:
        sized_run(script,shot,wait=9000,ready=lambda image:said(image,PRESSED))
    finally:
        stop.set();pointer.join(timeout=2)
    pixel=Image.open(shot).convert('RGB').getpixel((125,121))
    if pixel!=(49,121,201):raise AssertionError(f'Interactive sheen tinted child swatch: {pixel}')
    print('PASS real pressed glass preserves the embedded exact-color swatch')


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--screens',action='store_true')
    parser.add_argument('--contrast-only',action='store_true')
    args=parser.parse_args()
    OUT.mkdir(parents=True,exist_ok=True)
    if not args.contrast_only:
        behavioral()
        pointer_states()
    ratios=composite_contrast()
    if args.screens:
        screenshots()
    failures=[r for r in ratios if r['primary']<4.5 or r['muted']<4.5 or r['control']<3]
    if failures:
        raise AssertionError(f'{len(failures)} rendered composite contrast failures; see {OUT / "contrast.json"}')


if __name__=='__main__':
    main()
