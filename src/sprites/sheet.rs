//! `hyprseasons sprite-sheet OUT.png`: every sprite on one image, for artists
//! (and for checking changes to the painters).

use super::painter::{Painter, Src};
use super::{leaves, rain, snow, text};
use crate::sim::core::MarkKind;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

fn rows() -> Vec<(&'static str, Vec<(String, Painter)>)> {
    let mut out = vec![];
    let men = [vec![30.0, 22.0, 16.0], vec![22.0, 16.0, 12.0]];
    out.push((
        "snow",
        vec![
            ("flake".into(), snow::flake([1.0, 1.0, 1.0], 0.95)),
            ("crystal".into(), snow::crystal([1.0, 1.0, 1.0], 0.95)),
            ("ball 10".into(), snow::ball(10.0)),
            ("ball 24".into(), snow::ball(24.0)),
            ("ball 40".into(), snow::ball(40.0)),
            ("man hat".into(), snow::snowman(&men[0], 1, 0, false, 0).0),
            ("beanie".into(), snow::snowman(&men[0], 2, 1, false, 1).0),
            ("muffs".into(), snow::snowman(&men[1], 3, 2, true, 0).0),
            ("bow".into(), snow::snowman(&men[1], 4, 3, false, 2).0),
            ("icicle".into(), snow::icicle(30.0, 8.0)),
            ("splat".into(), snow::splat(5)),
            ("bulb".into(), snow::bulb(snow::FAIRY[0], 1.0)),
            ("bulb dim".into(), snow::bulb(snow::FAIRY[3], 0.25)),
            ("angel".into(), snow::mark(MarkKind::Angel, 22.0)),
            ("paw".into(), snow::mark(MarkKind::Paw, 22.0)),
            ("peng".into(), snow::mark(MarkKind::Penguin, 22.0)),
            ("note".into(), snow::note()),
        ],
    ));
    let mut critters = vec![];
    for pose in ["stand", "walk1", "walk2", "flap", "slide"] {
        critters.push((format!("peng {pose}"), snow::penguin(pose, 1.0)));
    }
    for pose in ["sit", "hop", "alert"] {
        critters.push((format!("bunny {pose}"), snow::bunny(pose, 1.0)));
    }
    for pose in ["perch", "up", "down"] {
        critters.push((format!("robin {pose}"), snow::robin(pose, 1.0)));
    }
    out.push(("winter folk", critters));
    let mut r = vec![];
    for (d, (len, wid, a)) in [(13.0, 1.1, 0.45), (19.0, 1.4, 0.7), (26.0, 1.9, 0.85)]
        .iter()
        .enumerate()
    {
        r.push((
            format!("drop {d}"),
            rain::streak(*len, *wid, [0.83, 0.87, 0.99], *a),
        ));
    }
    r.push(("ripple".into(), rain::ripple([0.88, 0.91, 1.0])));
    for st in ["sleepy", "surprised", "lit"] {
        r.push((format!("cloud {st}"), rain::cloud(150.0, 82.0, 7, st)));
    }
    for st in ["sit", "blink", "jump"] {
        r.push((format!("frog {st}"), rain::frog(st, 1.0)));
    }
    r.push(("duck".into(), rain::duck(1.0)));
    r.push(("umbrella".into(), rain::umbrella()));
    out.push(("rain", r));
    let cols = [
        (0.996, 0.502, 0.098),
        (0.98, 0.741, 0.184),
        (0.839, 0.365, 0.055),
        (0.8, 0.141, 0.114),
        (0.596, 0.592, 0.102),
        (0.659, 0.482, 0.31),
    ];
    let mut l = vec![];
    for s in 0..leaves::SHAPES {
        l.push((format!("leaf {s}"), leaves::leaf(s, cols[s % cols.len()])));
    }
    l.push(("litter".into(), leaves::litter(&cols)));
    l.push(("acorn".into(), leaves::acorn()));
    l.push(("shroom".into(), leaves::mushroom(0)));
    l.push(("shroom2".into(), leaves::mushroom(1)));
    l.push(("wisp".into(), leaves::wisp()));
    out.push(("leaves", l));
    let mut h = vec![];
    for pose in [
        "walk1", "walk2", "sniff", "lookup", "achoo", "ball", "burrow",
    ] {
        h.push((format!("hog {pose}"), leaves::hedgehog(pose, 1.0)));
    }
    for (pose, carry) in [
        ("run1", false),
        ("run2", false),
        ("alert", false),
        ("run1", true),
    ] {
        h.push((
            format!("sq {pose}{}", if carry { "+" } else { "" }),
            leaves::squirrel(pose, carry, 1.0),
        ));
    }
    h.push((
        "words".into(),
        text::word("oof! achoo! z", 12.0, (0.98, 0.95, 0.85)),
    ));
    out.push(("autumn critters", h));
    use super::spring as sp;
    let pinks = [
        (1.0, 0.8, 0.86),
        (1.0, 0.7, 0.8),
        (0.98, 0.9, 0.93),
        (1.0, 0.62, 0.74),
        (1.0, 0.95, 0.97),
    ];
    let mut s = vec![];
    for (k, c) in pinks.iter().take(sp::PETALS).enumerate() {
        s.push((format!("petal {k}"), sp::petal(k, *c)));
    }
    s.push(("blossom".into(), sp::blossom(pinks[0])));
    s.push(("heart".into(), sp::heart((1.0, 0.55, 0.7))));
    s.push(("litter".into(), sp::petal_litter(&pinks)));
    for kind in 0..5 {
        for stage in 0..3 {
            if kind > 0 && stage == 0 {
                continue;
            }
            s.push((format!("f{kind}.{stage}"), sp::flower(kind, stage)));
        }
    }
    s.push(("lantern".into(), sp::lantern(sp::LANTERNS[0], 1.0)));
    s.push(("dim".into(), sp::lantern(sp::LANTERNS[1], 0.3)));
    s.push(("petal heart".into(), sp::petal_heart(&pinks)));
    out.push(("spring", s));
    let mut f = vec![];
    for wing in 0..3 {
        f.push((format!("fly {wing}"), sp::butterfly(wing, wing, 1.0)));
    }
    f.push(("bee".into(), sp::bee(0, false, 1.0)));
    f.push(("bee dizzy".into(), sp::bee(1, true, 1.0)));
    f.push(("star".into(), sp::dizzy_star()));
    for pose in ["walk1", "quack"] {
        f.push((format!("mama {pose}"), sp::duck(true, pose, 1.0)));
    }
    for pose in ["walk1", "walk2", "quack"] {
        f.push((format!("baby {pose}"), sp::duck(false, pose, 1.0)));
    }
    for pose in ["sleep", "sit", "pounce", "purr"] {
        f.push((format!("kit {pose}"), sp::kitten(pose, 1.0)));
    }
    for pose in ["walk1", "walk2", "sit1", "sit2", "zoom", "flop"] {
        f.push((format!("shiba {pose}"), sp::shiba(pose, 1.0)));
    }
    out.push(("spring folk", f));
    use super::night as nt;
    let ff = (0.9, 1.0, 0.54);
    let mut n = vec![
        ("glow".to_string(), nt::glow(ff, 36)),
        ("firefly".into(), nt::firefly_body()),
        ("star".into(), nt::shooting_star((0.95, 0.94, 1.0))),
        ("twinkle".into(), nt::twinkle((1.0, 0.95, 0.7))),
        ("note".into(), nt::note((0.95, 0.92, 1.0))),
        ("jar".into(), nt::jar(true)),
        ("jar open".into(), nt::jar(false)),
    ];
    let greens = [
        (0.16, 0.29, 0.29),
        (0.2, 0.38, 0.35),
        (0.25, 0.46, 0.4),
        (0.31, 0.54, 0.43),
    ];
    for v in 0..nt::TUFTS {
        n.push((format!("tuft {v}"), nt::tuft(v, greens[v % greens.len()])));
    }
    for st in 0..3 {
        n.push((format!("moon {st}"), nt::moonflower(st)));
    }
    for v in 0..3 {
        n.push((format!("mush {v}"), nt::mushrooms(v)));
    }
    out.push(("night", n));
    let mut nf = vec![];
    for (pose, look) in [
        ("perch", 0),
        ("perch", -1),
        ("perch", 1),
        ("blink", 0),
        ("hoo", 0),
        ("fly1", 0),
        ("fly2", 0),
    ] {
        nf.push((format!("owl {pose} {look}"), nt::owl(pose, look)));
    }
    for pose in [
        "walk1", "walk2", "sit", "wag1", "wag2", "pounce", "nap", "yip",
    ] {
        nf.push((format!("fox {pose}"), nt::fox(pose, 1.0)));
    }
    out.push(("night folk", nf));
    let mut nf2 = vec![];
    for pose in ["fly1", "fly2", "hang", "wrap"] {
        nf2.push((format!("bat {pose}"), nt::bat(pose)));
    }
    for pose in ["peek", "walk1", "walk2", "freeze", "wave", "run1"] {
        nf2.push((format!("coon {pose}"), nt::raccoon(pose, 1.0)));
    }
    nf2.push(("lantern".into(), nt::coon_lantern()));
    for wing in 0..3 {
        nf2.push((format!("moth {wing}"), nt::moth(wing, 1.0)));
    }
    for pose in ["sit", "chirp", "hush"] {
        nf2.push((format!("cricket {pose}"), nt::cricket(pose, 1.0)));
    }
    nf2.push((
        "words".into(),
        text::word("hoo! yip! wish! hi! eek!", 12.0, (1.0, 0.97, 0.98)),
    ));
    out.push(("night folk 2", nf2));
    use super::beach as bs;
    let sand = (0.925, 0.827, 0.627);
    let waters = [(0.56, 0.89, 0.9), (0.28, 0.75, 0.82), (0.11, 0.58, 0.68)];
    let mut b = vec![
        ("sand".to_string(), bs::sand_tile(sand)),
        ("swash".into(), bs::swash(&waters)),
        ("foam".into(), bs::foam()),
        ("litter".into(), bs::sand_litter(sand)),
        ("grain".into(), bs::grain(sand)),
        ("drop".into(), bs::droplet((0.94, 0.99, 1.0))),
        ("nest".into(), bs::nest()),
        ("ball".into(), bs::beach_ball()),
        ("boat".into(), bs::boat()),
    ];
    for st in 0..4 {
        b.push((
            format!("castle {st}"),
            bs::castle(st, st % bs::CASTLE_DECOS, 7),
        ));
    }
    for k in 0..bs::KITE_SCHEMES {
        b.push((format!("kite {k}"), bs::kite(k)));
    }
    b.push(("bow".into(), bs::bow(0)));
    out.push(("beach", b));
    let mut bf = vec![];
    for (i, pose) in ["walk1", "walk2", "rest", "wave1", "up", "snap", "poke"]
        .iter()
        .enumerate()
    {
        bf.push((format!("crab {pose}"), bs::crab(pose, i % bs::CRAB_SCHEMES)));
    }
    for pose in ["walk1", "walk2", "rest", "hide", "peek"] {
        bf.push((format!("hermit {pose}"), bs::hermit(pose, 1.0)));
    }
    for (pose, look) in [
        ("perch", 0),
        ("perch", 1),
        ("blink", 0),
        ("squawk", 0),
        ("fly1", 0),
        ("fly2", 0),
    ] {
        bf.push((format!("gull {pose} {look}"), bs::gull(pose, look)));
    }
    out.push(("beach folk", bf));
    let mut bf2 = vec![];
    for pose in ["walk1", "walk2", "swim1"] {
        bf2.push((format!("turtle {pose}"), bs::hatchling(pose, 1.0)));
    }
    for pose in ["float", "tap", "paws", "spin"] {
        bf2.push((format!("otter {pose}"), bs::otter(pose)));
    }
    for pose in ["rest", "hop1", "hop2", "nap", "roll", "clap1", "clap2"] {
        bf2.push((format!("seal {pose}"), bs::seal(pose, 1.0)));
    }
    bf2.push((
        "words".into(),
        text::word("snip! squawk! arf! wheee! hi!", 12.0, (1.0, 0.98, 0.94)),
    ));
    out.push(("beach folk 2", bf2));
    use super::reef as rf;
    let hues = [
        (1.0, 0.435, 0.525),
        (1.0, 0.604, 0.37),
        (1.0, 0.82, 0.4),
        (0.71, 0.55, 0.96),
        (1.0, 0.56, 0.78),
    ];
    let mut r1 = vec![
        ("bed".to_string(), rf::bed()),
        ("bubble".into(), rf::bubble((0.9, 0.98, 1.0))),
        ("pop".into(), rf::pop((0.9, 0.98, 1.0))),
        ("ink".into(), rf::ink_puff()),
        ("lamp".into(), rf::lamp()),
    ];
    for k in 0..rf::CORAL_KINDS {
        r1.push((format!("coral {k}"), rf::coral(k, hues[k], 3)));
        r1.push((format!("coral {k}b"), rf::coral(k, hues[k + 1], 8)));
    }
    for v in 0..3 {
        r1.push((format!("grass {v}"), rf::grass(v)));
    }
    for k in 0..rf::MINI_KINDS {
        for st in 0..3 {
            r1.push((format!("mini {k}{st}"), rf::mini(k, st, hues[(k + 1) % 5])));
        }
    }
    out.push(("reef", r1));
    let mut r2 = vec![
        ("castle".to_string(), rf::palace(0)),
        ("castle 2".into(), rf::palace(1)),
    ];
    for o in 0..3 {
        r2.push((format!("clam {o}"), rf::clam(o)));
    }
    r2.push(("chest".into(), rf::chest(false)));
    r2.push(("chest open".into(), rf::chest(true)));
    for k in 0..3 {
        r2.push((format!("anemone {k}"), rf::anemone(k)));
    }
    for s in 0..rf::FISH_SCHEMES {
        r2.push((format!("fish {s}"), rf::fish(s, s % 2)));
    }
    for pose in ["swim1", "swim2", "peek"] {
        r2.push((format!("clown {pose}"), rf::clown(pose)));
    }
    for s in 0..rf::HORSE_SCHEMES {
        r2.push((format!("horse {s}"), rf::seahorse(s == 1, s)));
    }
    out.push(("reef things", r2));
    let mut r3 = vec![];
    for pose in ["swim1", "swim2", "blink", "sing"] {
        r3.push((format!("whale {pose}"), rf::whale(pose)));
    }
    out.push(("reef folk", r3));
    let mut r4 = vec![];
    for (i, pose) in ["a", "b", "boing"].iter().enumerate() {
        r4.push((format!("jelly {pose}"), rf::jelly(pose, i)));
    }
    for (i, pose) in ["perch", "blink", "puff", "swim1", "swim2"]
        .iter()
        .enumerate()
    {
        r4.push((
            format!("octo {pose}"),
            rf::octopus(pose, (i == 0) as i32, i),
        ));
    }
    for pose in ["swim1", "swim2", "happy"] {
        r4.push((format!("turtle {pose}"), rf::turtle(pose)));
    }
    for b in 0..3 {
        r4.push((format!("manta {b}"), rf::manta(b)));
    }
    out.push(("reef folk 2", r4));
    out.push((
        "bulldozer",
        vec![
            ("plow".into(), super::dozer::bulldozer(0, false)),
            ("plow 2".into(), super::dozer::bulldozer(1, false)),
            ("winter plow".into(), super::dozer::bulldozer(0, true)),
            ("winter plow 2".into(), super::dozer::bulldozer(1, true)),
            ("puff".into(), super::dozer::puff()),
        ],
    ));
    country_rows(&mut out);
    out
}

fn country_rows(out: &mut Vec<(&'static str, Vec<(String, Painter)>)>) {
    use super::{country as ct, countryfolk as cf};
    let mut c1 = vec![
        ("meadow".to_string(), ct::meadow(ct::MEADOW_GREEN)),
        ("fence".into(), ct::fence()),
        ("seed".into(), ct::seed((1.0, 1.0, 1.0))),
        ("hay".into(), ct::hay_litter()),
        ("bale".into(), ct::bale()),
        ("puddle".into(), ct::puddle()),
        ("fleck".into(), ct::fleck((0.5, 0.35, 0.25))),
    ];
    for v in 0..3 {
        c1.push((format!("straw {v}"), ct::straw(v)));
    }
    for k in 0..ct::WILD {
        c1.push((format!("flower {k}"), ct::wildflower(k)));
    }
    for s in 0..4 {
        c1.push((format!("dandelion {s}"), ct::dandelion(s)));
    }
    for look in [-2, -1, 0, 1, 2] {
        c1.push((format!("sunflower {look}"), ct::sunflower(look)));
    }
    out.push(("countryside", c1));
    let mut c2 = vec![
        ("mill".to_string(), ct::mill()),
        ("sails".into(), ct::sails()),
        ("barn".into(), ct::barn(0, 0)),
        ("barn ajar".into(), ct::barn(1, 0)),
    ];
    for who in 0..ct::PEEKERS {
        c2.push((format!("barn open {who}"), ct::barn(2, who)));
    }
    out.push(("countryside buildings", c2));
    let mut c3 = vec![];
    for s in 0..ct::BALLOONS {
        c3.push((format!("balloon {s}"), ct::balloon(s)));
    }
    for v in 0..ct::CLOUDS {
        c3.push((format!("cloud {v}"), ct::cloud(v)));
    }
    for b in 0..=ct::BITES {
        c3.push((format!("picnic {b}"), ct::picnic(b)));
    }
    for k in 0..ct::LAUNDRY {
        c3.push((format!("washing {k}"), ct::laundry(k)));
    }
    out.push(("countryside things", c3));
    let mut c4 = vec![];
    for pose in [
        "walk1", "walk2", "blink", "moo", "graze1", "graze2", "swish1", "swish2",
    ] {
        c4.push((format!("calf {pose}"), cf::calf(pose, 1.0)));
    }
    for (i, pose) in ["walk1", "walk2", "hop", "happy", "baa"].iter().enumerate() {
        c4.push((format!("lamb {pose}"), cf::lamb(pose, i, 1.0)));
    }
    for pose in ["walk1", "walk2", "peck", "cluck"] {
        c4.push((format!("hen {pose}"), cf::hen(pose, 1.0)));
    }
    for pose in ["walk1", "walk2", "peck", "peep"] {
        c4.push((format!("chick {pose}"), cf::chick(pose, 1.0)));
    }
    out.push(("countryside folk", c4));
    let mut c5 = vec![];
    for pose in ["walk1", "walk2", "happy", "oink", "roll1", "roll2"] {
        c5.push((
            format!("piglet {pose}"),
            cf::piglet(pose, pose == "walk2", 1.0),
        ));
    }
    for pose in ["run1", "run2", "sit", "nibble1", "nibble2", "alert"] {
        c5.push((format!("mouse {pose}"), cf::mouse(pose, 1.0)));
    }
    for pose in ["walk1", "walk2", "fly1", "fly2"] {
        c5.push((format!("lady {pose}"), cf::ladybug(pose)));
    }
    for s in 0..cf::FLY_SCHEMES {
        c5.push((format!("dragonfly {s}"), cf::dragonfly(s, s, 1.0)));
    }
    for (pose, look) in [
        ("perch", 0),
        ("perch", 1),
        ("blink", 0),
        ("tweet", -1),
        ("fly1", 0),
        ("fly2", 0),
    ] {
        c5.push((format!("swallow {pose} {look}"), cf::swallow(pose, look)));
    }
    c5.push(("tractor".into(), super::dozer::tractor(0)));
    c5.push(("tractor 2".into(), super::dozer::tractor(1)));
    c5.push((
        "words".into(),
        text::word("moo! oink! cluck! tweet! squeak!", 12.0, (1.0, 0.98, 0.94)),
    ));
    out.push(("countryside folk 2", c5));
}

pub fn render(path: &std::path::Path) -> anyhow::Result<()> {
    // HYPRSEASONS_SHEET_SCALE=3 paints sprites bigger; HYPRSEASONS_SHEET_ROWS=night,spring keeps
    // only rows whose title contains one of the words.
    let k: f32 = std::env::var("HYPRSEASONS_SHEET_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0);
    super::painter::set_preview_scale(k);
    let mut rows = rows();
    super::painter::set_preview_scale(1.0);
    for (_, items) in rows.iter_mut() {
        for (_, p) in items.iter_mut() {
            p.finish();
        }
    }
    if let Ok(f) = std::env::var("HYPRSEASONS_SHEET_ROWS") {
        let words: Vec<&str> = f.split(',').collect();
        rows.retain(|(t, _)| words.iter().any(|w| t.contains(w)));
    }
    let pad = 14.0f32;
    let label_h = 16.0f32;
    let mut width = 0.0f32;
    let mut height = pad;
    let mut layout = vec![];
    for (_, items) in &rows {
        let mut x = pad;
        let mut row_h = 0.0f32;
        for (_, p) in items {
            row_h = row_h.max(p.pm.height() as f32);
            x += (p.pm.width() as f32).max(40.0) + pad;
        }
        width = width.max(x);
        layout.push((height, row_h));
        height += row_h + label_h + pad * 2.0 + 14.0;
    }
    let mut sheet = Painter::new(width as u32, height as u32);
    sheet.paint_all(Src::Shader(super::painter::linear(
        0.0,
        0.0,
        0.0,
        height,
        &[(0.0, (0.2, 0.24, 0.32, 1.0)), (1.0, (0.13, 0.15, 0.2, 1.0))],
    )));
    let mut pm: Pixmap = sheet.pm;
    let paint = PixmapPaint::default();
    for ((title, items), (top, row_h)) in rows.iter().zip(layout) {
        let t = text::word(title, 13.0, (0.75, 0.85, 1.0));
        pm.draw_pixmap(
            pad as i32,
            top as i32,
            t.pm.as_ref(),
            &paint,
            Transform::identity(),
            None,
        );
        let mut x = pad;
        for (label, p) in items {
            let y = top + 18.0 + (row_h - p.pm.height() as f32);
            pm.draw_pixmap(
                x as i32,
                y as i32,
                p.pm.as_ref(),
                &paint,
                Transform::identity(),
                None,
            );
            let lw = text::word(label, 9.0, (0.85, 0.85, 0.85));
            pm.draw_pixmap(
                x as i32,
                (top + 18.0 + row_h + 2.0) as i32,
                lw.pm.as_ref(),
                &paint,
                Transform::identity(),
                None,
            );
            x += (p.pm.width() as f32).max(40.0) + pad;
        }
    }
    pm.save_png(path)?;
    Ok(())
}
