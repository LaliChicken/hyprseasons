"""Generate hyprseasons.css: the seasonal art for Spotify, as inline SVG.

Run from the repo root:  python3 contrib/spicetify/gen_css.py contrib/spicetify/hyprseasons.css
The layout is seeded, so the same script gives the same CSS.
"""
import math
import random
import sys
from urllib.parse import quote

R = random.Random(7)


def svg(w, h, body, defs=""):
    s = f"<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}' viewBox='0 0 {w} {h}'>"
    if defs:
        s += f"<defs>{defs}</defs>"
    s += body + "</svg>"
    s = s.replace("%23", "#")
    return 'url("data:image/svg+xml,' + quote(s, safe="/:=' ;,-.()") + '")'


def spread(n, w, h, margin=10, min_d=None):
    """n points roughly evenly but randomly spread in a w x h tile."""
    min_d = min_d or math.sqrt(w * h / n) * 0.6
    pts = []
    tries = 0
    while len(pts) < n and tries < 5000:
        tries += 1
        p = (R.uniform(margin, w - margin), R.uniform(margin, h - margin))
        if all(math.dist(p, q) >= min_d for q in pts):
            pts.append(p)
    return pts


def sway(dx, dur, rot=None):
    """SMIL: drift side to side (and optionally tumble)."""
    b = R.uniform(-dur, 0)
    a = (
        f"<animateTransform attributeName='transform' type='translate' additive='sum' "
        f"values='0 0;{dx:.0f} 0;0 0' dur='{dur:.1f}s' begin='{b:.1f}s' repeatCount='indefinite'/>"
    )
    if rot:
        a += (
            f"<animateTransform attributeName='transform' type='rotate' additive='sum' "
            f"values='0;{rot};0' dur='{dur * 0.7:.1f}s' begin='{b:.1f}s' repeatCount='indefinite'/>"
        )
    return a


def blink(dur, lo=0.08, hi=1.0):
    b = R.uniform(-dur, 0)
    on = R.uniform(0.15, 0.3)
    return (
        f"<animate attributeName='opacity' values='{lo};{lo};{hi};{lo}' "
        f"keyTimes='0;{1 - on:.2f};{1 - on / 2:.2f};1' dur='{dur:.1f}s' begin='{b:.1f}s' repeatCount='indefinite'/>"
    )


# ───────────── shapes ─────────────

def flake_crystal(x, y, r, c, op):
    arms = ""
    for k in range(6):
        a = math.pi / 3 * k
        ex, ey = x + r * math.cos(a), y + r * math.sin(a)
        arms += f"M{x:.1f} {y:.1f}L{ex:.1f} {ey:.1f}"
        for t in (0.55,):
            bx, by = x + r * t * math.cos(a), y + r * t * math.sin(a)
            for s in (-1, 1):
                aa = a + s * 0.7
                arms += f"M{bx:.1f} {by:.1f}l{r * 0.32 * math.cos(aa):.1f} {r * 0.32 * math.sin(aa):.1f}"
    return f"<path d='{arms}' stroke='{c}' stroke-width='{max(1.0, r / 5):.1f}' stroke-linecap='round' fill='none' opacity='{op}'/>"


def leaf_path(s):
    # a pointed oval leaf with a midrib, centred on 0,0, length 2s
    return (
        f"M0 {-s:.1f}C{s * 0.75:.1f} {-s * 0.5:.1f} {s * 0.6:.1f} {s * 0.6:.1f} 0 {s:.1f}"
        f"C{-s * 0.6:.1f} {s * 0.6:.1f} {-s * 0.75:.1f} {-s * 0.5:.1f} 0 {-s:.1f}Z"
    )


def maple(s):
    # five-lobed maple-ish leaf, centred, radius ~s
    pts = []
    for k in range(10):
        a = -math.pi / 2 + k * math.pi / 5
        rr = s if k % 2 == 0 else s * 0.45
        if k in (4, 6):
            rr = s * 0.8 if k % 2 == 0 else rr
        pts.append((rr * math.cos(a), rr * math.sin(a)))
    d = "M" + "L".join(f"{x:.1f} {y:.1f}" for x, y in pts) + "Z"
    return d + f"M0 0L0 {s * 1.3:.1f}"


def petal(s):
    # sakura petal with the little notch at the tip
    return (
        f"M0 {s:.1f}C{-s * 0.9:.1f} {s * 0.3:.1f} {-s * 0.7:.1f} {-s * 0.8:.1f} {-s * 0.18:.1f} {-s:.1f}"
        f"L0 {-s * 0.72:.1f}L{s * 0.18:.1f} {-s:.1f}"
        f"C{s * 0.7:.1f} {-s * 0.8:.1f} {s * 0.9:.1f} {s * 0.3:.1f} 0 {s:.1f}Z"
    )


def blossom(x, y, s, c, centre="#ffe08a"):
    p = petal(s * 0.55)
    g = "".join(
        f"<path d='{p}' fill='{c}' transform='rotate({k * 72}) translate(0 {-s * 0.5:.1f})'/>" for k in range(5)
    )
    return f"<g transform='translate({x:.1f} {y:.1f})'>{g}<circle r='{s * 0.18:.1f}' fill='{centre}'/></g>"


# ───────────── particle tiles ─────────────

def snow(size, n, near):
    body = ""
    for (x, y) in spread(n, size, size):
        if near and R.random() < 0.45:
            r = R.uniform(5, 8)
            inner = flake_crystal(0, 0, r, "#ffffff", round(R.uniform(0.7, 0.95), 2))
            body += (
                f"<g transform='translate({x:.0f} {y:.0f})'><g>{inner}"
                f"<animateTransform attributeName='transform' type='rotate' values='0;360' "
                f"dur='{R.uniform(10, 18):.0f}s' repeatCount='indefinite'/></g>{sway(R.uniform(10, 22), R.uniform(4, 7))}</g>"
            )
        else:
            r = R.uniform(2.4, 4.2) if near else R.uniform(1.1, 2.2)
            body += (
                f"<g transform='translate({x:.0f} {y:.0f})'><circle r='{r:.1f}' fill='url(%23f)' "
                f"opacity='{R.uniform(0.55, 0.95):.2f}'/>{sway(R.uniform(6, 16), R.uniform(3.5, 7))}</g>"
            )
    defs = ("<radialGradient id='f'><stop offset='0' stop-color='%23fff'/>"
            "<stop offset='.6' stop-color='%23f2f8ff'/><stop offset='1' stop-color='%23d8ecff' stop-opacity='0'/></radialGradient>")
    return svg(size, size, body.replace("#", "%23").replace("%2523", "%23"), defs)


def rain(w, h, n, near):
    body = ""
    for (x, y) in spread(n, w, h, min_d=18):
        ln = R.uniform(26, 40) if near else R.uniform(14, 24)
        sw = R.uniform(2.0, 2.6) if near else R.uniform(1.2, 1.6)
        # a thin streak, fading in from the top, with a rounded head
        body += (
            f"<path d='M{x:.1f} {y:.1f}L{x + sw / 2:.2f} {y + ln:.1f}"
            f"A{sw / 2:.2f} {sw / 2:.2f} 0 0 1 {x - sw / 2:.2f} {y + ln:.1f}Z' fill='url(%23g)'/>"
        )
    defs = ("<linearGradient id='g' x1='0' y1='0' x2='0' y2='1'>"
            "<stop offset='0' stop-color='%23cdd6f4' stop-opacity='0'/>"
            "<stop offset='1' stop-color='%23e3e9ff' stop-opacity='1'/></linearGradient>")
    return svg(w, h, body, defs)


LEAVES = ["#fe8019", "#fabd2f", "#d65d0e", "#cc241d", "#e78a4e", "#b8bb26", "#a87b4f"]


def leaves(size, n, near):
    body = ""
    for (x, y) in spread(n, size, size):
        s = R.uniform(8, 12) if near else R.uniform(4.5, 6.5)
        c = R.choice(LEAVES)
        if R.random() < 0.5:
            shape = f"<path d='{maple(s)}' fill='{c}' stroke='{c}' stroke-width='1' stroke-linejoin='round'/>"
        else:
            shape = (f"<path d='{leaf_path(s)}' fill='{c}'/>"
                     f"<path d='M0 {-s * 0.8:.1f}L0 {s * 1.2:.1f}' stroke='%23000' stroke-opacity='.25' stroke-width='.8'/>")
        rot = R.uniform(0, 360)
        spin = R.choice([-1, 1]) * R.uniform(40, 120)
        body += (
            f"<g transform='translate({x:.0f} {y:.0f})'><g transform='rotate({rot:.0f})'>{shape}"
            f"<animateTransform attributeName='transform' type='rotate' values='{rot:.0f};{rot + spin:.0f};{rot:.0f}' "
            f"dur='{R.uniform(3, 6):.1f}s' repeatCount='indefinite'/></g>{sway(R.uniform(12, 30), R.uniform(4, 8))}</g>"
        )
    return svg(size, size, body.replace("#", "%23").replace("%2523", "%23"))


PETALS = ["#ffd1dc", "#ffb7c9", "#fbe4ea", "#ff9eb8", "#fff2f5", "#ffc8dd"]


def petals(size, n, near):
    body = ""
    for (x, y) in spread(n, size, size):
        c = R.choice(PETALS)
        if near and R.random() < 0.2:
            shape = blossom(0, 0, R.uniform(9, 12), c)
        else:
            s = R.uniform(5.5, 8) if near else R.uniform(3, 4.6)
            shape = f"<path d='{petal(s)}' fill='{c}'/>"
        rot = R.uniform(0, 360)
        spin = R.choice([-1, 1]) * R.uniform(60, 160)
        body += (
            f"<g transform='translate({x:.0f} {y:.0f})'><g transform='rotate({rot:.0f})'>{shape}"
            f"<animateTransform attributeName='transform' type='rotate' values='{rot:.0f};{rot + spin:.0f};{rot:.0f}' "
            f"dur='{R.uniform(3, 6):.1f}s' repeatCount='indefinite'/></g>{sway(R.uniform(14, 34), R.uniform(4, 8))}</g>"
        )
    return svg(size, size, body.replace("#", "%23").replace("%2523", "%23"))


def fireflies(size, n, near):
    body = ""
    for (x, y) in spread(n, size, size):
        r = R.uniform(10, 15) if near else R.uniform(6, 9)
        body += (
            f"<g transform='translate({x:.0f} {y:.0f})' opacity='.1'>"
            f"<circle r='{r:.1f}' fill='url(%23ff)'/><circle r='{r * 0.18:.1f}' fill='%23fbffd6'/>"
            f"{blink(R.uniform(2.5, 5.5))}"
            f"<animateTransform attributeName='transform' type='translate' additive='sum' "
            f"values='0 0;{R.uniform(-14, 14):.0f} {R.uniform(-10, 10):.0f};0 0' dur='{R.uniform(5, 9):.1f}s' "
            f"begin='{R.uniform(-9, 0):.1f}s' repeatCount='indefinite'/></g>"
        )
    defs = ("<radialGradient id='ff'><stop offset='0' stop-color='%23f4ffb0'/>"
            "<stop offset='.35' stop-color='%23e6ff8a' stop-opacity='.75'/>"
            "<stop offset='1' stop-color='%23c8ff5a' stop-opacity='0'/></radialGradient>")
    return svg(size, size, body, defs)


def spray(size, n, near):
    """Sea-spray glints twinkling on the breeze, and the odd blown sand grain."""
    body = ""
    for (x, y) in spread(n, size, size):
        if R.random() < 0.35:
            r = R.uniform(1.2, 2.0) if near else R.uniform(0.7, 1.2)
            body += (f"<circle cx='{x:.0f}' cy='{y:.0f}' r='{r:.1f}' fill='%23c99a5b' "
                     f"opacity='{R.uniform(0.6, 0.9):.2f}'/>")
            continue
        s = R.uniform(4, 6.5) if near else R.uniform(2.4, 3.6)
        # turquoise, so they show on the light sea-glass palette
        c = R.choice(["%2304a5e5", "%2320b2c2", "%2347bfd0"])
        body += (f"<g transform='translate({x:.0f} {y:.0f})'>"
                 f"<circle r='{s * 1.4:.1f}' fill='{c}' opacity='.14'/>"
                 f"<path d='M0 {-s:.1f}L{s * .22:.2f} 0L0 {s:.1f}L{-s * .22:.2f} 0Z"
                 f"M{-s:.1f} 0L0 {s * .22:.2f}L{s:.1f} 0L0 {-s * .22:.2f}Z' fill='{c}'>"
                 f"{blink(R.uniform(2, 4.5), .15, 1)}</path>"
                 f"{sway(R.uniform(4, 10), R.uniform(3, 6))}</g>")
    return svg(size, size, body)


def bubbles(size, n, near):
    """Bubbles wobbling up, outlined in blue so they show on a light palette."""
    body = ""
    for (x, y) in spread(n, size, size, margin=14):
        r = R.uniform(6, 11) if near else R.uniform(2.4, 5)
        dur = R.uniform(1.6, 3)
        body += (f"<g transform='translate({x:.0f} {y:.0f})'><g>"
                 f"<circle r='{r:.1f}' fill='url(%23b)' stroke='%2348aedd' stroke-width='{max(.9, r / 8):.1f}' stroke-opacity='.8'/>"
                 f"<ellipse cx='{-r * .36:.1f}' cy='{-r * .42:.1f}' rx='{r * .28:.1f}' ry='{r * .16:.1f}' fill='%23ffffff' transform='rotate(-35)'/>"
                 f"<animateTransform attributeName='transform' type='scale' values='1.05 .95;.95 1.05;1.05 .95' dur='{dur:.1f}s' repeatCount='indefinite'/></g>"
                 f"{sway(R.uniform(8, 20), R.uniform(3, 6))}</g>")
    defs = ("<radialGradient id='b' cx='.4' cy='.35' r='.75'><stop offset='0' stop-color='%23ffffff' stop-opacity='.75'/>"
            "<stop offset='.65' stop-color='%23a8e4fb' stop-opacity='.3'/><stop offset='1' stop-color='%23a98cf0' stop-opacity='.45'/></radialGradient>")
    return svg(size, size, body, defs)


def fluff(size, n, near):
    """Dandelion seeds floating down, with the odd wisp of hay. Fluff is white
    over a soft grey-green shade, so it shows on a cream palette."""
    body = ""
    for k, (x, y) in enumerate(spread(n, size, size, margin=14)):
        if k % 4 == 3:
            ln, bend = R.uniform(9, 14) * (1 if near else .65), R.uniform(-3, 3)
            rot = R.uniform(0, 360)
            body += (f"<g transform='translate({x:.0f} {y:.0f})'><path d='M{-ln:.1f} 0Q0 {bend:.1f} {ln:.1f} 0' "
                     f"stroke='{R.choice(['#e0ad3c', '#ecc766', '#cf9a35'])}' stroke-width='{1.7 if near else 1.1}' stroke-linecap='round' fill='none'>"
                     f"<animateTransform attributeName='transform' type='rotate' values='{rot:.0f};{rot + 150:.0f};{rot:.0f}' dur='{R.uniform(5, 9):.1f}s' repeatCount='indefinite'/></path>"
                     f"{sway(R.uniform(12, 30), R.uniform(4, 8))}</g>")
            continue
        r = R.uniform(8, 11) if near else R.uniform(4.5, 6.5)
        rays = tips = ""
        for j in range(9):
            a = math.pi + (j + .5) / 9 * math.pi
            rr = r * (1.05 if j % 2 else .92)
            tx, ty = math.cos(a) * rr, math.sin(a) * rr * .85
            rays += f"M0 0L{tx:.1f} {ty:.1f}"
            tips += f"<circle cx='{tx:.1f}' cy='{ty:.1f}' r='{r * .13:.1f}'/>"
        tilt = R.uniform(6, 14)
        body += (f"<g transform='translate({x:.0f} {y:.0f})'><g>"
                 f"<ellipse cy='{-r * .4:.1f}' rx='{r * 1.2:.1f}' ry='{r * .85:.1f}' fill='url(#fl)'/>"
                 f"<path d='{rays}' stroke='#ffffff' stroke-width='{r * .11:.1f}'/><g fill='#ffffff'>{tips}</g>"
                 f"<path d='M0 0V{r:.1f}' stroke='#a08a5e' stroke-width='{r * .1:.1f}'/>"
                 f"<ellipse cy='{r * 1.15:.1f}' rx='{r * .13:.1f}' ry='{r * .28:.1f}' fill='#805c38'/>"
                 f"<animateTransform attributeName='transform' type='rotate' values='{-tilt:.0f};{tilt:.0f};{-tilt:.0f}' dur='{R.uniform(4, 7):.1f}s' "
                 f"begin='{R.uniform(-7, 0):.1f}s' repeatCount='indefinite'/></g>{sway(R.uniform(16, 36), R.uniform(5, 9))}</g>")
    defs = ("<radialGradient id='fl'><stop offset='0' stop-color='#8f9c78' stop-opacity='.6'/>"
            "<stop offset='.6' stop-color='#8f9c78' stop-opacity='.35'/><stop offset='1' stop-color='#8f9c78' stop-opacity='0'/></radialGradient>")
    return svg(size, size, body, defs)


# ───────────── garlands (hang under the top bar) ─────────────

def garland_winter():
    w, h = 260, 34
    # snow cap along the top, icicles hanging under it
    cap = f"M0 0H{w}V7"
    x = w
    while x > 0:
        nx = max(0, x - R.uniform(18, 34))
        cap += f"Q{(x + nx) / 2:.0f} {R.uniform(11, 15):.0f} {nx:.0f} 7"
        x = nx
    cap += "Z"
    ice = ""
    x = 6
    while x < w - 6:
        ln = R.choice([8, 10, 13, 17, 22, 26])
        wd = R.uniform(4, 7)
        ice += f"<path d='M{x:.0f} 6L{x + wd:.0f} 6L{x + wd / 2:.1f} {6 + ln}Z' fill='url(%23i)'/>"
        if ln > 15 and R.random() < 0.6:
            b = R.uniform(-6, 0)
            ice += (f"<circle cx='{x + wd / 2:.1f}' cy='{6 + ln}' r='1.6' fill='%23e8f6ff'>"
                    f"<animate attributeName='cy' values='{6 + ln};{6 + ln};{h}' keyTimes='0;.8;1' dur='6s' begin='{b:.1f}s' repeatCount='indefinite'/>"
                    f"<animate attributeName='opacity' values='0;1;0' keyTimes='0;.8;1' dur='6s' begin='{b:.1f}s' repeatCount='indefinite'/></circle>")
        x += wd + R.uniform(3, 9)
    spark = ""
    for _ in range(3):
        sx, sy = R.uniform(10, w - 10), R.uniform(2, 6)
        spark += (f"<path d='M{sx:.0f} {sy - 3:.0f}L{sx + .8:.1f} {sy:.0f}L{sx:.0f} {sy + 3:.0f}L{sx - .8:.1f} {sy:.0f}Z"
                  f"M{sx - 3:.0f} {sy:.0f}L{sx:.0f} {sy + .8:.1f}L{sx + 3:.0f} {sy:.0f}L{sx:.0f} {sy - .8:.1f}Z' fill='%23fff'>"
                  f"{blink(R.uniform(2, 4), 0, 1)}</path>")
    defs = ("<linearGradient id='i' x1='0' y1='0' x2='0' y2='1'><stop offset='0' stop-color='%23e5f4ff'/>"
            "<stop offset='1' stop-color='%2388c0d0' stop-opacity='.35'/></linearGradient>")
    return svg(w, h, ice + f"<path d='{cap}' fill='%23f4f9ff'/>" + spark, defs), h


def sag_string(w, sag, y0, colour, width=1.2):
    return f"<path d='M0 {y0}Q{w / 2} {y0 + sag * 2} {w} {y0}' stroke='{colour}' stroke-width='{width}' fill='none'/>"


def on_string(w, sag, y0, t):
    """Point on the sagging string at fraction t."""
    # quadratic bezier with control at (w/2, y0+2*sag)
    x = w * t
    y = (1 - t) ** 2 * y0 + 2 * (1 - t) * t * (y0 + sag * 2) + t * t * y0
    return x, y


def garland_rain():
    w, h = 240, 34
    body = sag_string(w, 6, 3, "%23a6adc8", 1)
    for k, t in enumerate([0.12, 0.32, 0.52, 0.72, 0.9]):
        x, y = on_string(w, 6, 3, t)
        if k % 2 == 0:
            # a little cloud charm with a drip
            body += (f"<g transform='translate({x:.1f} {y + 7:.1f})'>"
                     f"<path d='M-9 3a4 4 0 0 1 1-8a6 6 0 0 1 11-1a4.5 4.5 0 0 1 6 5a3 3 0 0 1-1 6H-6a3 3 0 0 1-3-2Z' fill='%23cdd6f4'/>"
                     f"<circle cx='-3' cy='1' r='.9' fill='%23313244'/><circle cx='3' cy='1' r='.9' fill='%23313244'/>"
                     f"<path d='M-1.5 3.5q1.5 1.2 3 0' stroke='%23313244' stroke-width='.7' fill='none'/>"
                     f"<path d='M0 9q-2 3 0 4q2-1 0-4Z' fill='%2389dceb'>"
                     f"<animateTransform attributeName='transform' type='translate' values='0 0;0 0;0 12' keyTimes='0;.7;1' dur='{R.uniform(2.5, 4):.1f}s' repeatCount='indefinite'/>"
                     f"<animate attributeName='opacity' values='1;1;0' keyTimes='0;.7;1' dur='{R.uniform(2.5, 4):.1f}s' repeatCount='indefinite'/></path></g>")
        else:
            body += (f"<path d='M{x:.1f} {y:.1f}v3' stroke='%23a6adc8' stroke-width='.8'/>"
                     f"<path d='M{x:.1f} {y + 3:.1f}q-4.5 6 0 9q4.5-3 0-9Z' fill='%23b4befe'/>"
                     f"<path d='M{x - 1.3:.1f} {y + 8:.1f}q.3-1.5 1.3-2.6' stroke='%23fff' stroke-width='.8' fill='none' opacity='.7'/>")
    return svg(w, h, body), h


def garland_autumn():
    w, h = 220, 36
    body = sag_string(w, 6, 3, "%238f6a45", 1.3)
    for t in [0.08, 0.25, 0.42, 0.58, 0.75, 0.92]:
        x, y = on_string(w, 6, 3, t)
        c = R.choice(LEAVES).replace("#", "%23")
        s = R.uniform(7, 9)
        shape = (f"<path d='{maple(s)}' fill='{c}' stroke='{c}' stroke-width='1' stroke-linejoin='round'/>"
                 if R.random() < 0.6 else f"<path d='{leaf_path(s)}' fill='{c}'/>")
        swing = R.uniform(8, 16)
        body += (f"<g transform='translate({x:.1f} {y:.1f})'><g>"
                 f"<path d='M0 0v4' stroke='%238f6a45' stroke-width='.8'/>"
                 f"<g transform='translate(0 {4 + s:.1f}) rotate(180)'>{shape}</g>"
                 f"<animateTransform attributeName='transform' type='rotate' values='{-swing:.0f};{swing:.0f};{-swing:.0f}' "
                 f"dur='{R.uniform(3, 5):.1f}s' begin='{R.uniform(-5, 0):.1f}s' repeatCount='indefinite'/></g></g>")
    return svg(w, h, body), h


def garland_spring():
    w, h = 230, 34
    body = sag_string(w, 6, 3, "%239b6b5a", 1.3)
    for k, t in enumerate([0.1, 0.27, 0.44, 0.61, 0.78, 0.94]):
        x, y = on_string(w, 6, 3, t)
        if k % 3 == 1:
            body += (f"<path d='M{x:.1f} {y:.1f}c3 2 6 2 8-1c-3-2-6-2-8 1Z' fill='%2398c379'/>")
        else:
            body += blossom(x, y + 2, R.uniform(8, 10), R.choice(PETALS).replace("#", "%23"), "%23ffd37a")
    return svg(w, h, body), h


def garland_night():
    w, h = 200, 34
    body = sag_string(w, 7, 3, "%233b3552", 1.2)
    colours = ["%23f6c177", "%23c4a7e7", "%239ccfd8", "%23ebbcba", "%23f6c177"]
    for k, t in enumerate([0.1, 0.3, 0.5, 0.7, 0.9]):
        x, y = on_string(w, 7, 3, t)
        c = colours[k]
        body += (f"<g transform='translate({x:.1f} {y:.1f})'>"
                 f"<rect x='-1.6' y='0' width='3.2' height='3' rx='.6' fill='%2356526e'/>"
                 f"<circle cy='{7.5:.1f}' r='9' fill='{c}' opacity='.25'>{blink(R.uniform(2.5, 4.5), .08, .45)}</circle>"
                 f"<ellipse cy='7' rx='3' ry='4.2' fill='{c}'>{blink(R.uniform(2.5, 4.5), .55, 1)}</ellipse></g>")
    for _ in range(2):
        sx, sy = R.uniform(10, w - 10), R.uniform(20, 30)
        body += (f"<path d='M{sx:.0f} {sy - 3.5:.1f}L{sx + 1:.0f} {sy:.0f}L{sx:.0f} {sy + 3.5:.1f}L{sx - 1:.0f} {sy:.0f}Z"
                 f"M{sx - 3.5:.1f} {sy:.0f}L{sx:.0f} {sy + 1:.0f}L{sx + 3.5:.1f} {sy:.0f}L{sx:.0f} {sy - 1:.0f}Z' fill='%23f6c177'>"
                 f"{blink(R.uniform(3, 6), 0, .9)}</path>")
    return svg(w, h, body), h


def garland_beach():
    w, h = 220, 34
    body = sag_string(w, 6, 3, "%23c79b6a", 1.2)
    flags = ["%2304a5e5", "%23fe7a5c", "%23f9d56e", "%23ffffff", "%2340c9c0"]
    ts = [0.06, 0.2, 0.34, 0.48, 0.62, 0.76, 0.9]
    for k, t in enumerate(ts):
        x, y = on_string(w, 6, 3, t)
        c = flags[k % len(flags)]
        swing = R.uniform(4, 9)
        if k == 3:
            # a little scallop shell charm
            body += (f"<g transform='translate({x:.1f} {y:.1f})'><g>"
                     f"<path d='M0 0v3' stroke='%23c79b6a' stroke-width='.8'/>"
                     f"<path d='M-5 9a5 5 0 0 1 10 0L0 12Z' fill='%23ffc9be'/>"
                     f"<path d='M0 12L-3 5.5M0 12L0 4M0 12L3 5.5' stroke='%23e8958a' stroke-width='.7'/>"
                     f"<animateTransform attributeName='transform' type='rotate' values='{-swing:.0f};{swing:.0f};{-swing:.0f}' "
                     f"dur='{R.uniform(3, 5):.1f}s' begin='{R.uniform(-5, 0):.1f}s' repeatCount='indefinite'/></g></g>")
            continue
        body += (f"<g transform='translate({x:.1f} {y:.1f})'><g>"
                 f"<path d='M-5 0H5L0 12Z' fill='{c}' stroke='%23000' stroke-opacity='.12' stroke-width='.6'/>"
                 f"<animateTransform attributeName='transform' type='rotate' values='{-swing:.0f};{swing:.0f};{-swing:.0f}' "
                 f"dur='{R.uniform(2.5, 4):.1f}s' begin='{R.uniform(-4, 0):.1f}s' repeatCount='indefinite'/></g></g>")
    return svg(w, h, body), h


def sea_star(s):
    pts = []
    for k in range(10):
        a = -math.pi / 2 + k * math.pi / 5
        rr = s if k % 2 == 0 else s * 0.5
        pts.append(f"{rr * math.cos(a):.1f} {rr * math.sin(a):.1f}")
    return "M" + "L".join(pts) + "Z"


def twig(c, s=1.0):
    """A sprig of branching coral, growing up from 0,0."""
    return (f"<path transform='scale({s:.2f})' d='M0 0V-6M0-4L-4-8V-11M-4-8L-7-9.500M0-6L3.5-9.500V-13M3.5-9.500L7-10.5' "
            f"stroke='{c}' stroke-width='2.4' stroke-linecap='round' stroke-linejoin='round' fill='none'/>")


def garland_reef():
    w, h = 240, 34
    body = sag_string(w, 6, 3, "%235fb6a8", 1.4)
    # kelp leaves along the string, with corals, shells, pearls and stars
    for t in (0.02, 0.17, 0.33, 0.49, 0.65, 0.81, 0.97):
        x, y = on_string(w, 6, 3, t)
        body += f"<path d='M{x:.1f} {y:.1f}q4 1 5 6q-5-1-5-6Z' fill='%2354c2a4'/>"
    charms = ["coral", "pearl", "shell", "star", "coral", "pearl"]
    for k, t in enumerate([0.09, 0.25, 0.41, 0.57, 0.73, 0.89]):
        x, y = on_string(w, 6, 3, t)
        swing = R.uniform(5, 11)
        what = charms[k]
        if what == "coral":
            c = "%23ff6f86" if k == 0 else "%23a98cf0"
            shape = f"<g transform='translate(0 3) rotate(180)'>{twig(c)}</g>"
        elif what == "pearl":
            shape = ("<path d='M0 0v5' stroke='%235fb6a8' stroke-width='.8'/><circle cy='8' r='3.4' fill='%23fff6fb' stroke='%23c9a9d8' stroke-width='.8'/>"
                     "<circle cx='-1.1' cy='6.9' r='.9' fill='%23ffffff'/>")
        elif what == "shell":
            shape = ("<path d='M0 0v3' stroke='%235fb6a8' stroke-width='.8'/><path d='M-6.5 10a6.5 6.5 0 0 1 13 0L0 14Z' fill='%23ffb3c4'/>"
                     "<path d='M0 14L-4 6M0 14L0 4M0 14L4 6' stroke='%23e5758f' stroke-width='.8'/>")
        else:
            shape = (f"<path d='M0 0v3' stroke='%235fb6a8' stroke-width='.8'/><path transform='translate(0 9)' d='{sea_star(6.5)}' "
                     "fill='%23ffa25e' stroke='%23ffa25e' stroke-width='1.5' stroke-linejoin='round'/>")
        body += (f"<g transform='translate({x:.1f} {y:.1f})'><g>{shape}"
                 f"<animateTransform attributeName='transform' type='rotate' values='{-swing:.0f};{swing:.0f};{-swing:.0f}' "
                 f"dur='{R.uniform(3.5, 5.5):.1f}s' begin='{R.uniform(-5, 0):.1f}s' repeatCount='indefinite'/></g></g>")
    return svg(w, h, body), h


# ───────────── ground strips (on top of the player bar) ─────────────

def daisy(s, petal_c="#ffffff", centre="#f7b733"):
    return ("".join(f"<ellipse cy='{-s * .62:.1f}' rx='{s * .24:.1f}' ry='{s * .42:.1f}' fill='{petal_c}' transform='rotate({k * 45})'/>" for k in range(8))
            + f"<circle r='{s * .32:.1f}' fill='{centre}'/>")


def garland_country():
    """Gingham bunting on garden twine, with a sunflower in the middle."""
    w, h = 252, 34
    body = sag_string(w, 6, 3, "#a9834f", 1.3)
    cloths = ["r", "y", "g", None, "g", "r", "y"]
    for k, t in enumerate([0.06, 0.2, 0.34, 0.49, 0.64, 0.78, 0.92]):
        x, y = on_string(w, 6, 3, t)
        swing = R.uniform(4, 8)
        turn = (f"<animateTransform attributeName='transform' type='rotate' values='{-swing:.0f};{swing:.0f};{-swing:.0f}' "
                f"dur='{R.uniform(3, 5):.1f}s' begin='{R.uniform(-5, 0):.1f}s' repeatCount='indefinite'/>")
        if cloths[k] is None:
            rays = "".join(f"<ellipse cy='-5.6' rx='1.7' ry='3.2' fill='{['#f5b51e', '#ffd04a'][j % 2]}' transform='rotate({j * 30})'/>" for j in range(12))
            art = f"<g transform='translate(0 7)'>{rays}<circle r='4' fill='#7a4a22'/><circle r='2.2' fill='#5c3516'/></g>"
        else:
            art = (f"<path d='M-8 0H8L0 16Z' fill='#fffdf4'/><path d='M-8 0H8L0 16Z' fill='url(#{cloths[k]})'/>"
                   "<path d='M-8 0H8L0 16Z' fill='none' stroke='#453f2c' stroke-opacity='.28' stroke-width='.7'/>")
        body += f"<g transform='translate({x:.1f} {y:.1f})'><g>{art}{turn}</g></g>"
    defs = "".join(f"<pattern id='{i}' width='5' height='5' patternUnits='userSpaceOnUse'>"
                   f"<path d='M0 0H2.5V5H0ZM0 0H5V2.5H0Z' fill='{c}' fill-opacity='.55'/></pattern>"
                   for i, c in [("r", "#e0483e"), ("y", "#f0a91c"), ("g", "#5d9c2a")])
    return svg(w, h, body, defs), h


def drift_winter():
    w, h = 300, 16
    d = f"M0 {h}"
    x = 0
    while x < w:
        nx = min(w, x + R.uniform(30, 70))
        d += f"Q{(x + nx) / 2:.0f} {R.uniform(1, 7):.0f} {nx:.0f} {R.uniform(9, 12) if nx < w else 10:.0f}"
        x = nx
    d = f"M0 10" + d[len(f"M0 {h}"):] + f"V{h}H0Z"
    spark = ""
    for _ in range(4):
        sx, sy = R.uniform(8, w - 8), R.uniform(8, 13)
        spark += f"<circle cx='{sx:.0f}' cy='{sy:.0f}' r='1' fill='%23fff'>{blink(R.uniform(2, 4), 0, 1)}</circle>"
    defs = ("<linearGradient id='d' x1='0' y1='0' x2='0' y2='1'><stop offset='0' stop-color='%23fbfdff'/>"
            "<stop offset='1' stop-color='%23c9dcef'/></linearGradient>")
    return svg(w, h, f"<path d='{d}' fill='url(%23d)'/>" + spark, defs), h


def drift_rain():
    w, h = 260, 14
    body = (f"<path d='M0 9Q32 6 65 9T130 9T195 9T260 9V14H0Z' fill='%2389b4fa' opacity='.45'/>"
            f"<path d='M0 10Q32 8 65 10T130 10T195 10T260 10' stroke='%23b4befe' stroke-width='1.2' fill='none' opacity='.8'/>")
    for _ in range(3):
        cx = R.uniform(20, w - 20)
        dur = R.uniform(2, 3.5)
        b = R.uniform(-dur, 0)
        body += (f"<ellipse cx='{cx:.0f}' cy='10' rx='2' ry='.8' fill='none' stroke='%23e1e8ff' stroke-width='.8'>"
                 f"<animate attributeName='rx' values='1;14' dur='{dur:.1f}s' begin='{b:.1f}s' repeatCount='indefinite'/>"
                 f"<animate attributeName='ry' values='.4;3' dur='{dur:.1f}s' begin='{b:.1f}s' repeatCount='indefinite'/>"
                 f"<animate attributeName='opacity' values='1;0' dur='{dur:.1f}s' begin='{b:.1f}s' repeatCount='indefinite'/></ellipse>")
    return svg(w, h, body), h


def drift_autumn():
    w, h = 240, 16
    body = ""
    x = -4
    while x < w:
        c = R.choice(LEAVES).replace("#", "%23")
        s = R.uniform(4.5, 7)
        y = R.uniform(9, 14)
        rot = R.uniform(0, 360)
        shape = (f"<path d='{maple(s)}' fill='{c}' stroke='{c}' stroke-width='.8' stroke-linejoin='round'/>"
                 if R.random() < 0.5 else f"<path d='{leaf_path(s)}' fill='{c}'/>")
        body += f"<g transform='translate({x:.0f} {y:.0f}) rotate({rot:.0f})'>{shape}</g>"
        x += R.uniform(5, 10)
    return svg(w, h, body), h


def drift_spring():
    w, h = 520, 16
    body = ""
    x = 0
    while x < w:
        hh = R.uniform(5, 11)
        body += f"<path d='M{x:.0f} {h}q{R.uniform(-2, 2):.1f} {-hh / 2:.1f} {R.uniform(-1.5, 1.5):.1f} {-hh:.1f}q1.2 {hh / 2:.1f} 2.4 {hh:.1f}Z' fill='{R.choice(['%2398c379', '%237fb069', '%23a9d18e'])}'/>"
        x += R.uniform(2.5, 5)
    for _ in range(9):
        body += f"<g transform='translate({R.uniform(6, w - 6):.0f} {R.uniform(11, 15):.0f}) rotate({R.uniform(0, 360):.0f})'><path d='{petal(3)}' fill='{R.choice(PETALS).replace('#', '%23')}'/></g>"
    for x in (R.uniform(40, 160), R.uniform(300, 440)):
        body += blossom(x, R.uniform(5, 8), 6.5, R.choice(["%23ff9eb8", "%23ffb7c9"]), "%23ffd37a")
    return svg(w, h, body), h


def drift_night():
    w, h = 460, 16
    body = ""
    x = 0
    while x < w:
        hh = R.uniform(6, 14)
        body += f"<path d='M{x:.0f} {h}q{R.uniform(-3, 3):.1f} {-hh / 2:.1f} {R.uniform(-2.5, 2.5):.1f} {-hh:.1f}q1.4 {hh / 2:.1f} 2.8 {hh:.1f}Z' fill='{R.choice(['%232f5a55', '%233a6e62', '%234a8470', '%235c9a78'])}'/>"
        x += R.uniform(2.5, 5)
    # two glowing mushrooms
    for mx in (R.uniform(40, 150), R.uniform(280, 420)):
        body += (f"<g transform='translate({mx:.0f} {h - 1})'><circle cy='-5' r='7' fill='%239ccfd8' opacity='.25'>{blink(4, .15, .4)}</circle>"
                 f"<rect x='-1' y='-5' width='2' height='5' fill='%23e0def4'/><path d='M-4 -4.5a4 3.5 0 0 1 8 0Z' fill='%239ccfd8'/></g>")
    return svg(w, h, body), h


def drift_beach():
    w, h = 300, 16
    # sand with a soft wavy top, the sea washing in along the bottom
    d = "M0 6"
    x = 0
    while x < w:
        nx = min(w, x + R.uniform(40, 80))
        d += f"Q{(x + nx) / 2:.0f} {R.uniform(3, 5):.0f} {nx:.0f} 6"
        x = nx
    d += f"V{h}H0Z"
    body = f"<path d='{d}' fill='url(%23sd)'/>"
    for _ in range(14):
        body += (f"<circle cx='{R.uniform(4, w - 4):.0f}' cy='{R.uniform(7, 11):.1f}' r='.6' "
                 f"fill='%23a37e4f' opacity='.6'/>")
    body += ("<g transform='translate(70 9)'><path d='M-3 2a3 3 0 0 1 6 0L0 4Z' fill='%23ffc9be'/></g>"
             "<g transform='translate(220 10) rotate(15)'>"
             "<path d='M0-3.2L.9-1 3.1-1 1.4.4 2 2.7 0 1.4-2 2.7-1.4.4-3.1-1-.9-1Z' fill='%23ff9a6a'/></g>")
    wave = ""
    x = 0
    while x < w:
        wave += f"Q{x + 15:.0f} 9 {x + 30:.0f} 12"
        x += 30
    body += (f"<g><path d='M0 12{wave}V{h}H0Z' fill='%2347bfd0' opacity='.85'/>"
             f"<path d='M0 12{wave}' stroke='%23ffffff' stroke-width='1.4' fill='none' opacity='.9'/>"
             f"<animateTransform attributeName='transform' type='translate' values='0 1;0 -2;0 1' dur='5s' repeatCount='indefinite'/></g>")
    defs = ("<linearGradient id='sd' x1='0' y1='0' x2='0' y2='1'><stop offset='0' stop-color='%23f6e2b8'/>"
            "<stop offset='1' stop-color='%23e2bf85'/></linearGradient>")
    return svg(w, h, body, defs), h


def drift_reef():
    w, h = 420, 22
    body = ""
    # sea grass and corals at the back, pale sand in front
    for _ in range(26):
        x, hh, b = R.uniform(4, w - 8), R.uniform(8, 15), R.uniform(-3, 3)
        body += (f"<path d='M{x:.0f} {h}q{-b:.1f} {-hh / 2:.1f} {b:.1f} {-hh:.1f}q1.5 {hh / 2:.1f} 2.5 {hh:.1f}Z' "
                 f"fill='{R.choice(['%2354c2a4', '%2338a59a', '%2374cf94'])}'/>")
    for k, x in enumerate((38, 112, 188, 262, 330, 392)):
        c = ["%23ff6f86", "%23ffa25e", "%23a98cf0", "%23ff8fc7", "%23ffc94f", "%23ff6f86"][k]
        if k % 3 == 2:
            # a brain coral
            body += (f"<path d='M{x - 10} 18a10 10 0 0 1 20 0Z' fill='{c}'/>"
                     f"<path d='M{x - 6} 17a6 6 0 0 1 12 0M{x - 2.5} 17a2.5 2.5 0 0 1 5 0' stroke='%23ffffff' stroke-opacity='.6' fill='none'/>")
        else:
            body += f"<g transform='translate({x} 19)'>{twig(c, R.uniform(.95, 1.25))}</g>"
    d = "M0 17"
    x = 0
    while x < w:
        nx = min(w, x + R.uniform(40, 80))
        d += f"Q{(x + nx) / 2:.0f} {R.uniform(13.5, 16):.1f} {nx:.0f} 17"
        x = nx
    body += f"<path d='{d}V{h}H0Z' fill='%23f7e7cf'/>"
    for x in (76, 296):
        body += f"<path transform='translate({x} 19)' d='{sea_star(2.8)}' fill='%23ff8a6a'/>"
    for x in (150, 360):
        b = R.uniform(-3, 0)
        body += (f"<circle cx='{x}' cy='16' r='1.6' fill='%23ffffff' stroke='%2348aedd' stroke-width='.7'>"
                 f"<animate attributeName='cy' values='16;1' dur='3.200s' begin='{b:.1f}s' repeatCount='indefinite'/>"
                 f"<animate attributeName='opacity' values='1;1;0' dur='3.200s' begin='{b:.1f}s' repeatCount='indefinite'/></circle>")
    return svg(w, h, body), h


def drift_country():
    """Meadow grass with wildflowers, and a run of picket fence behind."""
    w, h = 520, 24
    body = ""
    for x0, n in ((36, 9), (300, 12)):
        body += f"<path d='M{x0 - 4} 13.5h{n * 9 + 1}v2.4h-{n * 9 + 1}Z' fill='#efe6cf'/>"
        for k in range(n):
            x = x0 + k * 9
            body += f"<path d='M{x - 2.6} {h}V9l2.6-3.4L{x + 2.6} 9V{h}Z' fill='#fffdf6' stroke='#b9ab86' stroke-width='.7'/>"
    x = 0
    while x < w:
        hh = R.uniform(5, 11)
        body += (f"<path d='M{x:.0f} {h}q{R.uniform(-2, 2):.1f} {-hh / 2:.1f} {R.uniform(-1.8, 1.8):.1f} {-hh:.1f}q1.3 {hh / 2:.1f} 2.6 {hh:.1f}Z' "
                 f"fill='{R.choice(['#73b247', '#8cc35a', '#5c9c36'])}'/>")
        x += R.uniform(2.4, 4.6)
    for (x, kind) in ((18, 0), (142, 1), (170, 2), (214, 0), (262, 1), (284, 3), (428, 0), (456, 2), (492, 1)):
        y = R.uniform(10, 13)
        body += f"<path d='M{x} {h}V{y:.1f}' stroke='#5c9c36' stroke-width='1.1'/><g transform='translate({x} {y:.1f})'>"
        body += [daisy(5.4), daisy(5, "#ea4b3c", "#3a2a22"), daisy(4.8, "#6f7ff0", "#4652b8"), daisy(5, "#ffd23e", "#e08a1a")][kind] + "</g>"
    body += f"<path d='M0 {h - 1.5}H{w}V{h}H0Z' fill='#5c9c36'/>"
    return svg(w, h, body), h


# ───────────── skies for the top bar ─────────────

def sky_night():
    w, h = 300, 64
    body = ""
    for (x, y) in spread(12, w, h, margin=4):
        r = R.uniform(0.6, 1.4)
        body += f"<circle cx='{x:.0f}' cy='{y:.0f}' r='{r:.1f}' fill='%23f4f0ff'>{blink(R.uniform(3, 7), .25, 1)}</circle>"
    return svg(w, h, body)


def sky_winter():
    w, h = 260, 64
    body = ""
    for (x, y) in spread(8, w, h, margin=4):
        body += f"<circle cx='{x:.0f}' cy='{y:.0f}' r='{R.uniform(.6, 1.2):.1f}' fill='%23ffffff'>{blink(R.uniform(3, 6), .2, .9)}</circle>"
    return svg(w, h, body)


def sky_beach():
    w, h = 420, 64
    body = ""
    for (cx, cy) in [(60, 22), (250, 40), (360, 16)]:
        s = R.uniform(0.7, 1.1)
        body += (f"<g transform='translate({cx} {cy}) scale({s:.2f})' opacity='.7'>"
                 f"<path d='M-14 4a6 6 0 0 1 3-10a9 9 0 0 1 16-2a7 7 0 0 1 10 6a4 4 0 0 1-1 8H-11a4 4 0 0 1-3-2Z' fill='%23ffffff'/>"
                 f"{sway(R.uniform(10, 20), R.uniform(14, 22))}</g>")
    for (gx, gy) in [(150, 18), (166, 26)]:
        body += (f"<path d='M{gx - 5} {gy}q2.5-3 5 0q2.5-3 5 0' stroke='%235c6f82' stroke-width='1.1' fill='none'>"
                 f"<animateTransform attributeName='transform' type='translate' values='0 0;8 -3;0 0' dur='{R.uniform(6, 9):.1f}s' repeatCount='indefinite'/></path>")
    return svg(w, h, body)


def sky_reef():
    """Slanting sun rays."""
    w, h = 460, 64
    body = ""
    for (x, wd) in ((40, 34), (120, 18), (205, 46), (310, 24), (390, 36)):
        body += (f"<path d='M{x} 0h{wd}l-34 64h{-wd - 10}Z' fill='url(%23r)'>"
                 f"<animate attributeName='opacity' values='.35;1;.35' dur='{R.uniform(6, 11):.1f}s' begin='{R.uniform(-9, 0):.1f}s' repeatCount='indefinite'/></path>")
    defs = ("<linearGradient id='r' x1='0' y1='0' x2='0' y2='1'><stop offset='0' stop-color='%23ffffff' stop-opacity='.85'/>"
            "<stop offset='1' stop-color='%23ffffff' stop-opacity='0'/></linearGradient>")
    return svg(w, h, body, defs)


def sky_country():
    """A warm sun, fat clouds, and balloons floating by."""
    w, h = 3600, 64  # one sun, however wide the window
    rays = "".join(f"<path d='M0-15V-19' stroke='#f5b51e' stroke-width='2' stroke-linecap='round' transform='rotate({k * 36})'/>" for k in range(10))
    body = (f"<g transform='translate(44 30)'><circle r='26' fill='#ffd968' opacity='.25'/><g>{rays}"
            "<animateTransform attributeName='transform' type='rotate' values='0;360' dur='60s' repeatCount='indefinite'/></g>"
            "<circle r='11.5' fill='#ffcf45'/><circle cx='-3' cy='-3.5' r='5' fill='#ffe58c' opacity='.8'/></g>")
    for cx in range(150, w - 60, 190):
        cx, cy = cx + R.uniform(-40, 40), R.uniform(16, 42)
        s = R.uniform(0.85, 1.2)
        body += (f"<g transform='translate({cx:.0f} {cy:.0f}) scale({s:.2f})' opacity='.85'>"
                 f"<path d='M-14 4a6 6 0 0 1 3-10a9 9 0 0 1 16-2a7 7 0 0 1 10 6a4 4 0 0 1-1 8H-11a4 4 0 0 1-3-2Z' fill='#ffffff'/>"
                 f"{sway(R.uniform(10, 20), R.uniform(14, 22))}</g>")
    for (bx, c) in [(520, "#ff7d5c"), (1250, "#6cae3a"), (1890, "#f5a623"), (2700, "#6f8ff0")]:
        body += (f"<g transform='translate({bx} 24)'><g><path d='M0-17a12 12 0 0 1 12 12c0 6-6 9-8 14h-8c-2-5-8-8-8-14a12 12 0 0 1 12-12Z' fill='{c}'/>"
                 "<path d='M0-17c4 0 6 6 6 12s-3 9-4 14h-4c-1-5-4-8-4-14s2-12 6-12Z' fill='#ffe9b0'/>"
                 "<path d='M-3.4 9.500L-2.4 14M3.4 9.500L2.4 14' stroke='#8a6238' stroke-width='.8'/><rect x='-3' y='14' width='6' height='4.500' rx='1' fill='#a8743c'/>"
                 f"<animateTransform attributeName='transform' type='translate' values='0 2;4 -2;0 2' dur='{R.uniform(8, 11):.1f}s' repeatCount='indefinite'/></g></g>")
    return svg(w, h, body)


# Light palettes: Spotify's home header fades from black, which shows as a
# dark band; tint it with the season's colour instead.
LIGHT_HOME = """  .main-view-container div[style*="background-color"]:has(+ [data-testid="home-ads-container"]) {
    background-color: transparent !important;
    background-image: linear-gradient(180deg, rgba(var(--spice-rgb-button), .16), rgba(var(--spice-rgb-main), 0)) !important;
  }"""


SEASONS = [
    # id, name, art
    dict(n=1, name="winter",
         far=snow(360, 18, False), far_size=360, far_dur="34s", far_dx="0px",
         near=snow(640, 9, True), near_size=640, near_dur="19s", near_dx="0px",
         garland=garland_winter(), ground=drift_winter(),
         critter="🐧", gait="hs-waddle", icon="❄", thumb="❄",
         sky="var(--hs-sky-art), linear-gradient(100deg, rgba(136,192,208,.0) 0%, rgba(143,188,187,.22) 25%, rgba(180,142,173,.18) 50%, rgba(129,161,193,.22) 75%, rgba(136,192,208,0) 100%)",
         sky_art=sky_winter(), sky_size="auto, 300% 100%", sky_anim="hs-aurora 24s ease-in-out infinite alternate"),
    dict(n=2, name="rain",
         far=rain(300, 300, 34, False), far_size=300, far_dur="0.75s", far_dx="0px",
         near=rain(560, 560, 18, True), near_size=560, near_dur="0.62s", near_dx="0px",
         garland=garland_rain(), ground=drift_rain(),
         critter="🐸", gait="hs-hop", icon="☂", thumb="💧",
         sky="linear-gradient(180deg, rgba(180,190,254,.16), rgba(137,180,250,0))", sky_art=None),
    dict(n=3, name="autumn",
         far=leaves(420, 12, False), far_size=420, far_dur="26s", far_dx="420px",
         near=leaves(720, 7, True), near_size=720, near_dur="18s", near_dx="720px",
         garland=garland_autumn(), ground=drift_autumn(),
         critter="🦔", gait="hs-waddle", icon="🍁", thumb="🍂",
         sky="linear-gradient(100deg, rgba(254,128,25,.16), rgba(250,189,47,.12) 45%, rgba(204,36,29,.14))", sky_art=None),
    dict(n=4, name="spring",
         far=petals(400, 14, False), far_size=400, far_dur="30s", far_dx="400px",
         near=petals(700, 8, True), near_size=700, near_dur="20s", near_dx="700px",
         garland=garland_spring(), ground=drift_spring(),
         critter="🐥", gait="hs-waddle", icon="🌸", thumb="🌸",
         sky="linear-gradient(100deg, rgba(255,158,196,.18), rgba(255,200,168,.14) 50%, rgba(255,158,196,.18))", sky_art=None),
    dict(n=5, name="night",
         far=fireflies(520, 10, False), far_size=520, far_dur="140s", far_dx="520px",
         near=fireflies(860, 6, True), near_size=860, near_dur="95s", near_dx="-860px",
         garland=garland_night(), ground=drift_night(),
         critter="🦊", gait="hs-trot", icon="✦", thumb="⭐",
         sky="var(--hs-sky-art), linear-gradient(180deg, rgba(49,116,143,.18), rgba(196,167,231,.08))",
         sky_art=sky_night()),
    dict(n=6, name="beach",
         far=spray(380, 14, False), far_size=380, far_dur="38s", far_dx="380px", far_dy="0px",
         near=spray(680, 8, True), near_size=680, near_dur="24s", near_dx="680px", near_dy="0px",
         garland=garland_beach(), ground=drift_beach(),
         critter="🦀", gait="hs-waddle", icon="🐚", thumb="🐚",
         sky="var(--hs-sky-art), linear-gradient(180deg, rgba(4,165,229,.16), rgba(143,227,230,.05))",
         sky_art=sky_beach(),
         extra=LIGHT_HOME),
    dict(n=7, name="reef",
         far=bubbles(400, 12, False), far_size=400, far_dur="30s", far_dx="0px", far_dy="-400px",
         near=bubbles(720, 8, True), near_size=720, near_dur="26s", near_dx="0px", near_dy="-720px",
         garland=garland_reef(), ground=drift_reef(),
         critter="🐙", gait="hs-waddle", icon="🐠", thumb="🫧",
         sky="var(--hs-sky-art), linear-gradient(180deg, rgba(47,196,242,.3), rgba(183,156,245,.12))",
         sky_art=sky_reef(), extra=LIGHT_HOME),
    dict(n=8, name="country",
         far=fluff(420, 12, False), far_size=420, far_dur="36s", far_dx="420px",
         near=fluff(740, 9, True), near_size=740, near_dur="30s", near_dx="740px",
         garland=garland_country(), ground=drift_country(),
         critter="🐑", gait="hs-hop", icon="🌾", thumb="🌻",
         sky="var(--hs-sky-art), linear-gradient(180deg, rgba(120,196,240,.34), rgba(255,236,170,.2))",
         sky_art=sky_country(), extra=LIGHT_HOME),
]


def season_block(s):
    g, gh = s["garland"]
    d, dh = s["ground"]
    # night: fireflies rise instead of falling
    dy_far = f"-{s['far_size']}px" if s["name"] == "night" else f"{s['far_size']}px"
    dy_near = f"-{s['near_size']}px" if s["name"] == "night" else f"{s['near_size']}px"
    # the beach's spray drifts sideways on the breeze
    dy_far = s.get("far_dy", dy_far)
    dy_near = s.get("near_dy", dy_near)
    lines = [
        f"/* ── {s['name']} ── */",
        f"@container style(--spice-season: #00000{s['n']}) {{",
        "  #main {",
        "    --hs: 1;",
        f"    --hs-far: {s['far']};",
        f"    --hs-far-size: {s['far_size']}px;",
        f"    --hs-far-dur: {s['far_dur']};",
        f"    --hs-far-dx: {s['far_dx']};",
        f"    --hs-far-dy: {dy_far};",
        f"    --hs-near: {s['near']};",
        f"    --hs-near-size: {s['near_size']}px;",
        f"    --hs-near-dur: {s['near_dur']};",
        f"    --hs-near-dx: {s['near_dx']};",
        f"    --hs-near-dy: {dy_near};",
        f"    --hs-garland: {g};",
        f"    --hs-garland-h: {gh}px;",
        f"    --hs-ground: {d};",
        f"    --hs-ground-h: {dh}px;",
        f"    --hs-critter: \"{s['critter']}\";",
        f"    --hs-gait: {s['gait']};",
        f"    --hs-icon: \"{s['icon']}\";",
        f"    --hs-thumb: \"{s['thumb']}\";",
    ]
    if s["sky_art"]:
        lines.append(f"    --hs-sky-art: {s['sky_art']};")
    lines.append(f"    --hs-sky: {s['sky']};")
    if s.get("sky_size"):
        lines.append(f"    --hs-sky-size: {s['sky_size']};")
        lines.append(f"    --hs-sky-anim: {s['sky_anim']};")
    lines.append("  }")
    if s.get("extra"):
        lines.append(s["extra"])
    lines += ["}", ""]
    return "\n".join(lines)


HEAD = """/*
 * hyprseasons: seasonal Spotify, added after HyDE's Sleek CSS.
 *
 * Each season theme's palette sets a `season` colour (#000001 winter,
 * #000002 rain, #000003 autumn, #000004 spring, #000005 summer night,
 * #000006 summer beach, #000007 coral reef, #000008 summer countryside); any
 * other HyDE theme sets #000000 and gets plain Sleek. CSS style queries pick
 * the season's art (below) and set --hs: 1, which switches on the shared
 * rules at the end. Everything is drawn with inline SVG and CSS, so it works
 * offline; motion stops if the system asks for reduced motion.
 *
 * Generated art: falling particles (two layers, near and far), a garland
 * under the top bar, a strip of ground on the player bar with a critter
 * walking along it, and a sky in the top bar.
 */

"""

SHARED = """
/* ───────────── shared by every season ───────────── */

@keyframes hs-far { to { transform: translate3d(var(--hs-far-dx), var(--hs-far-dy), 0); } }
@keyframes hs-near { to { transform: translate3d(var(--hs-near-dx), var(--hs-near-dy), 0); } }
@keyframes hs-walk {
  0% { left: 1%; scale: 1 1; }
  48% { left: calc(99% - 28px); scale: 1 1; }
  50% { left: calc(99% - 28px); scale: -1 1; }
  98% { left: 1%; scale: -1 1; }
  100% { left: 1%; scale: 1 1; }
}
@keyframes hs-waddle { from { rotate: -9deg; } to { rotate: 9deg; } }
@keyframes hs-trot { from { translate: 0 0; rotate: -4deg; } to { translate: 0 -2px; rotate: 4deg; } }
@keyframes hs-hop {
  0%, 60%, 100% { translate: 0 0; }
  75% { translate: 0 -12px; }
}
@keyframes hs-shimmer { to { background-position: -200% 0; } }
@keyframes hs-aurora { from { background-position: 0 0, 0% 0; } to { background-position: 0 0, 100% 0; } }
@keyframes hs-pulse {
  0%, 100% { box-shadow: 0 0 10px 1px rgba(var(--spice-rgb-play-button), .45), 0 0 0 0 rgba(var(--spice-rgb-play-button), .35); }
  50% { box-shadow: 0 0 18px 3px rgba(var(--spice-rgb-play-button), .6), 0 0 0 7px rgba(var(--spice-rgb-play-button), 0); }
}
@keyframes hs-float { from { translate: 0 0; } to { translate: 0 -2px; } }
@keyframes hs-twirl { to { rotate: 360deg; } }

@container style(--hs: 1) {
  /* falling particles over the whole window, never in the way of clicks */
  .Root::before,
  .Root::after {
    content: "";
    position: fixed;
    pointer-events: none;
    z-index: 2147483000;
    background-repeat: repeat;
    will-change: transform;
  }
  .Root::before {
    inset: calc(-1 * var(--hs-far-size));
    background-image: var(--hs-far);
    background-size: var(--hs-far-size) var(--hs-far-size);
    opacity: .5;
    animation: hs-far var(--hs-far-dur) linear infinite;
  }
  .Root::after {
    inset: calc(-1 * var(--hs-near-size));
    background-image: var(--hs-near);
    background-size: var(--hs-near-size) var(--hs-near-size);
    opacity: .7;
    animation: hs-near var(--hs-near-dur) linear infinite;
  }

  /* the top bar: a little sky, and a garland hanging under it */
  #global-nav-bar {
    z-index: 30;
    background-image: var(--hs-sky);
    background-size: var(--hs-sky-size, auto);
    animation: var(--hs-sky-anim, none);
  }
  #global-nav-bar::after {
    content: "";
    position: absolute;
    left: 6px;
    right: 6px;
    top: calc(100% - 4px);
    height: var(--hs-garland-h);
    background: var(--hs-garland) repeat-x;
    pointer-events: none;
    filter: drop-shadow(0 2px 3px rgba(0, 0, 0, .35));
  }

  /* the player bar: a strip of the season's ground and a critter strolling along it */
  [data-testid="now-playing-bar"] {
    position: relative;
  }
  [data-testid="now-playing-bar"]::before {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    bottom: calc(100% - 3px);
    height: var(--hs-ground-h);
    background: var(--hs-ground) repeat-x;
    pointer-events: none;
  }
  [data-testid="now-playing-bar"]::after {
    content: var(--hs-critter);
    position: absolute;
    bottom: calc(100% + 1px);
    left: 1%;
    font-size: 26px;
    line-height: 1;
    pointer-events: none;
    transform-origin: 50% 100%;
    filter: drop-shadow(0 2px 2px rgba(0, 0, 0, .4));
    animation: hs-walk 150s linear infinite, var(--hs-gait) .55s ease-in-out infinite alternate;
  }

  /* panels: a soft frame and glow in the season's colour */
  #Desktop_LeftSidebar_Id,
  #main-view,
  .Root__right-sidebar-peekContent {
    border-radius: 14px !important;
    box-shadow:
      0 0 0 1px rgba(var(--spice-rgb-button), .16),
      0 10px 34px -14px rgba(var(--spice-rgb-button), .45);
  }
  #main-view::after {
    content: "";
    position: absolute;
    inset: 0;
    pointer-events: none;
    border-radius: inherit;
    background:
      radial-gradient(60% 45% at 100% 0%, rgba(var(--spice-rgb-button), .1), transparent 70%),
      radial-gradient(50% 40% at 0% 100%, rgba(var(--spice-rgb-playback-bar), .07), transparent 70%);
  }

  /* big titles in the season's colours, with its icon */
  .main-entityHeader-title > :is(h1, span) {
    background: linear-gradient(100deg, var(--spice-text) 10%, var(--spice-button) 55%, var(--spice-playback-bar) 95%);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent !important;
    filter: drop-shadow(0 2px 8px rgba(0, 0, 0, .35));
  }
  .main-entityHeader-title > :is(h1, span)::after {
    content: var(--hs-icon);
    display: inline-block;
    margin-left: .25em;
    font-size: .4em;
    vertical-align: super;
    color: var(--spice-button);
    -webkit-text-fill-color: currentColor;
    animation: hs-twirl 12s linear infinite;
  }
  #main-view section h2.encore-text-title-small {
    display: flex;
    align-items: center;
    gap: .4em;
  }
  #main-view section h2.encore-text-title-small > * {
    min-width: 0;
  }
  #main-view section h2.encore-text-title-small::before {
    content: var(--hs-icon);
    flex: none;
    color: var(--spice-button);
    font-size: .8em;
  }

  /* cards and rows: rounder, and they glow when you point at them */
  .main-card-cardContainer,
  .main-trackList-trackListRow {
    border-radius: 12px !important;
    transition: transform .25s ease, box-shadow .25s ease, background .25s ease;
  }
  .main-card-cardContainer:hover {
    transform: translateY(-3px);
    box-shadow: 0 0 0 1px rgba(var(--spice-rgb-button), .35), 0 10px 26px -8px rgba(var(--spice-rgb-button), .5);
  }
  .main-cardImage-image,
  .main-trackList-rowImage {
    border-radius: 10px !important;
  }
  .main-trackList-trackListRow:hover {
    background: linear-gradient(90deg, rgba(var(--spice-rgb-button), .2), rgba(var(--spice-rgb-button), .04) 70%, transparent) !important;
  }

  /* now playing: the cover floats in a glow, the play button pulses while playing */
  [data-testid="now-playing-widget-v2"] [data-testid="cover-art-container"] img,
  [data-testid="now-playing-widget-v2"] [data-testid="cover-art-container"] button {
    border-radius: 10px !important;
  }
  [data-testid="now-playing-widget-v2"] [data-testid="cover-art-container"] {
    border-radius: 10px;
    box-shadow: 0 0 14px rgba(var(--spice-rgb-button), .5);
    animation: hs-float 3s ease-in-out infinite alternate;
  }
  [data-testid="control-button-playpause"] {
    border-radius: 50% !important;
    box-shadow: 0 0 10px 1px rgba(var(--spice-rgb-play-button), .45);
  }
  [data-testid="control-button-playpause"] > span {
    background: linear-gradient(135deg, var(--spice-play-button), var(--spice-button-secondary)) !important;
  }
  [data-testid="control-button-playpause"][aria-label="Pause"] {
    animation: hs-pulse 2.4s ease-in-out infinite;
  }

  /* the progress bar shimmers, and the handle is the season's icon */
  [data-testid="playback-progressbar"] .x-progressBar-fillColor {
    background: linear-gradient(90deg, var(--spice-button), var(--spice-playback-bar), var(--spice-button-active), var(--spice-button)) !important;
    background-size: 200% 100% !important;
    animation: hs-shimmer 4s linear infinite;
  }
  [data-testid="playback-progressbar"] [data-testid="progress-bar-handle"] {
    background: none !important;
    box-shadow: none !important;
    border: 0 !important;
    opacity: 1 !important;
    display: block !important;
    overflow: visible !important;
  }
  [data-testid="playback-progressbar"] [data-testid="progress-bar-handle"]::after {
    content: var(--hs-thumb);
    position: absolute;
    left: 50%;
    top: 50%;
    translate: -50% -55%;
    font-size: 15px;
    line-height: 1;
    filter: drop-shadow(0 0 4px rgba(var(--spice-rgb-playback-bar), .8));
  }
  [data-testid="volume-bar"] .x-progressBar-fillColor {
    background: linear-gradient(90deg, var(--spice-button), var(--spice-playback-bar)) !important;
  }

  ::selection {
    background: rgba(var(--spice-rgb-button), .45);
  }
  .os-scrollbar-handle {
    background: linear-gradient(180deg, rgba(var(--spice-rgb-button), .55), rgba(var(--spice-rgb-playback-bar), .45)) !important;
    border-radius: 99px !important;
  }
}

@media (prefers-reduced-motion: reduce) {
  .Root::before,
  .Root::after,
  #global-nav-bar,
  [data-testid="now-playing-bar"]::after,
  .main-entityHeader-title > :is(h1, span)::after,
  [data-testid="now-playing-widget-v2"] [data-testid="cover-art-container"],
  [data-testid="control-button-playpause"],
  [data-testid="playback-progressbar"] .x-progressBar-fillColor {
    animation: none !important;
  }
}
"""

out = HEAD + "".join(season_block(s) for s in SEASONS) + SHARED
open(sys.argv[1], "w").write(out)
print(len(out), "bytes")
