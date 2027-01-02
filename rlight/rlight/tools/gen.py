import re, sys, ast, glob
root = sys.argv[1]; out = sys.argv[2]
drv = {n: open(f"{root}/driver/razer{n}_driver.c").read() for n in ("kbd","mouse","accessory")}
ids = {}
names = {}
for f in glob.glob(f"{root}/driver/*_driver.h"):
    for m in re.finditer(r"#define (USB_DEVICE_ID_RAZER_\w+)\s+0x([0-9A-Fa-f]{4})", open(f).read()):
        ids[m[1]] = int(m[2], 16)
for s in drv.values():
    for m in re.finditer(r'case (USB_DEVICE_ID_\w+):\s*\n\s*device_type = "([^"]+)"', s):
        names[ids[m[1]]] = m[2]

def body(src, fn):
    m = re.search(r"^static ssize_t %s\(.*?^}" % fn, src, re.S | re.M)
    return m[0] if m else ""

def table(src, fn):
    """pid -> (builder, args, tid) з першого switch за usb_pid."""
    res, pids, cur, tid = {}, [], None, None
    text = body(src, fn)
    sw = re.search(r"switch \((device->usb_pid|device->usb_dev->descriptor\.idProduct)\)", text)
    if not sw: return res
    i = sw.start()
    depth = 0
    for line in text[i:].split("\n"):
        depth += line.count("{") - line.count("}")
        s = line.strip()
        m = re.match(r"case (USB_DEVICE_ID_\w+):", s)
        if m:
            pids.append(ids[m[1]]); continue
        m = re.search(r"request = (razer_\w+|get_razer_report)\((.*)\);", s)
        if m and (cur is None or "set_led_state" in cur[0]):
            cur = (m[1], m[2])
        elif m and "set_led_rgb" in cur[0]:
            cur = (m[1], m[2])
        m = re.search(r"transaction_id\.id = (0x\w+)", s)
        if m and tid is None: tid = int(m[1], 16)
        if s == "break;" and depth <= 1:
            if cur:
                for p in pids: res[p] = (cur[0], cur[1], 0xFF if tid is None else tid)
            pids, cur, tid = [], None, None
        if depth <= 0 and "}" in line: break
    return res

daemon = {}
for f in glob.glob(f"{root}/daemon/openrazer_daemon/hardware/*.py"):
    tree = ast.parse(open(f).read())
    classes = {n.name: n for n in tree.body if isinstance(n, ast.ClassDef)}
    def attr(c, a):
        for st in c.body:
            if isinstance(st, ast.Assign) and any(getattr(t, "id", None) == a for t in st.targets):
                if isinstance(st.value, ast.BinOp):  # Base.METHODS + [...]
                    left = st.value.left
                    base = attr(classes[left.value.id], a) if isinstance(left, ast.Attribute) and left.value.id in classes else []
                    try: return (base or []) + ast.literal_eval(st.value.right)
                    except Exception: return base
                try: return ast.literal_eval(st.value)
                except Exception: return None
        for b in c.bases:
            if getattr(b, "id", None) in classes:
                v = attr(classes[b.id], a)
                if v is not None: return v
        return None
    for name, c in classes.items():
        pid = attr(c, "USB_PID")
        if pid is None or name.startswith("_"): continue
        dims = attr(c, "MATRIX_DIMS") or [-1, -1]
        daemon[pid] = dict(cls=name, methods=set(attr(c, "METHODS") or []), dims=dims,
                           matrix=bool(attr(c, "HAS_MATRIX")), file=f.split("/")[-1])

def battery_tids(src):
    res, pids, tid = {}, [], None
    text = body(src, "razer_attr_read_charge_level")
    sw = text.find("switch (device->usb_pid)")
    for line in text[sw:].split("\n") if sw >= 0 else []:
        s = line.strip()
        m = re.match(r"case (USB_DEVICE_ID_\w+):", s)
        if m: pids.append(ids[m[1]])
        m = re.search(r"transaction_id\.id = (0x\w+)", s)
        if m: tid = int(m[1], 16)
        if s == "break;" and tid is not None:
            for x in pids: res[x] = tid
            pids, tid = [], None
    return res
BATTERY = {**battery_tids(drv["kbd"]), **battery_tids(drv["mouse"])}

LEDS = {"ZERO_LED":0,"SCROLL_WHEEL_LED":1,"BATTERY_LED":3,"LOGO_LED":4,"BACKLIGHT_LED":5,"RIGHT_SIDE_LED":0x10,"LEFT_SIDE_LED":0x11}
def led_of(args):
    for k, v in LEDS.items():
        if re.search(r"\b%s\b" % k, args): return v
    return 0
def proto(builder):
    if builder.startswith("razer_chroma_extended_matrix"): return "Extended"
    if builder.startswith("razer_chroma_standard_matrix"): return "Standard"
    return None

rows = []
for pid, d in sorted(daemon.items()):
    kind = {"keyboards.py":"Keyboard","mouse.py":"Mouse","headsets.py":"Headset"}.get(d["file"], "Accessory")
    key = {"Keyboard":"kbd","Mouse":"mouse"}.get(kind, "accessory")
    src = drv[key]
    name = names.get(pid) or "Razer " + re.sub(r"(?<=[a-z0-9])(?=[A-Z])", " ", d["cls"][5:])
    m = d["methods"]
    p, tid, leds = None, 0xFF, []
    if kind != "Headset":
        main = table(src, "razer_attr_write_matrix_effect_static")
        common = table(src, "razer_attr_write_matrix_effect_static_common") if key != "kbd" else {}
        if "set_static_effect" in m and pid in main:
            b, a, tid = main[pid]; p = proto(b)
            if p: leds = [led_of(a)]
        if not p and pid in common and proto(common[pid][0]):
            b, _, tid = common[pid]; p = proto(b)
            zones = [v for k, v in (("set_logo_static",4),("set_scroll_static",1),("set_backlight_static",5),("set_left_static",0x11),("set_right_static",0x10)) if k in m]
            leds = zones or [0]
    bright = "Brightness::None"
    override = None
    if pid == 0x0F19:  # Kraken Kitty Edition керується як аксесуар
        b, a, tid = table(drv["accessory"], "razer_attr_write_matrix_effect_static")[pid]
        p, leds, kind, key, src = "Extended", [0], "Headset", "accessory", drv["accessory"]
    ZONES = {"logo": 4, "scroll": 1, "backlight": 5}
    zones = [v for z, v in ZONES.items() if any(x.startswith("set_" + z + "_") for x in m)]
    if not p:
        if pid in (0x0016, 0x0029, 0x0013):
            p = "Unsupported"  # DeathAdder 3.5G, Orochi 2011: власні пакети
        elif kind == "Headset":
            p = "KrakenMono" if pid in (0x0501, 0x0506) else "Kraken"
            tid = 0x1741 if pid in (0x0510, 0x0520, 0x0527, 0x0560) else 0x15DE  # адреса кольору
        elif pid in (0x0050, 0x0053):
            p, tid, leds = "MouseExt", 0x3F, zones
        elif pid == 0x0067:
            p, tid, leds = "Trinity", 0x1F, [0]
        elif pid in (0x00D3, 0x00D4):
            p, tid, leds = "Mobile", 0x1F, [0]
        elif key == "mouse" and zones:
            rgb = any(x.endswith("_static") for x in m)
            p, tid, leds = ("Led" if rgb else "LedMono"), 0x3F, zones
        elif key == "kbd" and pid in table(src, "razer_attr_write_matrix_effect_static"):
            b, a, tid = table(src, "razer_attr_write_matrix_effect_static")[pid]
            if "set_led_effect" in b:
                p, leds = "LedMono", [led_of(a)]
        elif key == "kbd" and m & {"set_static_effect", "set_none_effect", "set_brightness", "set_pulsate_effect", "set_spectrum_effect"}:
            p, tid, leds = "LedMono", 0xFF, [5]
        if p in ("Led", "LedMono") and any(x.endswith("_brightness") for x in m):
            bright = f"Brightness::Standard({leds[0]}, 0x{tid:02X})"
        elif p == "MouseExt":
            bright = f"Brightness::Standard({leds[0]}, 0x{tid:02X})"
        if not p:
            p = "NoLight"
    if p in ("Extended", "Standard"):
        bt = table(src, "razer_attr_write_matrix_brightness")
        if pid in bt:
            b, a, t = bt[pid]
            if "extended_matrix_brightness" in b: bright = f"Brightness::Extended({led_of(a)}, 0x{t:02X})"
            elif "standard_set_led_brightness" in b: bright = f"Brightness::Standard({led_of(a)}, 0x{t:02X})"
            elif "blade_brightness" in b:
                bright = f"Brightness::Blade(0x{t:02X})" if "Blade" in name or "Book" in name else f"Brightness::Standard(5, 0x{t:02X})"
        elif p == "Extended":
            bright = f"Brightness::Extended({leds[0]}, 0x{tid:02X})"
    frame = "None"
    if p in ("Extended", "Standard") and d["matrix"]:
        ft = table(src, "razer_attr_write_matrix_custom_frame")
        if pid in ft:
            b, _, t = ft[pid]
            fp = proto(b.replace("_set_custom_frame", "_x")) if "set_custom_frame" in b else None
            r, c = d["dims"]
            if fp == p and r > 0 and 0 < c <= 25:
                frame = f"Some(0x{t:02X})"
    has = lambda *ks: any(k in m for k in ks)
    fx = [has("set_wave_effect","set_logo_wave","set_scroll_wave"),
          has("set_spectrum_effect","set_logo_spectrum","set_scroll_spectrum"),
          has("set_breath_single_effect","set_logo_breath_single","set_scroll_breath_single"),
          has("set_reactive_effect","set_logo_reactive","set_scroll_reactive"),
          has("set_starlight_single_effect")]
    flags = sum(1 << i for i, v in enumerate(fx) if v)
    r, c = d["dims"] if frame != "None" else (1, 1)
    rows.append(f'    Model {{ pid: 0x{pid:04X}, name: "{name}", kind: Kind::{kind}, proto: Proto::{p}, tid: 0x{tid:04X}, leds: &{leds or []}, brightness: {bright}, frame_tid: {frame}, rows: {r}, cols: {c}, battery: 0x{BATTERY.get(pid, 0):02X} }},')
open(out, "w").write("// Згенеровано з даних OpenRazer (gen.py). Не редагувати вручну.\nuse super::razer::{Brightness, Kind, Model, Proto};\n\n#[rustfmt::skip]\npub static MODELS: &[Model] = &[\n" + "\n".join(rows) + "\n];\n")
from collections import Counter
print(len(rows), Counter(re.search(r"proto: Proto::(\w+)", x)[1] for x in rows), Counter(("frame" if "frame_tid: Some" in x else "noframe") for x in rows))
for x in rows:
    if re.search(r"pid: 0x(0099|0084|0203|0C00|0241|0043)", x): print(x)
