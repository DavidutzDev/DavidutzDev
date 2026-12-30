//! One function per panel. Each returns a complete SVG document for the
//! given theme and layout (desktop 1200 wide, mobile 600 wide).

use crate::content::{self as c, Kind};
use crate::svg::*;
use std::fmt::Write as _;

pub type Panel = fn(&Ctx, &Theme, &Layout) -> String;

pub const ALL: [(&str, Panel); 8] = [
    ("hero", hero),
    ("about", about),
    ("journey", journey),
    ("projects", projects),
    ("contributions", contributions),
    ("stack", stack),
    ("unxwares", unxwares),
    ("status", status),
];

const EASE: &str = "cubic-bezier(.65,0,.35,1)";

// Hero: the Mochi island at the top cycles through the roles, one every 3s.
fn hero(ctx: &Ctx, t: &Theme, l: &Layout) -> String {
    let (w, cx) = (l.w, l.w / 2.0);
    let (e, cl) = if l.mobile { (185.0, 72.0) } else { (205.0, 76.0) };
    let r = 22.0;
    let (es, cs) = (e - r, cl - r);
    let n = c::ROLES.len();
    let slot = 3.0;
    let cycle = slot * n as f64;
    let css = format!(
        ".mid{{animation:mid {slot}s {EASE} infinite}}@keyframes mid{{0%,96%,100%{{transform:scaleX({cs})}}14%,84%{{transform:scaleX({es})}}}}\
.cl{{animation:cl {slot}s {EASE} infinite}}@keyframes cl{{0%,96%,100%{{transform:translateX(-{cs}px)}}14%,84%{{transform:translateX(-{es}px)}}}}\
.cr{{animation:cr {slot}s {EASE} infinite}}@keyframes cr{{0%,96%,100%{{transform:translateX({cs}px)}}14%,84%{{transform:translateX({es}px)}}}}\
.role{{opacity:0;animation:role {cycle}s linear infinite}}@keyframes role{{0%,2.6%{{opacity:0}}3.8%,13.2%{{opacity:1}}14.4%,100%{{opacity:0}}}}\
.eq{{transform-box:fill-box;transform-origin:center;animation:eq .9s ease-in-out infinite alternate}}@keyframes eq{{from{{transform:scaleY(.35)}}to{{transform:scaleY(1)}}}}\
@media (prefers-reduced-motion:reduce){{.r0{{opacity:1}}}}"
    );

    let mut b = String::new();
    let iy = 58.0;
    let _ = write!(
        b,
        r#"<g transform="translate({cx} {iy})"><rect class="mid" x="-1" y="-22" width="2" height="44" fill="{isl}" transform="scale({es} 1)"/><circle class="cl" r="22" fill="{isl}" transform="translate(-{es} 0)"/><g class="cr" transform="translate({es} 0)"><circle r="22" fill="{isl}"/><circle cx="50" r="18" fill="{isl}"/>"#,
        isl = t.island
    );
    for (i, (h, d)) in [(16.0, 0.0), (10.0, 0.3), (14.0, 0.15)].iter().enumerate() {
        let _ = write!(
            b,
            r#"<rect class="eq" x="{:.1}" y="{:.1}" width="4" height="{h}" rx="2" fill="{}" style="animation-delay:{d}s"/>"#,
            41.0 + i as f64 * 7.0,
            -h / 2.0,
            t.accent
        );
    }
    b.push_str("</g>");
    for (i, role) in c::ROLES.iter().enumerate() {
        let _ = write!(
            b,
            r#"<g class="role r{i}" style="animation-delay:{}s"><circle cx="{}" r="5" fill="{}"/>"#,
            i as f64 * slot,
            -e + 26.0,
            t.accent
        );
        T::new(-e + 42.0, 7.0, 20.0, t.island_text).w(700).put(&mut b, role);
        T::new(e - 22.0, 6.0, 15.0, t.island_sub).mono().anchor("end").put(&mut b, &format!("{:02}/{:02}", i + 1, n));
        b.push_str("</g>");
    }
    b.push_str("</g>");

    let (acx, acy, ar) = if l.mobile { (cx, 232.0, 92.0) } else { (250.0, 282.0, 108.0) };
    let _ = write!(
        b,
        r#"<clipPath id="av"><circle cx="{acx}" cy="{acy}" r="{ar}"/></clipPath><circle class="draw" cx="{acx}" cy="{acy}" r="{}" fill="none" stroke="{}" stroke-width="4" stroke-linecap="round" pathLength="1" transform="rotate(-90 {acx} {acy})" style="animation-duration:1.6s;animation-delay:.2s"/><g class="pop" style="animation-delay:.1s"><image href="{}" x="{}" y="{}" width="{}" height="{}" clip-path="url(#av)"/></g>"#,
        ar + 10.0,
        t.accent,
        ctx.avatar,
        acx - ar,
        acy - ar,
        ar * 2.0,
        ar * 2.0
    );

    let place = format!("· {}", c::PLACE);
    let h;
    // Name, handle, then tagline rise in one after the other.
    if l.mobile {
        anim(&mut b, "up", 0.3);
        T::new(cx, 400.0, 58.0, t.text).w(800).anchor("middle").put(&mut b, c::NAME);
        b.push_str("</g>");
        let total = mono_w(c::HANDLE, 24.0) + 10.0 + sans_w(&place, 24.0, 400);
        let x = cx - total / 2.0;
        anim(&mut b, "up", 0.45);
        T::new(x, 446.0, 24.0, t.accent_ink).mono().w(600).put(&mut b, c::HANDLE);
        T::new(x + mono_w(c::HANDLE, 24.0) + 10.0, 446.0, 24.0, t.sub).put(&mut b, &place);
        b.push_str("</g>");
        for (i, line) in c::TAGLINE_M.iter().enumerate() {
            anim(&mut b, "up", 0.6 + i as f64 * 0.1);
            T::new(cx, 508.0 + i as f64 * 36.0, 25.0, t.text).anchor("middle").put(&mut b, line);
            b.push_str("</g>");
        }
        h = 640.0;
    } else {
        let x = 420.0;
        anim(&mut b, "up", 0.3);
        T::new(x, 236.0, 74.0, t.text).w(800).put(&mut b, c::NAME);
        b.push_str("</g>");
        anim(&mut b, "up", 0.45);
        T::new(x, 282.0, 24.0, t.accent_ink).mono().w(600).put(&mut b, c::HANDLE);
        T::new(x + mono_w(c::HANDLE, 24.0) + 10.0, 282.0, 24.0, t.sub).put(&mut b, &place);
        b.push_str("</g>");
        for (i, line) in c::TAGLINE.iter().enumerate() {
            anim(&mut b, "up", 0.6 + i as f64 * 0.1);
            T::new(x, 342.0 + i as f64 * 38.0, 26.0, t.text).put(&mut b, line);
            b.push_str("</g>");
        }
        h = 460.0;
    }
    let title = format!("{}, also known as {}: {}. {}", c::NAME, c::HANDLE, c::ROLES.join(", "), c::TAGLINE.join(" "));
    let _ = w;
    doc(ctx, t, l, h, &title, &css, &b)
}

// About: a fastfetch-style card.
fn about(ctx: &Ctx, t: &Theme, l: &Layout) -> String {
    let mut b = String::new();
    let cx = l.w / 2.0;
    island_label(&mut b, t, cx, 50.0, "whoami");

    let (ax, ay, asz) = if l.mobile { (cx - 75.0, 96.0, 150.0) } else { (72.0, 110.0, 250.0) };
    let _ = write!(
        b,
        r#"<clipPath id="av"><rect x="{ax}" y="{ay}" width="{asz}" height="{asz}" rx="28"/></clipPath><g class="pop" style="animation-delay:.1s"><image href="{}" x="{ax}" y="{ay}" width="{asz}" height="{asz}" clip-path="url(#av)"/></g>"#,
        ctx.avatar
    );

    let (x0, hy, key_size, val_size) = if l.mobile { (36.0, 300.0, 19.0, 22.0) } else { (390.0, 140.0, 20.0, 21.0) };
    let header = format!("{}@{}", c::WHOAMI_USER, c::WHOAMI_HOST);
    let _ = write!(
        b,
        r#"<text x="{x0}" y="{hy}" class="m" font-size="24" font-weight="600" fill="{a}">{u}<tspan fill="{s}">@</tspan>{h}</text><line class="draw" pathLength="1" x1="{x0}" y1="{}" x2="{}" y2="{}" stroke="{s}" stroke-opacity=".5" stroke-width="2" style="animation-delay:.7s;animation-duration:.7s"/>"#,
        hy + 18.0,
        x0 + mono_w(&header, 24.0),
        hy + 18.0,
        a = t.accent_ink,
        s = t.sub,
        u = esc(c::WHOAMI_USER),
        h = esc(c::WHOAMI_HOST),
    );

    // The header and each value are revealed left to right, like fastfetch
    // printing its lines.
    wipe(&mut b, x0 - 4.0, hy - 28.0, mono_w(&header, 24.0) + 10.0, 38.0, t.bg, 0.25, 0.6);
    let key_w = if l.mobile { mono_w("desktop", key_size) + 20.0 } else { 130.0 };
    let val_x = x0 + key_w;
    let val_max = l.w - val_x - l.pad;
    let mut y = hy + 64.0;
    let line_h = if l.mobile { 30.0 } else { 40.0 };
    for (i, (k, v)) in c::ABOUT.iter().enumerate() {
        let lines = if l.mobile { wrap(v, val_max, val_size, 400) } else { vec![v.to_string()] };
        let d = 0.8 + i as f64 * 0.16;
        anim(&mut b, "lt", d);
        T::new(x0, y, key_size, t.accent_ink).mono().put(&mut b, k);
        b.push_str("</g>");
        for (j, line) in lines.iter().enumerate() {
            T::new(val_x, y + j as f64 * line_h, val_size, t.text).put(&mut b, line);
        }
        let reveal_w = lines.iter().map(|s| sans_w(s, val_size, 400)).fold(0.0, f64::max) * 1.05 + 16.0;
        wipe(&mut b, val_x - 4.0, y - val_size - 4.0, reveal_w, lines.len() as f64 * line_h + 8.0, t.bg, d + 0.1, 0.7);
        y += lines.len() as f64 * line_h + if l.mobile { 12.0 } else { 0.0 };
    }

    let sw = if l.mobile { 52.0 } else { 44.0 };
    let sy = y - 6.0;
    for (i, col) in t.ansi.iter().enumerate() {
        let _ = write!(
            b,
            r#"<rect class="grow" x="{:.1}" y="{sy:.1}" width="{:.1}" height="28" fill="{col}" style="animation-delay:{:.2}s"/>"#,
            x0 + i as f64 * sw,
            sw,
            0.9 + c::ABOUT.len() as f64 * 0.16 + i as f64 * 0.06
        );
    }
    let h = if l.mobile { sy + 70.0 } else { (sy + 70.0).max(400.0) };
    let title = format!(
        "whoami: {}",
        c::ABOUT.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(". ")
    );
    doc(ctx, t, l, h, &title, "", &b)
}

// Journey: `git log --graph`, newest first, one lane per part of my life.
fn journey(ctx: &Ctx, t: &Theme, l: &Layout) -> String {
    let mut b = String::new();
    let cx = l.w / 2.0;
    island_label(&mut b, t, cx, 50.0, "git log --graph");

    let rows = &c::JOURNEY;
    let n = rows.len();
    let (lane_x0, lane_dx, text_x) = if l.mobile { (40.0, 22.0, 176.0) } else { (76.0, 40.0, 340.0) };
    let msg_size = if l.mobile { 22.0 } else { 21.0 };
    let msg_lines: Vec<Vec<String>> = rows
        .iter()
        .map(|r| if l.mobile { wrap(r.msg, l.w - text_x - l.pad, msg_size, 400) } else { vec![r.msg.to_string()] })
        .collect();
    let mut ys = Vec::with_capacity(n);
    let mut y = 140.0;
    for lines in &msg_lines {
        ys.push(y);
        y += if l.mobile { 44.0 + lines.len() as f64 * 29.0 } else { 46.0 };
    }
    let h = ys[n - 1] + if l.mobile { 90.0 } else { 56.0 };
    let x = |lane: usize| lane_x0 + lane as f64 * lane_dx;
    let top = ys[0] - 56.0;

    let curve = |x1: f64, y1: f64, x2: f64, y2: f64| {
        let m = (y1 + y2) / 2.0;
        format!("C{x1:.1} {m:.1} {x2:.1} {m:.1} {x2:.1} {y2:.1}")
    };
    let start_curve = |a: usize, ra: usize, bl: usize, rb: usize| {
        format!("M{:.1} {:.1} {}", x(a), ys[ra], curve(x(a), ys[ra], x(bl), ys[rb]))
    };
    // One clock drives the whole graph: it climbs from the oldest commit to
    // the top in `climb` seconds. A branch draws while the clock crosses its
    // rows, and a commit appears when the clock reaches it, so history grows
    // bottom to top like it happened.
    let (start, climb) = (0.5, 4.2);
    let clock = |y: f64| start + climb * (ys[n - 1] - y) / (ys[n - 1] - top);
    // (lane, path, first y, last y). Row indices refer to content::JOURNEY.
    let paths = [
        (0, format!("M{:.1} {:.1} L{:.1} {top:.1}", x(0), ys[11], x(0)), ys[11], top),
        (1, format!("{} L{:.1} {:.1} {}", start_curve(0, 11, 1, 10), x(1), ys[8], curve(x(1), ys[8], x(0), ys[7])), ys[11], ys[7]),
        (2, format!("{} {}", start_curve(0, 7, 2, 6), curve(x(2), ys[6], x(0), ys[4])), ys[7], ys[4]),
        (3, format!("{} L{:.1} {:.1}", start_curve(0, 6, 3, 5), x(3), ys[1]), ys[6], ys[1]),
        (4, format!("{} L{:.1} {top:.1}", start_curve(0, 4, 4, 3), x(4)), ys[4], top),
        (5, format!("{} L{:.1} {:.1}", start_curve(0, 3, 5, 2), x(5), ys[1]), ys[3], ys[1]),
    ];
    let css = format!(
        ".line{{stroke-dasharray:1;animation:draw 1s linear both}}\
.pulse{{opacity:0;transform-box:fill-box;transform-origin:center;animation:pulse 2.4s cubic-bezier(.22,1,.36,1) {:.2}s infinite}}\
@keyframes pulse{{from{{opacity:.8;transform:scale(1)}}to{{opacity:0;transform:scale(2.8)}}}}",
        start + climb
    );
    let _ = write!(
        b,
        r#"<defs><linearGradient id="fg" gradientUnits="userSpaceOnUse" x1="0" y1="{top}" x2="0" y2="{}"><stop offset="0" stop-color="black"/><stop offset="1" stop-color="white"/></linearGradient><mask id="fade"><rect width="{}" height="{h}" fill="url(#fg)"/></mask></defs><g mask="url(#fade)" fill="none" stroke-width="4" stroke-linecap="round">"#,
        ys[0] - 8.0,
        l.w
    );
    for (lane, d, y_from, y_to) in &paths {
        let _ = write!(
            b,
            r#"<path class="line" d="{d}" pathLength="1" stroke="{}" style="animation-delay:{:.2}s;animation-duration:{:.2}s"/>"#,
            t.lanes[*lane],
            clock(*y_from),
            clock(*y_to) - clock(*y_from)
        );
    }
    let _ = write!(
        b,
        r#"<path class="in" d="M{:.1} {:.1} L{:.1} {:.1}" stroke="{}" stroke-dasharray="2 9" style="animation-delay:{:.2}s"/></g>"#,
        x(3),
        ys[1],
        x(3),
        ys[0],
        t.lanes[3],
        clock(ys[1])
    );

    let pill_w = |name: &str| 22.0 + mono_w(name, 15.0) + 12.0;
    let max_pill = c::BRANCHES.iter().map(|n| pill_w(n)).fold(0.0, f64::max);
    for (i, row) in rows.iter().enumerate() {
        let y = ys[i];
        let lane_col = t.lanes[row.lane];
        let at = clock(y);
        match row.kind {
            Kind::Upcoming => {
                let _ = write!(
                    b,
                    r#"<circle class="pop" cx="{:.1}" cy="{y}" r="7" fill="{}" stroke="{lane_col}" stroke-width="3" style="animation-delay:{:.2}s"/>"#,
                    x(row.lane),
                    t.bg,
                    at + 0.25
                );
            }
            Kind::Commit => {
                // The latest commit on a branch still running keeps pulsing.
                if i == 3 {
                    let _ = write!(b, r#"<circle class="pulse" cx="{:.1}" cy="{y}" r="8" fill="none" stroke="{lane_col}" stroke-width="2"/>"#, x(row.lane));
                }
                let _ = write!(
                    b,
                    r#"<circle class="pop" cx="{:.1}" cy="{y}" r="8" fill="{lane_col}" stroke="{}" stroke-width="3" style="animation-delay:{:.2}s"/>"#,
                    x(row.lane),
                    t.bg,
                    at - 0.05
                );
            }
        }
        anim(&mut b, "lt", at + 0.05);
        let branch = c::BRANCHES[row.lane];
        let pill_x = if l.mobile { text_x + mono_w(row.year, 19.0) + 14.0 } else { text_x + 64.0 };
        T::new(text_x, y + 7.0, 19.0, t.accent_ink).mono().put(&mut b, row.year);
        let _ = write!(
            b,
            r#"<rect x="{pill_x:.1}" y="{:.1}" width="{:.1}" height="28" rx="8" fill="{}"/><circle cx="{:.1}" cy="{y}" r="4" fill="{lane_col}"/>"#,
            y - 14.0,
            pill_w(branch),
            t.card2,
            pill_x + 13.0
        );
        T::new(pill_x + 23.0, y + 5.0, 15.0, t.text).mono().put(&mut b, branch);
        if l.mobile {
            for (j, line) in msg_lines[i].iter().enumerate() {
                T::new(text_x, y + 42.0 + j as f64 * 29.0, msg_size, t.text).put(&mut b, line);
            }
        } else {
            T::new(pill_x + max_pill + 18.0, y + 7.0, msg_size, t.text).put(&mut b, row.msg);
        }
        b.push_str("</g>");
    }
    let title = format!(
        "My journey as a git log: {}",
        rows.iter().rev().map(|r| format!("{} ({}): {}", r.year, c::BRANCHES[r.lane], r.msg)).collect::<Vec<_>>().join(". ")
    );
    doc(ctx, t, l, h, &title, &css, &b)
}

fn dumbbell(b: &mut String, cx: f64, cy: f64, col: &str) {
    let _ = write!(
        b,
        r#"<g fill="{col}"><rect x="{}" y="{}" width="32" height="4" rx="2"/><rect x="{}" y="{}" width="6" height="22" rx="2"/><rect x="{}" y="{}" width="6" height="22" rx="2"/><rect x="{}" y="{}" width="4" height="12" rx="2"/><rect x="{}" y="{}" width="4" height="12" rx="2"/></g>"#,
        cx - 16.0, cy - 2.0, cx - 14.0, cy - 11.0, cx + 8.0, cy - 11.0, cx - 20.0, cy - 6.0, cx + 16.0, cy - 6.0
    );
}

fn book(b: &mut String, cx: f64, cy: f64, col: &str) {
    let _ = write!(
        b,
        r#"<path d="M{a} {t1} Q{l2} {t0} {cx} {t2} Q{r2} {t0} {e} {t1} V{b1} Q{r2} {b0} {cx} {b2} Q{l2} {b0} {a} {b1} Z M{cx} {t2} V{b2}" fill="none" stroke="{col}" stroke-width="2.5" stroke-linejoin="round"/>"#,
        a = cx - 18.0,
        e = cx + 18.0,
        l2 = cx - 9.0,
        r2 = cx + 9.0,
        t0 = cy - 15.0,
        t1 = cy - 11.0,
        t2 = cy - 9.0,
        b0 = cy + 8.0,
        b1 = cy + 12.0,
        b2 = cy + 13.0,
    );
}

// A small drawing of the Mochi desktop: two windows under the island and
// one bubble beside it.
fn mochi_scene(b: &mut String, t: &Theme, x: f64, y: f64, w: f64, h: f64) {
    // Boot sequence: windows slide up, the island stretches open, then its
    // content and the bubble appear and the music bars start moving.
    let icx = x + w / 2.0;
    let _ = write!(
        b,
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="14" fill="{c2}"/><rect class="up" style="animation-delay:.5s" x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="8" fill="{bg}" stroke="{bd}"/><rect class="up" style="animation-delay:.62s" x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="8" fill="{bg}" stroke="{bd}"/><rect class="isl" style="animation-delay:.8s;animation-duration:1.1s" x="{:.1}" y="{:.1}" width="200" height="34" rx="17" fill="{isl}"/><g class="in" style="animation-delay:1.35s"><rect x="{:.1}" y="{:.1}" width="18" height="18" rx="5" fill="{acc}"/></g><g class="pop" style="animation-delay:1.5s"><circle cx="{:.1}" cy="{:.1}" r="17" fill="{isl}"/><circle cx="{:.1}" cy="{:.1}" r="5" fill="{red}"/></g>"#,
        x + 20.0,
        y + 64.0,
        w * 0.46,
        h - 84.0,
        x + w * 0.46 + 36.0,
        y + 78.0,
        w * 0.54 - 56.0,
        h - 98.0,
        icx - 100.0,
        y + 12.0,
        icx - 88.0,
        y + 20.0,
        icx + 124.0,
        y + 29.0,
        icx + 124.0,
        y + 29.0,
        c2 = t.card2,
        bg = t.bg,
        bd = t.border,
        isl = t.island,
        acc = t.accent,
        red = t.ansi[0],
    );
    anim(b, "in", 1.35);
    T::new(icx - 62.0, y + 34.0, 14.0, t.island_text).mono().put(b, "now playing");
    for (i, (hh, d)) in [(14.0, 0.0), (8.0, 0.3), (12.0, 0.15)].iter().enumerate() {
        let _ = write!(
            b,
            r#"<rect class="eq" x="{:.1}" y="{:.1}" width="4" height="{hh}" rx="2" fill="{}" style="animation-delay:{d}s"/>"#,
            icx + 68.0 + i as f64 * 7.0,
            y + 29.0 - hh / 2.0,
            t.accent
        );
    }
    b.push_str("</g>");
}

// The Fastwarden shield, from its own logo: the outline draws itself, then it
// fills in. Masked logins slide in on its left, and an SSH request on its right.
const SHIELD: &str = "M64 25L96 35V64C96 84 83 96 64 104C45 96 32 84 32 64V63H44V53H32V48H48V38H32V35ZM61.5 64.5A11 11 0 1 1 72.5 64.5L77 83H57Z";

fn fastwarden_scene(b: &mut String, t: &Theme, x: f64, y: f64, w: f64, h: f64, mobile: bool) {
    let cx = x + w / 2.0;
    let mauve = t.lanes[3];
    let _ = write!(
        b,
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="14" fill="{}"/><g class="float" style="animation-delay:2s"><g transform="translate({:.1} {:.1}) scale(1.15) translate(11.5 0) skewX(-12)"><path d="{SHIELD}" pathLength="1" fill="{mauve}" fill-rule="evenodd" stroke="{mauve}" stroke-width="4" stroke-linejoin="round" stroke-dasharray="1" style="animation:draw 1.1s cubic-bezier(.65,0,.35,1) .6s both,fill .5s ease-out 1.5s both"/></g></g>"#,
        t.card2,
        cx - 64.0 * 1.15,
        y + h / 2.0 - 64.0 * 1.15,
    );
    if mobile {
        return;
    }
    // Three logins on the left, their passwords masked.
    let lx = cx - 370.0;
    for (i, (site, dots)) in [("github.com", 10), ("unxwares.com", 12), ("proxmox.lan", 9)].iter().enumerate() {
        let ry = y + 26.0 + i as f64 * 36.0;
        anim(b, "lt", 1.0 + i as f64 * 0.15);
        let _ = write!(
            b,
            r#"<rect x="{lx:.1}" y="{ry:.1}" width="250" height="28" rx="8" fill="{}" stroke="{}"/><circle cx="{:.1}" cy="{:.1}" r="5" fill="{}"/>"#,
            t.bg,
            t.border,
            lx + 16.0,
            ry + 14.0,
            t.lanes[i]
        );
        T::new(lx + 30.0, ry + 19.0, 13.0, t.text).mono().put(b, site);
        T::new(lx + 150.0, ry + 19.0, 13.0, t.sub).mono().put(b, &"•".repeat(*dots));
        b.push_str("</g>");
    }
    // The question Fastwarden asks before an SSH key is used.
    let sx = cx + 120.0;
    anim(b, "rt", 1.6);
    let _ = write!(b, r#"<rect x="{sx:.1}" y="{:.1}" width="250" height="100" rx="10" fill="{}" stroke="{}"/>"#, y + 28.0, t.bg, t.border);
    T::new(sx + 16.0, y + 54.0, 13.0, t.sub).mono().put(b, "ssh wants a key");
    T::new(sx + 16.0, y + 76.0, 14.0, t.text).mono().put(b, "git@github.com");
    let _ = write!(b, r#"<rect x="{:.1}" y="{:.1}" width="70" height="24" rx="7" fill="{mauve}"/>"#, sx + 164.0, y + 94.0);
    let ink = if contrast(t.island, mauve) > contrast(t.bg, mauve) { t.island } else { t.bg };
    T::new(sx + 177.0, y + 111.0, 13.0, ink).mono().w(600).put(b, "allow");
    b.push_str("</g>");
}

fn projects(ctx: &Ctx, t: &Theme, l: &Layout) -> String {
    let mut b = String::new();
    let cx = l.w / 2.0;
    island_label(&mut b, t, cx, 50.0, "projects");

    struct Card<'a> {
        x: f64,
        w: f64,
        title: &'a str,
        tags: &'a str,
        lines: Vec<String>,
    }
    let (cards, stacked) = if l.mobile {
        let w = l.w - 2.0 * l.pad;
        (
            vec![
                Card { x: l.pad, w, title: "Mochi", tags: c::MOCHI_TAGS, lines: wrap(c::MOCHI_DESC, w - 56.0, 22.0, 400) },
                Card { x: l.pad, w, title: "Abordage", tags: c::ABORDAGE_TAGS, lines: wrap(c::ABORDAGE_DESC, w - 56.0, 22.0, 400) },
                Card { x: l.pad, w, title: "Fastwarden", tags: c::FASTWARDEN_TAGS, lines: wrap(c::FASTWARDEN_DESC, w - 56.0, 22.0, 400) },
            ],
            true,
        )
    } else {
        (
            vec![
                Card { x: 56.0, w: 700.0, title: "Mochi", tags: c::MOCHI_TAGS, lines: wrap(c::MOCHI_DESC, 644.0, 21.0, 400) },
                Card { x: 780.0, w: 364.0, title: "Abordage", tags: c::ABORDAGE_TAGS, lines: wrap(c::ABORDAGE_DESC, 308.0, 21.0, 400) },
                Card { x: 56.0, w: 1088.0, title: "Fastwarden", tags: c::FASTWARDEN_TAGS, lines: wrap(c::FASTWARDEN_DESC, 1032.0, 21.0, 400) },
            ],
            false,
        )
    };
    let size = if l.mobile { 22.0 } else { 21.0 };
    let card_h = |card: &Card| 292.0 + (card.lines.len() as f64 - 1.0) * 30.0 + 36.0;
    // On desktop Mochi and Abordage share the first row at the same height,
    // and Fastwarden takes the full width of the second row.
    let same_h = cards[..2].iter().map(card_h).fold(0.0, f64::max);
    let mut y = 100.0;
    for (i, card) in cards.iter().enumerate() {
        let own_row = stacked || i == 2;
        let ch = if own_row { card_h(card) } else { same_h };
        let cy = if own_row { y } else { 100.0 };
        let _ = write!(
            b,
            r#"<g class="up" style="animation-delay:{}s"><rect x="{}" y="{cy}" width="{}" height="{ch}" rx="22" fill="{}" stroke="{}" stroke-width="2"/>"#,
            0.15 + i as f64 * 0.18,
            card.x,
            card.w,
            t.card,
            t.border
        );
        let (vx, vy, vw) = (card.x + 22.0, cy + 22.0, card.w - 44.0);
        if i == 0 {
            mochi_scene(&mut b, t, vx, vy, vw, 156.0);
        } else if i == 2 {
            fastwarden_scene(&mut b, t, vx, vy, vw, 156.0, l.mobile);
        } else {
            let _ = write!(
                b,
                r#"<rect x="{vx}" y="{vy}" width="{vw}" height="156" rx="14" fill="{}"/><g class="float" style="animation-delay:1.4s"><g class="pop" style="animation-delay:.7s"><image href="{}" x="{:.1}" y="{:.1}" width="124" height="124"/></g></g>"#,
                t.card2,
                ctx.abordage,
                vx + vw / 2.0 - 62.0,
                vy + 16.0
            );
        }
        let tx = card.x + 28.0;
        T::new(tx, cy + 224.0, 38.0, t.text).w(800).put(&mut b, card.title);
        T::new(tx, cy + 256.0, 17.0, t.sub).mono().put(&mut b, card.tags);
        for (j, line) in card.lines.iter().enumerate() {
            T::new(tx, cy + 294.0 + j as f64 * 30.0, size, t.text).put(&mut b, line);
        }
        b.push_str("</g>");
        if own_row {
            y += ch + 24.0;
        } else if i == 1 {
            y = 100.0 + same_h + 24.0;
        }
    }
    let h = y + 20.0;
    let title = format!(
        "Projects. Mochi: {} Abordage: {} Fastwarden: {}",
        c::MOCHI_DESC,
        c::ABORDAGE_DESC,
        c::FASTWARDEN_DESC
    );
    let css = ".eq{transform-box:fill-box;transform-origin:center;animation:eq .9s ease-in-out infinite alternate}@keyframes eq{from{transform:scaleY(.35)}to{transform:scaleY(1)}}@keyframes fill{from{fill-opacity:0}}";
    doc(ctx, t, l, h, &title, css, &b)
}

fn stack(ctx: &Ctx, t: &Theme, l: &Layout) -> String {
    let mut b = String::new();
    let cx = l.w / 2.0;
    island_label(&mut b, t, cx, 50.0, "stack");

    let (chip_h, chip_size, gap, pad) = (40.0, 18.0, 10.0, 16.0);
    let core_fill = blend(t.accent, t.bg, 0.16);
    let (chips_x0, chips_x1) = if l.mobile { (l.pad, l.w - l.pad) } else { (300.0, l.w - l.pad) };
    // Chips pop in at scattered times with a springy bounce. The order looks
    // random but comes from a fixed seed, so every build gives the same SVG.
    let mut seed: u32 = 0x9e37_79b9;
    let mut last = 0.0f64;
    let (icon_s, icon_gap) = (20.0, 9.0);
    let chip_w = |label: &str| mono_w(label, chip_size) + pad * 2.0 + icon_s + icon_gap;
    let mut chip = |b: &mut String, x: f64, y: f64, label: &str, core: bool| {
        let w = chip_w(label);
        let (fill, stroke) = if core { (core_fill.as_str(), t.lanes[0]) } else { (t.card, t.border) };
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let delay = 0.3 + (seed % 1000) as f64 / 1000.0 * 1.4;
        last = last.max(delay);
        anim(b, "bnc", delay);
        let _ = write!(
            b,
            r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{chip_h}" rx="10" fill="{fill}" stroke="{stroke}" stroke-width="2"/>"#
        );
        ctx.stack_icon(c::stack_icon(label)).put(b, x + pad - 2.0, y + (chip_h - icon_s) / 2.0, icon_s, t.text);
        T::new(x + pad - 2.0 + icon_s + icon_gap, y + 26.0, chip_size, t.text).mono().put(b, label);
        b.push_str("</g>");
        w
    };

    let mut y = 104.0;
    for (gi, (group, items, core)) in c::STACK.iter().enumerate() {
        anim(&mut b, "lt", 0.25 + gi as f64 * 0.22);
        if l.mobile {
            T::new(l.pad, y + 22.0, 22.0, t.text).w(700).put(&mut b, group);
        } else {
            T::new(l.pad, y + 27.0, 22.0, t.text).w(700).put(&mut b, group);
        }
        b.push_str("</g>");
        if l.mobile {
            y += 38.0;
        }
        let mut x = chips_x0;
        for item in items.iter() {
            let w = chip_w(item);
            if x + w > chips_x1 {
                x = chips_x0;
                y += chip_h + gap;
            }
            x += chip(&mut b, x, y, item, core.contains(item)) + gap;
        }
        y += chip_h + if l.mobile { 26.0 } else { 22.0 };
    }
    y += 8.0;
    let lx = if l.mobile { l.pad } else { chips_x0 };
    anim(&mut b, "in", last + 0.4);
    let _ = write!(
        b,
        r#"<rect x="{lx}" y="{:.1}" width="22" height="22" rx="6" fill="{core_fill}" stroke="{}" stroke-width="2"/>"#,
        y,
        t.lanes[0]
    );
    T::new(lx + 34.0, y + 17.0, 19.0, t.sub).put(&mut b, "main stack");
    b.push_str("</g>");
    let h = y + 60.0;
    let title = format!(
        "Stack. {}",
        c::STACK.iter().map(|(g, items, _)| format!("{g}: {}", items.join(", "))).collect::<Vec<_>>().join(". ")
    );
    let css = ".bnc{transform-box:fill-box;transform-origin:center;animation:bnc .9s linear both}@keyframes bnc{0%{opacity:0;transform:scale(.4);animation-timing-function:cubic-bezier(.2,.7,.4,1)}45%{opacity:1;transform:scale(1.12);animation-timing-function:ease-in-out}65%{transform:scale(.95)}82%{transform:scale(1.03)}100%{transform:scale(1)}}";
    doc(ctx, t, l, h, &title, css, &b)
}

// UnxWares keeps its own brand blue in both themes.
fn unxwares(ctx: &Ctx, t: &Theme, l: &Layout) -> String {
    let mut b = String::new();
    let cx = l.w / 2.0;
    island_label(&mut b, t, cx, 50.0, "company");
    let h;
    // The logotype is unveiled left to right, then the role and the two
    // divisions slide in from opposite sides of the divider.
    let line = r#"stroke-opacity=".22" stroke-width="2" class="draw" pathLength="1" style="animation-delay:.5s;animation-duration:.9s""#;
    if l.mobile {
        let x = l.pad;
        logotype(&mut b, ctx, x, 100.0, 320.0);
        wipe(&mut b, x - 4.0, 96.0, 332.0, 66.0, BRAND_BG, 0.25, 1.0);
        anim(&mut b, "up", 0.6);
        T::new(x, 192.0, 23.0, BRAND_SUB).put(&mut b, c::UNX_ROLE);
        T::new(x, 234.0, 20.0, BRAND_LINK).mono().put(&mut b, c::UNX_URL);
        b.push_str("</g>");
        let _ = write!(b, r#"<line x1="{x}" y1="268" x2="{}" y2="268" stroke="{BRAND_TEXT}" {line}/>"#, l.w - l.pad);
        for (i, (name, desc)) in c::UNX_DIVISIONS.iter().enumerate() {
            let y = 316.0 + i as f64 * 84.0;
            anim(&mut b, "rt", 0.8 + i as f64 * 0.15);
            T::new(x, y, 28.0, BRAND_TEXT).w(700).put(&mut b, name);
            T::new(x, y + 34.0, 22.0, BRAND_SUB).put(&mut b, desc);
            b.push_str("</g>");
        }
        h = 500.0;
    } else {
        logotype(&mut b, ctx, 72.0, 102.0, 420.0);
        wipe(&mut b, 68.0, 96.0, 432.0, 88.0, BRAND_BG, 0.25, 1.0);
        anim(&mut b, "up", 0.6);
        T::new(72.0, 210.0, 24.0, BRAND_SUB).put(&mut b, c::UNX_ROLE);
        T::new(72.0, 264.0, 20.0, BRAND_LINK).mono().put(&mut b, c::UNX_URL);
        b.push_str("</g>");
        let _ = write!(b, r#"<line x1="600" y1="112" x2="600" y2="282" stroke="{BRAND_TEXT}" {line}/>"#);
        for (i, (name, desc)) in c::UNX_DIVISIONS.iter().enumerate() {
            let y = 156.0 + i as f64 * 92.0;
            anim(&mut b, "rt", 0.8 + i as f64 * 0.15);
            T::new(650.0, y, 30.0, BRAND_TEXT).w(700).put(&mut b, name);
            T::new(650.0, y + 36.0, 22.0, BRAND_SUB).put(&mut b, desc);
            b.push_str("</g>");
        }
        h = 340.0;
    }
    let title = format!(
        "UnxWares, {}. {}",
        c::UNX_ROLE,
        c::UNX_DIVISIONS.iter().map(|(n, d)| format!("{n}: {d}")).collect::<Vec<_>>().join(". ")
    );
    doc_with_bg(ctx, l, h, &title, "", &b, BRAND_BG, BRAND_BG)
}

// Status: an RPG character sheet, off-duty skills included.
fn status(ctx: &Ctx, t: &Theme, l: &Layout) -> String {
    let mut b = String::new();
    let cx = l.w / 2.0;
    island_label(&mut b, t, cx, 50.0, "status");
    // The window frame draws itself, the character pops in and idles, the
    // stats fill in, then the dumbbell lifts and the skull sways.
    let css = ".bob{animation:bob 2.4s ease-in-out 1s infinite alternate}@keyframes bob{from{transform:translateY(0)}to{transform:translateY(-7px)}}\
.lift{animation:lift 1.3s ease-in-out 2s infinite alternate}@keyframes lift{to{transform:translateY(-4px)}}\
.sway{transform-box:fill-box;transform-origin:center bottom;animation:sway 2.6s ease-in-out 2.2s infinite alternate}@keyframes sway{from{transform:rotate(-9deg)}to{transform:rotate(9deg)}}";

    let (wx, wy, ww) = (l.pad, 100.0, l.w - 2.0 * l.pad);
    let (ax, ay, asz) = if l.mobile { (cx - 75.0, wy + 36.0, 150.0) } else { (wx + 40.0, wy + 40.0, 200.0) };
    let (kx, ky, vdx) = if l.mobile { (wx + 32.0, wy + 236.0, 92.0) } else { (wx + 290.0, wy + 72.0, 92.0) };
    let row_h = 46.0;
    // On desktop the off-duty block is centred in the space right of the divider.
    let divider_x = wx + 680.0;
    let block_w = 76.0
        + c::OFF_DUTY
            .iter()
            .enumerate()
            .map(|(i, (s, d))| sans_w(s, 25.0, 700).max(sans_w(d, 19.0, 400) * 0.95 + if i == 1 { 28.0 } else { 0.0 }))
            .fold(0.0, f64::max);
    let (ox, oy) = if l.mobile {
        (wx + 32.0, ky + 4.0 * row_h + 30.0)
    } else {
        (divider_x + (wx + ww - divider_x - block_w) / 2.0, wy + 70.0)
    };
    let wh = if l.mobile { oy - wy + 204.0 } else { 284.0 };

    let _ = write!(
        b,
        r#"<rect x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="20" fill="{}"/><rect class="draw" pathLength="1" x="{wx}" y="{wy}" width="{ww}" height="{wh}" rx="20" fill="none" stroke="{}" stroke-width="2" style="animation-duration:1.8s;animation-delay:.2s"/><g class="bob"><g class="pop" style="animation-delay:.4s"><clipPath id="av"><rect x="{ax}" y="{ay}" width="{asz}" height="{asz}" rx="20"/></clipPath><image href="{}" x="{ax}" y="{ay}" width="{asz}" height="{asz}" clip-path="url(#av)"/></g></g>"#,
        t.card,
        t.lanes[0],
        ctx.avatar
    );
    for (i, (k, v)) in c::STATUS.iter().enumerate() {
        let y = ky + i as f64 * row_h;
        anim(&mut b, "lt", 0.7 + i as f64 * 0.12);
        T::new(kx, y, 18.0, t.accent_ink).mono().put(&mut b, k);
        T::new(kx + vdx, y, 24.0, t.text).w(700).put(&mut b, v);
        b.push_str("</g>");
    }
    let divider = r#"stroke-width="2" class="draw" pathLength="1" style="animation-delay:1s;animation-duration:.8s""#;
    if l.mobile {
        let _ = write!(b, r#"<line x1="{}" y1="{:.1}" x2="{}" y2="{:.1}" stroke="{}" {divider}/>"#, kx, oy - 34.0, wx + ww - 32.0, oy - 34.0, t.border);
    } else {
        let _ = write!(b, r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" {divider}/>"#, divider_x, wy + 40.0, divider_x, wy + wh - 40.0, t.border);
    }
    anim(&mut b, "in", 1.1);
    T::new(ox, oy, 18.0, t.accent_ink).mono().put(&mut b, "off-duty");
    b.push_str("</g>");
    for (i, (skill, detail)) in c::OFF_DUTY.iter().enumerate() {
        let ty = oy + 24.0 + i as f64 * 80.0;
        let d = 1.2 + i as f64 * 0.18;
        let _ = write!(b, r#"<g class="pop" style="animation-delay:{d:.2}s"><rect x="{ox}" y="{ty}" width="56" height="56" rx="14" fill="{}"/>"#, t.card2);
        if i == 0 {
            b.push_str(r#"<g class="lift">"#);
            dumbbell(&mut b, ox + 28.0, ty + 28.0, t.text);
            b.push_str("</g>");
        } else {
            book(&mut b, ox + 28.0, ty + 29.0, t.text);
        }
        b.push_str("</g>");
        anim(&mut b, "lt", d + 0.08);
        T::new(ox + 76.0, ty + 25.0, 25.0, t.text).w(700).put(&mut b, skill);
        T::new(ox + 76.0, ty + 51.0, 19.0, t.sub).put(&mut b, detail);
        if i == 1 {
            b.push_str(r#"<g class="sway">"#);
            jolly_roger(&mut b, ox + 76.0 + sans_w(detail, 19.0, 400) * 0.95 + 18.0, ty + 45.0, t.sub, t.card);
            b.push_str("</g>");
        }
        b.push_str("</g>");
    }
    let h = wy + wh + 40.0;
    let title = format!(
        "Status. {}. Off-duty: {}.",
        c::STATUS.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", "),
        c::OFF_DUTY.iter().map(|(s, d)| format!("{s} ({d})")).collect::<Vec<_>>().join(", ")
    );
    doc(ctx, t, l, h, &title, css, &b)
}

/// A generic skull and crossbones, about 20px wide. `hole` paints the eyes.
fn jolly_roger(b: &mut String, cx: f64, cy: f64, col: &str, hole: &str) {
    let _ = write!(
        b,
        r#"<g stroke="{col}" stroke-width="2.2" stroke-linecap="round"><path d="M{l} {y1} L{r} {y2} M{r} {y1} L{l} {y2}"/></g><path d="M{sx} {sy} a7 7 0 1 1 10 0 v3.5 h-10 z" fill="{col}"/><circle cx="{e1}" cy="{ey}" r="1.9" fill="{hole}"/><circle cx="{e2}" cy="{ey}" r="1.9" fill="{hole}"/>"#,
        l = cx - 10.0,
        r = cx + 10.0,
        y1 = cy + 2.0,
        y2 = cy + 10.0,
        sx = cx - 5.0,
        sy = cy - 1.0,
        e1 = cx - 2.8,
        e2 = cx + 2.8,
        ey = cy - 5.5,
    );
}

/// The official UnxWares logo, mark and name, in its white version for dark backgrounds,
/// from the brand guidelines (capital W since 2026-11-02). The copy in gen/img
/// has its viewBox cropped to the drawing, without the 15-unit margin.
fn logotype(b: &mut String, ctx: &Ctx, x: f64, y: f64, w: f64) {
    let h = w * 125.5287 / 713.3960;
    let _ = write!(
        b,
        r#"<image href="{}" x="{x}" y="{y}" width="{w}" height="{h:.1}"><title>UnxWares</title></image>"#,
        ctx.unx_logotype
    );
}

/// The square that carries a contact's logo, in that brand's own colour.
fn contact_tile(b: &mut String, ctx: &Ctx, key: &str, x: f64, y: f64, size: f64) {
    let (fill, icon) = match key {
        "linkedin" => ("#0a66c2", &ctx.linkedin),
        _ => ("#5865f2", &ctx.discord),
    };
    let s = size * 0.54;
    let _ = write!(
        b,
        r##"<rect x="{x}" y="{y}" width="{size}" height="{size}" rx="{:.1}" fill="{fill}"/><!-- Icon: Font Awesome Free 6.5.2, CC BY 4.0, https://fontawesome.com/license/free --><svg x="{:.1}" y="{:.1}" width="{s:.1}" height="{s:.1}" viewBox="{}"><path d="{}" fill="#ffffff"/></svg>"##,
        size * 0.26,
        x + (size - s) / 2.0,
        y + (size - s) / 2.0,
        icon.view_box,
        icon.d
    );
}

/// Arrow in a corner: tells the reader the image opens a page.
fn open_arrow(b: &mut String, x: f64, y: f64, col: &str) {
    let _ = write!(
        b,
        r#"<path class="nudge" style="animation-delay:1.5s" d="M{} {} L{} {} M{} {} H{} V{}" fill="none" stroke="{col}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
        x - 16.0, y + 16.0, x, y, x - 12.0, y, x, y + 12.0
    );
}

/// One social card. Each is its own image so the README can wrap it in its
/// own link: an SVG shown through <img> cannot hold clickable links.
pub fn contact_card(ctx: &Ctx, t: &Theme, mobile: bool, which: usize) -> String {
    let ct = &c::CONTACT[which];
    let mut b = String::new();
    let h;
    let l;
    let base = which as f64 * 0.15;
    if mobile {
        l = Layout { mobile, w: 400.0, pad: 28.0 };
        anim(&mut b, "pop", 0.15 + base);
        contact_tile(&mut b, ctx, ct.key, 140.0, 40.0, 120.0);
        b.push_str("</g>");
        anim(&mut b, "up", 0.4 + base);
        T::new(200.0, 206.0, 27.0, t.accent_ink).w(700).anchor("middle").put(&mut b, ct.label);
        T::new(200.0, 250.0, 36.0, t.text).w(700).anchor("middle").put(&mut b, ct.value);
        b.push_str("</g>");
        h = 286.0;
    } else {
        l = Layout { mobile, w: 600.0, pad: 32.0 };
        anim(&mut b, "pop", 0.15 + base);
        contact_tile(&mut b, ctx, ct.key, 36.0, 36.0, 104.0);
        b.push_str("</g>");
        for (i, (y, size, col, s)) in [(82.0, 22.0, t.accent_ink, ct.label), (126.0, 36.0, t.text, ct.value)].into_iter().enumerate() {
            anim(&mut b, "lt", 0.35 + base + i as f64 * 0.1);
            T::new(168.0, y, size, col).w(700).put(&mut b, s);
            b.push_str("</g>");
        }
        open_arrow(&mut b, 562.0, 38.0, t.sub);
        h = 176.0;
    }
    let title = format!("{}: {}. Opens {}", ct.label, ct.value, ct.url);
    doc(ctx, t, &l, h, &title, "", &b)
}

/// The closing panel: the address to write to. The README links it to mailto:.
pub fn mail(ctx: &Ctx, t: &Theme, l: &Layout) -> String {
    let mut b = String::new();
    let cx = l.w / 2.0;
    island_label(&mut b, t, cx, 50.0, "contact");
    let envelope = |b: &mut String, x: f64, y: f64, size: f64| {
        let (w, hh) = (size * 0.56, size * 0.4);
        let (ex, ey) = (x + (size - w) / 2.0, y + (size - hh) / 2.0);
        let _ = write!(
            b,
            r#"<rect x="{x}" y="{y}" width="{size}" height="{size}" rx="{:.1}" fill="{}"/><g fill="none" stroke="{}" stroke-width="{:.1}" stroke-linejoin="round" stroke-linecap="round"><rect x="{ex:.1}" y="{ey:.1}" width="{w:.1}" height="{hh:.1}" rx="3"/><path d="M{ex:.1} {:.1} L{:.1} {:.1} L{:.1} {:.1}"/></g>"#,
            size * 0.26,
            t.accent,
            t.bg,
            size * 0.045,
            ey + 2.0,
            x + size / 2.0,
            ey + hh * 0.58,
            ex + w,
            ey + 2.0
        );
    };
    // The envelope pops in and floats; the address is revealed left to right.
    let h;
    if l.mobile {
        b.push_str(r#"<g class="float" style="animation-delay:1.2s">"#);
        anim(&mut b, "pop", 0.3);
        envelope(&mut b, l.pad, 104.0, 84.0);
        b.push_str("</g></g>");
        anim(&mut b, "lt", 0.5);
        T::new(l.pad, 238.0, 18.0, t.accent_ink).mono().put(&mut b, "mail");
        b.push_str("</g>");
        T::new(l.pad, 280.0, 31.0, t.text).w(700).put(&mut b, c::MAIL);
        wipe(&mut b, l.pad - 4.0, 248.0, l.w - 2.0 * l.pad + 8.0, 44.0, t.bg, 0.6, 0.9);
        anim(&mut b, "up", 1.1);
        for (i, line) in wrap(c::MAIL_NOTE, l.w - 2.0 * l.pad, 22.0, 400).iter().enumerate() {
            T::new(l.pad, 322.0 + i as f64 * 30.0, 22.0, t.sub).put(&mut b, line);
        }
        b.push_str("</g>");
        h = 410.0;
    } else {
        b.push_str(r#"<g class="float" style="animation-delay:1.2s">"#);
        anim(&mut b, "pop", 0.3);
        envelope(&mut b, 72.0, 104.0, 120.0);
        b.push_str("</g></g>");
        anim(&mut b, "lt", 0.5);
        T::new(228.0, 132.0, 18.0, t.accent_ink).mono().put(&mut b, "mail");
        b.push_str("</g>");
        T::new(228.0, 184.0, 46.0, t.text).w(700).put(&mut b, c::MAIL);
        wipe(&mut b, 224.0, 140.0, sans_w(c::MAIL, 46.0, 700) + 20.0, 58.0, t.bg, 0.6, 0.9);
        anim(&mut b, "up", 1.1);
        T::new(228.0, 222.0, 22.0, t.sub).put(&mut b, c::MAIL_NOTE);
        b.push_str("</g>");
        open_arrow(&mut b, l.w - 56.0, 104.0, t.sub);
        h = 280.0;
    }
    let title = format!("Contact: {}. {}", c::MAIL, c::MAIL_NOTE);
    doc(ctx, t, l, h, &title, "", &b)
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

// Contributions: the real GitHub calendar, then what I did upstream.
fn contributions(ctx: &Ctx, t: &Theme, l: &Layout) -> String {
    let mut b = String::new();
    let cx = l.w / 2.0;
    island_label(&mut b, t, cx, 50.0, "contributions");

    let cal = &ctx.calendar;
    // Mobile keeps the last 26 weeks so the cells stay readable.
    let weeks = if l.mobile { &cal.weeks[cal.weeks.len().saturating_sub(26)..] } else { &cal.weeks[..] };
    let (cell, gap) = if l.mobile { (16.0, 4.0) } else { (15.0, 4.0) };
    let step = cell + gap;
    let grid_w = weeks.len() as f64 * step - gap;
    let (gx, gy) = ((l.w - grid_w) / 2.0, 132.0);

    // Levels: 0 for empty days, then quartiles of the days with activity.
    let mut active: Vec<u32> = weeks.iter().flatten().map(|(_, n)| *n).filter(|n| *n > 0).collect();
    active.sort_unstable();
    let q = |p: f64| active.get(((active.len() as f64 - 1.0) * p) as usize).copied().unwrap_or(1);
    let (q1, q2, q3) = (q(0.25), q(0.5), q(0.75));
    let level = |n: u32| match n {
        0 => 0,
        n if n <= q1 => 1,
        n if n <= q2 => 2,
        n if n <= q3 => 3,
        _ => 4,
    };
    let colours = [
        t.card2.to_string(),
        blend(t.accent, t.bg, 0.3),
        blend(t.accent, t.bg, 0.55),
        blend(t.accent, t.bg, 0.8),
        t.accent.to_string(),
    ];

    // Month labels above the first week of each month.
    let mut last_month = String::new();
    for (wi, week) in weeks.iter().enumerate() {
        let month = &week[0].0[5..7];
        if month != last_month {
            if !last_month.is_empty() || week[0].0[8..10].parse::<u32>().unwrap_or(1) <= 7 {
                let m: usize = month.parse().unwrap();
                if wi + 2 < weeks.len() {
                    anim(&mut b, "in", 0.3);
                    T::new(gx + wi as f64 * step, gy - 12.0, 14.0, t.sub).mono().put(&mut b, MONTHS[m - 1]);
                    b.push_str("</g>");
                }
            }
            last_month = month.to_string();
        }
    }

    // Cells pop in as a diagonal wave from the oldest day; the busiest days
    // keep glowing softly afterwards.
    let wave = 0.012;
    let mut seed: u32 = 0x2545_f491;
    for (wi, week) in weeks.iter().enumerate() {
        // The first week can start mid-week: align days on their weekday row.
        let offset = 7 - week.len();
        for (di, (_, n)) in week.iter().enumerate() {
            let row = if wi == 0 { di + offset } else { di };
            let lv = level(*n);
            let (x, y) = (gx + wi as f64 * step, gy + row as f64 * step);
            let delay = 0.35 + (wi + row) as f64 * wave;
            if lv == 4 {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let _ = write!(b, r#"<g class="tw" style="animation-delay:{:.2}s">"#, 2.0 + (seed % 1000) as f64 / 1000.0 * 3.0);
            }
            let _ = write!(
                b,
                r#"<rect class="pop" x="{x:.1}" y="{y:.1}" width="{cell}" height="{cell}" rx="4" fill="{}" style="animation-delay:{delay:.2}s"/>"#,
                colours[lv]
            );
            if lv == 4 {
                b.push_str("</g>");
            }
        }
    }
    let wave_end = 0.35 + (weeks.len() + 7) as f64 * wave;

    let cap_y = gy + 7.0 * step + 30.0;
    anim(&mut b, "up", wave_end);
    let _ = write!(
        b,
        r#"<text x="{gx:.1}" y="{cap_y:.1}" class="s" font-size="20" fill="{}"><tspan font-weight="700" fill="{}">{}</tspan> contributions in the last year</text>"#,
        t.sub, t.text, cal.total
    );
    if !l.mobile {
        let lx = gx + grid_w - 5.0 * step - 46.0;
        T::new(lx - 10.0, cap_y, 16.0, t.sub).anchor("end").put(&mut b, "less");
        for (i, col) in colours.iter().enumerate() {
            let _ = write!(b, r#"<rect x="{:.1}" y="{:.1}" width="{cell}" height="{cell}" rx="4" fill="{col}"/>"#, lx + i as f64 * step, cap_y - 13.0);
        }
        T::new(lx + 5.0 * step + 6.0, cap_y, 16.0, t.sub).put(&mut b, "more");
    }
    b.push_str("</g>");

    // Upstream work.
    let head_y = cap_y + 64.0;
    anim(&mut b, "lt", wave_end + 0.1);
    T::new(l.pad, head_y, 18.0, t.accent_ink).mono().put(&mut b, "upstream");
    b.push_str("</g>");
    let cols = if l.mobile { 1 } else { 3 };
    let col_gap = 20.0;
    let card_w = (l.w - 2.0 * l.pad - col_gap * (cols as f64 - 1.0)) / cols as f64;
    let desc_size = if l.mobile { 20.0 } else { 17.0 };
    let descs: Vec<Vec<String>> = c::UPSTREAM.iter().map(|u| wrap(u.desc, card_w - 40.0, desc_size, 400)).collect();
    let max_lines = descs.iter().map(Vec::len).max().unwrap_or(1) as f64;
    let card_h = 138.0 + (max_lines - 1.0) * (desc_size + 6.0) + 22.0;
    let top = head_y + 22.0;
    for (i, u) in c::UPSTREAM.iter().enumerate() {
        let (col, row) = (i % cols, i / cols);
        let x = l.pad + col as f64 * (card_w + col_gap);
        let y = top + row as f64 * (card_h + col_gap);
        anim(&mut b, "up", wave_end + 0.25 + i as f64 * 0.1);
        let _ = write!(b, r#"<rect x="{x:.1}" y="{y:.1}" width="{card_w:.1}" height="{card_h:.1}" rx="18" fill="{}" stroke="{}" stroke-width="2"/>"#, t.card, t.border);
        let (lx, ly, ls) = (x + 20.0, y + 20.0, 48.0);
        match u.logo {
            c::Logo::Image(file) => {
                let _ = write!(
                    b,
                    r##"<rect x="{lx}" y="{ly}" width="{ls}" height="{ls}" rx="12" fill="#ffffff"/><clipPath id="lg{i}"><rect x="{lx}" y="{ly}" width="{ls}" height="{ls}" rx="12"/></clipPath><image href="{}" x="{lx}" y="{ly}" width="{ls}" height="{ls}" clip-path="url(#lg{i})"/>"##,
                    ctx.image(file)
                );
            }
            c::Logo::Mark(mark) => {
                let (bg, fg) = if mark == "[m]" { ("#000000", "#ffffff") } else { (t.card2, t.text) };
                let _ = write!(b, r#"<rect x="{lx}" y="{ly}" width="{ls}" height="{ls}" rx="12" fill="{bg}"/>"#);
                T::new(lx + ls / 2.0, ly + 31.0, 19.0, fg).mono().w(600).anchor("middle").put(&mut b, mark);
            }
        }
        T::new(x + 82.0, y + 42.0, 22.0, t.text).w(700).put(&mut b, u.org);
        T::new(x + 82.0, y + 64.0, 13.0, t.sub).mono().put(&mut b, u.repo);
        let tag_col = if u.merged { t.lanes[2] } else { t.lanes[3] };
        let tag_w = 30.0 + mono_w(u.tag, 14.0);
        let _ = write!(
            b,
            r#"<rect x="{:.1}" y="{:.1}" width="{tag_w:.1}" height="28" rx="8" fill="{}"/><circle cx="{:.1}" cy="{:.1}" r="4" fill="{tag_col}"/>"#,
            x + 20.0,
            y + 86.0,
            blend(tag_col, t.card, 0.18),
            x + 34.0,
            y + 100.0
        );
        T::new(x + 44.0, y + 105.0, 14.0, t.text).mono().put(&mut b, u.tag);
        for (j, line) in descs[i].iter().enumerate() {
            T::new(x + 20.0, y + 142.0 + j as f64 * (desc_size + 6.0), desc_size, t.sub).put(&mut b, line);
        }
        b.push_str("</g>");
    }
    let rows = c::UPSTREAM.len().div_ceil(cols) as f64;
    let h = top + rows * (card_h + col_gap) + 20.0;
    let css = ".tw{animation:tw 2.6s ease-in-out infinite alternate}@keyframes tw{from{opacity:1}to{opacity:.45}}";
    let title = format!(
        "{} contributions on GitHub in the last year. Upstream: {}",
        cal.total,
        c::UPSTREAM.iter().map(|u| format!("{} ({}, {}): {}", u.org, u.repo, u.tag, u.desc)).collect::<Vec<_>>().join(" ")
    );
    doc(ctx, t, l, h, &title, css, &b)
}
