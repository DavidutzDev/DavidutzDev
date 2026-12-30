//! Theme, contrast checks and the small SVG building blocks every panel uses.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

pub struct Theme {
    pub name: &'static str,
    pub bg: &'static str,
    pub card: &'static str,
    pub card2: &'static str,
    pub border: &'static str,
    pub text: &'static str,
    pub sub: &'static str,
    /// Fills and strokes (avatar ring, chips, dots).
    pub accent: &'static str,
    /// Accent used for text: on Latte the fill peach is too light to read.
    pub accent_ink: &'static str,
    /// The Mochi island stays dark in both themes, like a phone's.
    pub island: &'static str,
    pub island_text: &'static str,
    pub island_sub: &'static str,
    /// Git graph lanes, indexed like `content::BRANCHES`.
    pub lanes: [&'static str; 6],
    /// Swatches at the bottom of the fastfetch card.
    pub ansi: [&'static str; 8],
}

pub const BRAND_BG: &str = "#050c9c";
pub const BRAND_TEXT: &str = "#ffffff";
pub const BRAND_SUB: &str = "#dbe3ff";
pub const BRAND_LINK: &str = "#8caaff";

impl Theme {
    pub fn mocha() -> Self {
        Theme {
            name: "dark",
            bg: "#1e1e2e",
            card: "#181825",
            card2: "#313244",
            border: "#313244",
            text: "#cdd6f4",
            sub: "#a6adc8",
            accent: "#fab387",
            accent_ink: "#fab387",
            island: "#11111b",
            island_text: "#cdd6f4",
            island_sub: "#a6adc8",
            lanes: ["#fab387", "#f9e2af", "#a6e3a1", "#cba6f7", "#8caaff", "#94e2d5"],
            ansi: ["#f38ba8", "#fab387", "#f9e2af", "#a6e3a1", "#94e2d5", "#89b4fa", "#cba6f7", "#f5c2e7"],
        }
    }

    pub fn latte() -> Self {
        Theme {
            name: "light",
            bg: "#eff1f5",
            card: "#e6e9ef",
            card2: "#dce0e8",
            border: "#ccd0da",
            text: "#4c4f69",
            sub: "#5c5f77",
            accent: "#fe640b",
            accent_ink: "#b0400a",
            island: "#11111b",
            island_text: "#cdd6f4",
            island_sub: "#a6adc8",
            lanes: ["#e0550a", "#b7791f", "#2f8a1f", "#8839ef", "#1e3cdc", "#137a85"],
            ansi: ["#d20f39", "#fe640b", "#df8e1d", "#40a02b", "#179299", "#1e66f5", "#8839ef", "#ea76cb"],
        }
    }

    /// Stops the build when a text colour fails WCAG AA (4.5:1) or a graph
    /// stroke falls under 3:1 against the surface it sits on.
    pub fn validate(&self) {
        let chip = blend(self.accent, self.bg, 0.16);
        let text_pairs = [
            ("text/bg", self.text, self.bg),
            ("text/card", self.text, self.card),
            ("text/card2", self.text, self.card2),
            ("text/chip", self.text, chip.as_str()),
            ("sub/bg", self.sub, self.bg),
            ("sub/card", self.sub, self.card),
            ("accent_ink/bg", self.accent_ink, self.bg),
            ("accent_ink/card", self.accent_ink, self.card),
            ("island_text/island", self.island_text, self.island),
            ("island_sub/island", self.island_sub, self.island),
            ("brand_text", BRAND_TEXT, BRAND_BG),
            ("brand_sub", BRAND_SUB, BRAND_BG),
            ("brand_link", BRAND_LINK, BRAND_BG),
        ];
        let mut failed = false;
        for (label, fg, bg) in text_pairs {
            let r = contrast(fg, bg);
            if r < 4.5 {
                eprintln!("[{}] {label}: {fg} on {bg} = {r:.2}, needs 4.5", self.name);
                failed = true;
            }
        }
        for (i, lane) in self.lanes.iter().enumerate() {
            let r = contrast(lane, self.bg);
            if r < 3.0 {
                eprintln!("[{}] lane {i}: {lane} on {} = {r:.2}, needs 3.0", self.name, self.bg);
                failed = true;
            }
        }
        assert!(!failed, "contrast check failed for theme {}", self.name);
    }
}

fn rgb(hex: &str) -> [f64; 3] {
    let h = hex.trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap() as f64;
    [p(0), p(2), p(4)]
}

fn luminance(hex: &str) -> f64 {
    let c = rgb(hex).map(|v| {
        let s = v / 255.0;
        if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

pub fn contrast(a: &str, b: &str) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `fg` laid over `bg` at `alpha`, as a hex colour.
pub fn blend(fg: &str, bg: &str, alpha: f64) -> String {
    let (f, b) = (rgb(fg), rgb(bg));
    let m = |i: usize| (f[i] * alpha + b[i] * (1.0 - alpha)).round() as u8;
    format!("#{:02x}{:02x}{:02x}", m(0), m(1), m(2))
}

pub struct Layout {
    pub mobile: bool,
    pub w: f64,
    pub pad: f64,
}

impl Layout {
    pub fn new(mobile: bool) -> Self {
        if mobile {
            Layout { mobile, w: 600.0, pad: 32.0 }
        } else {
            Layout { mobile, w: 1200.0, pad: 56.0 }
        }
    }
}

/// A single-path brand icon (Font Awesome Free, CC BY 4.0).
pub struct Icon {
    pub view_box: String,
    pub d: String,
    /// Drawn as a 2-unit outline instead of a filled shape.
    pub stroke: bool,
}

impl Icon {
    /// The icon as a nested <svg> of the given size, in one colour.
    pub fn put(&self, b: &mut String, x: f64, y: f64, size: f64, col: &str) {
        let paint = if self.stroke {
            format!(r#"fill="none" stroke="{col}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round""#)
        } else {
            format!(r#"fill="{col}""#)
        };
        let _ = std::fmt::Write::write_fmt(
            b,
            format_args!(r#"<svg x="{x:.1}" y="{y:.1}" width="{size}" height="{size}" viewBox="{}"><path d="{}" {paint}/></svg>"#, self.view_box, self.d),
        );
    }
}

pub struct Ctx {
    fonts_css: String,
    pub avatar: String,
    pub abordage: String,
    pub unx_logotype: String,
    pub linkedin: Icon,
    pub discord: Icon,
    pub calendar: Calendar,
    img_dir: std::path::PathBuf,
}

/// The GitHub contribution calendar, from data/calendar.txt (see fetch.sh).
pub struct Calendar {
    pub total: u32,
    /// Oldest week first, each week Sunday first.
    pub weeks: Vec<Vec<(String, u32)>>,
}

impl Ctx {
    pub fn load(dir: &Path) -> Self {
        let font = |file: &str, family: &str, weight: u32| {
            let bytes = fs::read(dir.join("fonts").join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            format!(
                "@font-face{{font-family:{family};font-weight:{weight};src:url(data:font/woff2;base64,{})format('woff2')}}",
                base64(&bytes)
            )
        };
        let fonts_css = [
            font("gabarito-latin-400-normal.woff2", "G", 400),
            font("gabarito-latin-700-normal.woff2", "G", 700),
            font("gabarito-latin-800-normal.woff2", "G", 800),
            font("jetbrains-mono-latin-400-normal.woff2", "M", 400),
            font("jetbrains-mono-latin-600-normal.woff2", "M", 600),
        ]
        .concat();
        let img = |file: &str, mime: &str| {
            let bytes = fs::read(dir.join("img").join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            format!("data:{mime};base64,{}", base64(&bytes))
        };
        Ctx {
            fonts_css,
            avatar: img("avatar.png", "image/png"),
            abordage: img("abordage.svg", "image/svg+xml"),
            unx_logotype: img("unxwares-logo.svg", "image/svg+xml"),
            linkedin: icon(&dir.join("img/linkedin.svg")),
            discord: icon(&dir.join("img/discord.svg")),
            calendar: calendar(&dir.join("data/calendar.txt")),
            img_dir: dir.join("img"),
        }
    }
}

impl Ctx {
    /// Any image in gen/img as a data URI.
    pub fn image(&self, file: &str) -> String {
        let bytes = fs::read(self.img_dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        format!("data:image/png;base64,{}", base64(&bytes))
    }

    /// An icon from gen/img/stack, by file name without .svg.
    pub fn stack_icon(&self, slug: &str) -> Icon {
        icon(&self.img_dir.join("stack").join(format!("{slug}.svg")))
    }
}

fn calendar(path: &Path) -> Calendar {
    let src = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e} (run gen/fetch.sh)", path.display()));
    let mut lines = src.lines();
    let total = lines.next().and_then(|l| l.strip_prefix("total ")).and_then(|n| n.parse().ok()).expect("first line: total N");
    let weeks = lines
        .map(|l| {
            let tok: Vec<&str> = l.split_whitespace().collect();
            tok.chunks(2).map(|p| (p[0].to_string(), p[1].parse().unwrap())).collect()
        })
        .collect();
    Calendar { total, weeks }
}

fn icon(path: &Path) -> Icon {
    let src = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let attr = |name: &str| {
        let start = src.find(&format!(" {name}=\"")).unwrap_or_else(|| panic!("{name} missing in {}", path.display())) + name.len() + 3;
        src[start..].split('"').next().unwrap().to_string()
    };
    Icon { view_box: attr("viewBox"), d: attr("d"), stroke: src.contains(" stroke=\"currentColor\"") }
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('\'', "&#39;")
}

/// Width of a JetBrains Mono string: every glyph advances 0.6em.
pub fn mono_w(s: &str, size: f64) -> f64 {
    s.chars().count() as f64 * 0.6 * size
}

/// Rough width of a Gabarito string, used only for wrapping and spacing.
pub fn sans_w(s: &str, size: f64, weight: u32) -> f64 {
    let k = match weight {
        800 => 0.58,
        700 => 0.55,
        _ => 0.5,
    };
    s.chars().count() as f64 * k * size
}

pub fn wrap(s: &str, max: f64, size: f64, weight: u32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let next = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if sans_w(&next, size, weight) > max && !cur.is_empty() {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        } else {
            cur = next;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// One `<text>` element. `font` is "s" (Gabarito) or "m" (JetBrains Mono).
pub struct T<'a> {
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub weight: u32,
    pub font: &'a str,
    pub fill: &'a str,
    pub anchor: &'a str,
    pub extra: &'a str,
}

impl<'a> T<'a> {
    pub fn new(x: f64, y: f64, size: f64, fill: &'a str) -> Self {
        T { x, y, size, weight: 400, font: "s", fill, anchor: "start", extra: "" }
    }
    pub fn w(mut self, weight: u32) -> Self {
        self.weight = weight;
        self
    }
    pub fn mono(mut self) -> Self {
        self.font = "m";
        self
    }
    pub fn anchor(mut self, a: &'a str) -> Self {
        self.anchor = a;
        self
    }
    pub fn put(&self, out: &mut String, content: &str) {
        let _ = write!(
            out,
            r#"<text x="{:.1}" y="{:.1}" class="{}" font-size="{}" font-weight="{}" fill="{}" text-anchor="{}" {}>{}</text>"#,
            self.x,
            self.y,
            self.font,
            self.size,
            self.weight,
            self.fill,
            self.anchor,
            self.extra,
            esc(content)
        );
    }
}

/// The Mochi island used as every panel's section label: a dark pill with
/// an accent dot, centred at the top of the panel.
pub fn island_label(out: &mut String, t: &Theme, cx: f64, cy: f64, label: &str) {
    let size = 17.0;
    let w = 20.0 + 10.0 + 12.0 + mono_w(label, size) + 22.0;
    let x = cx - w / 2.0;
    let _ = write!(
        out,
        r#"<rect class="isl" x="{x:.1}" y="{:.1}" width="{w:.1}" height="40" rx="20" fill="{}"/><g class="in" style="animation-delay:.35s"><circle cx="{:.1}" cy="{cy}" r="5" fill="{}"/>"#,
        cy - 20.0,
        t.island,
        x + 25.0,
        t.accent
    );
    T::new(x + 42.0, cy + 6.0, size, t.island_text).mono().put(out, label);
    out.push_str("</g>");
}

pub fn doc(ctx: &Ctx, t: &Theme, l: &Layout, h: f64, title: &str, css: &str, body: &str) -> String {
    doc_with_bg(ctx, l, h, title, css, body, t.bg, t.border)
}

pub fn doc_with_bg(ctx: &Ctx, l: &Layout, h: f64, title: &str, css: &str, body: &str, bg: &str, border: &str) -> String {
    let w = l.w;
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-labelledby="title"><title id="title">{}</title><style>{}
.s{{font-family:G,'Segoe UI',system-ui,sans-serif}}.m{{font-family:M,ui-monospace,'SFMono-Regular',monospace}}
.in{{animation:in .8s ease-out both}}@keyframes in{{from{{opacity:0}}to{{opacity:1}}}}
.up{{animation:up .9s cubic-bezier(.22,1,.36,1) both}}@keyframes up{{from{{opacity:0;transform:translateY(16px)}}}}
.lt{{animation:lt .8s cubic-bezier(.22,1,.36,1) both}}@keyframes lt{{from{{opacity:0;transform:translateX(-18px)}}}}
.rt{{animation:rt .8s cubic-bezier(.22,1,.36,1) both}}@keyframes rt{{from{{opacity:0;transform:translateX(18px)}}}}
.pop{{transform-box:fill-box;transform-origin:center;animation:pop .7s cubic-bezier(.34,1.56,.64,1) both}}@keyframes pop{{from{{opacity:0;transform:scale(.3)}}}}
.grow{{transform-box:fill-box;transform-origin:bottom;animation:grow .6s cubic-bezier(.34,1.56,.64,1) both}}@keyframes grow{{from{{transform:scaleY(0)}}}}
.draw{{stroke-dasharray:1;animation:draw 1.2s cubic-bezier(.65,0,.35,1) both}}@keyframes draw{{from{{stroke-dashoffset:1}}}}
.wipe{{opacity:0;transform-box:fill-box;transform-origin:right;animation:wipe .9s cubic-bezier(.65,0,.35,1) both}}@keyframes wipe{{from{{opacity:1;transform:scaleX(1)}}to{{opacity:1;transform:scaleX(0)}}}}
.isl{{transform-box:fill-box;transform-origin:center;animation:isl .9s cubic-bezier(.65,0,.35,1) both}}@keyframes isl{{from{{transform:scaleX(.25)}}}}
.float{{animation:float 3.2s ease-in-out infinite alternate}}@keyframes float{{to{{transform:translateY(-6px)}}}}
.nudge{{animation:nudge 2.8s ease-in-out infinite}}@keyframes nudge{{0%,55%,100%{{transform:translate(0,0)}}72%{{transform:translate(4px,-4px)}}}}
{css}
@media (prefers-reduced-motion:reduce){{*{{animation:none!important}}}}</style><rect x="1" y="1" width="{}" height="{}" rx="24" fill="{bg}" stroke="{border}" stroke-width="2"/>{body}</svg>"#,
        esc(title),
        ctx.fonts_css,
        w - 2.0,
        h - 2.0,
    )
}

/// Opens a `<g>` that plays one of the shared entrance animations.
pub fn anim(out: &mut String, class: &str, delay: f64) {
    let _ = write!(out, r#"<g class="{class}" style="animation-delay:{delay:.2}s">"#);
}

/// A rectangle in the background colour that slides away to reveal what
/// sits under it, left to right. Hidden when motion is reduced.
pub fn wipe(out: &mut String, x: f64, y: f64, w: f64, h: f64, fill: &str, delay: f64, dur: f64) {
    let _ = write!(
        out,
        r#"<rect class="wipe" x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="{fill}" style="animation-delay:{delay:.2}s;animation-duration:{dur:.2}s"/>"#
    );
}
