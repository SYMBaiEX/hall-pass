"""Compare named native captures locally. Copy only screenshots from smoke runs."""
import argparse
import json
from pathlib import Path
import re
import shutil


def collect(source, destination):
    destination.mkdir(parents=True, exist_ok=True)
    found = {}
    for image in sorted(source.glob("*.png")):
        match = re.fullmatch(r"mac-studio-(\d+x\d+)-([a-z0-9-]+)", image.stem)
        if match:
            size, name = match.groups()
        elif image.stem in {"guide-ink", "chat-writing", "chat-reply", "chat-effort-menu",
                            "mac-studio-short-drawer", "evergreen-home", "default-home"}:
            size, name = "Extra", image.stem.removeprefix("mac-studio-")
        else:
            continue
        target = destination / image.name
        if image.resolve() != target.resolve():
            shutil.copyfile(image, target)
        found.setdefault(name, {})[size] = f"{destination.name}/{target.name}"
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", type=Path, nargs="+")
    parser.add_argument("--before", type=Path)
    parser.add_argument("--out", type=Path, default=Path(".build/mac-gallery"))
    args = parser.parse_args()
    screens = {}
    for folder in args.captures:
        if not folder.is_dir():
            parser.error(f"Missing capture directory {folder}")
        for name, variants in collect(folder, args.out / "current").items():
            screens.setdefault(name, {}).update(variants)
    if not screens:
        parser.error("No Mac studio screenshots found")
    before = {}
    if args.before:
        before = collect(args.before, args.out / "before")
        if not before:
            parser.error("No baseline screenshots found")
    target = args.out / "index.html"
    target.write_text(PAGE.replace("__DATA__", json.dumps([screens, before])), encoding="utf-8")
    print(target.resolve())


PAGE = """<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>Hall Pass · Mac gallery</title>
<style>
*{box-sizing:border-box}body{background:#141414;color:#eee;margin:3vw;font:15px system-ui}
header,nav,main{display:flex;align-items:center;gap:12px;flex-wrap:wrap}
header{justify-content:space-between;margin-bottom:20px}h1{font-size:22px}
button,select{background:#282828;color:inherit;font:inherit;border:1px solid #545454;border-radius:8px;padding:7px 10px}
label{display:flex;gap:6px}main{align-items:start;justify-content:center;gap:2vw}
figure{margin:0;flex:1 1 min(420px,100%);max-width:var(--width,1500px)}
figcaption{color:#ccc;font-size:13px;margin-bottom:10px}img{width:100%;border-radius:10px;box-shadow:0 12px 28px #0004}
</style>
<header><h1>Hall Pass · Mac gallery</h1>
<nav><button id="prev" aria-label="Previous screen">←</button>
<select id="screenName" aria-label="Screen"></select>
<button id="next" aria-label="Next screen">→</button>
<select id="widthChoice" aria-label="Window size"></select>
<label><input type="checkbox" id="compare">Compare</label></nav></header>
<main aria-live="polite"></main>
<script>
const [screens,before]=__DATA__;
const screenPicker=document.querySelector('#screenName'), sizePicker=document.querySelector('#widthChoice');
const compare=document.querySelector('#compare'), main=document.querySelector('main');
for(const name of Object.keys(screens).sort()) screenPicker.add(new Option(name.replaceAll('-',' '),name));
if(screens['home-after-win']) screenPicker.value='home-after-win';
let preferred='1320x870';
function display(){
  const name=screenPicker.value, size=sizePicker.value, prior=before[name]?.[size];
  compare.disabled=!prior;
  main.replaceChildren();
  main.style.setProperty('--width',size==='Extra'?'1320px':size.split('x')[0]+'px');
  function show(title,src){
    const figure=document.createElement('figure'),caption=document.createElement('figcaption');
    caption.textContent=title+' · '+screenPicker.selectedOptions[0].text;
    const link=document.createElement('a'),image=new Image();
    link.href=image.src=src;image.alt=caption.textContent;
    link.append(image);figure.append(caption,link);main.append(figure);
  }
  if(prior && compare.checked) show('Before',prior);
  show('Current',screens[name][size]);
}
function pick(){
  const variants=Object.keys(screens[screenPicker.value]);
  sizePicker.replaceChildren(...variants.map(v=>new Option(v==='Extra'?'Capture size':v.replace('x',' × '),v)));
  if(variants.includes(preferred)) sizePicker.value=preferred;
  display();
}
function move(n){screenPicker.selectedIndex=(screenPicker.selectedIndex+n+screenPicker.length)%screenPicker.length;pick()}
document.querySelector('#prev').onclick=()=>move(-1);
document.querySelector('#next').onclick=()=>move(1);
screenPicker.onchange=pick;sizePicker.onchange=()=>{preferred=sizePicker.value;display()};compare.onchange=display;
pick();
</script></html>"""


if __name__ == "__main__":
    main()
