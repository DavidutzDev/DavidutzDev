//! Every piece of text shown on the profile lives here, so a rewording or a
//! translation never touches layout code.

pub const NAME: &str = "David Gheghea";
pub const HANDLE: &str = "Davidutz";
pub const PLACE: &str = "Liège, Belgium";
pub const TAGLINE: [&str; 2] = [
    "I write the software, run the servers it lives on,",
    "and lead the company that ships it.",
];
pub const TAGLINE_M: [&str; 3] = [
    "I write the software,",
    "run the servers it lives on,",
    "and lead the company that ships it.",
];

pub const ROLES: [&str; 6] = [
    "Developer",
    "System administrator",
    "Network administrator",
    "DevOps engineer",
    "UI/UX designer",
    "Founder & CEO",
];

pub const WHOAMI_USER: &str = "davidutz";
pub const WHOAMI_HOST: &str = "liège";
pub const ABOUT: [(&str, &str); 7] = [
    ("role", "Developer, SysAdmin, Network admin, DevOps, UI/UX"),
    ("company", "UnxWares, Founder & CEO since 2025"),
    ("studies", "IT, technical transition track (2023 to 2027)"),
    ("os", "NixOS, btw"),
    ("desktop", "Hyprland + Mochi"),
    ("editor", "Neovim"),
    ("speaks", "Romanian, French (native) · English (B2) · Dutch (A2)"),
];

pub const BRANCHES: [&str; 6] = ["main", "discovery", "summum", "school", "unxwares", "freelance"];

pub enum Kind {
    Commit,
    Upcoming,
}

pub struct Commit {
    pub year: &'static str,
    pub lane: usize,
    pub msg: &'static str,
    pub kind: Kind,
}

/// Newest first, like `git log`. The branch curves in `panels::journey`
/// refer to these rows by index, so keep the two in step.
pub const JOURNEY: [Commit; 12] = [
    Commit { year: "2027", lane: 3, msg: "CESS diploma (upcoming)", kind: Kind::Upcoming },
    Commit { year: "2026", lane: 5, msg: "ESProjects: showcase website, freelance", kind: Kind::Commit },
    Commit { year: "2026", lane: 5, msg: "ApocalyNetwork: 3-month server commission", kind: Kind::Commit },
    Commit { year: "2025", lane: 4, msg: "Founded UnxWares, Founder & CEO", kind: Kind::Commit },
    Commit { year: "2024", lane: 0, msg: "Merge branch 'summum': SummumNetwork wraps up", kind: Kind::Commit },
    Commit { year: "2023", lane: 3, msg: "Started the IT technical transition track", kind: Kind::Commit },
    Commit { year: "2022", lane: 2, msg: "SummumNetwork: launcher, game server, website", kind: Kind::Commit },
    Commit { year: "2021", lane: 0, msg: "Merge branch 'discovery'", kind: Kind::Commit },
    Commit { year: "2020", lane: 1, msg: "First website, in PHP", kind: Kind::Commit },
    Commit { year: "2019", lane: 1, msg: "First Minecraft mods, in Java", kind: Kind::Commit },
    Commit { year: "2018", lane: 1, msg: "Spacewar in Python", kind: Kind::Commit },
    Commit { year: "2018", lane: 0, msg: "First line of code", kind: Kind::Commit },
];

pub const MOCHI_TAGS: &str = "Rust · GPUI · Wayland · v0.5.0";
pub const MOCHI_DESC: &str = "A Wayland desktop shell built around one island at the top of the screen. A Rust daemon runs the logic and GPUI draws it. Runs on Hyprland, niri and Sway.";
pub const ABORDAGE_TAGS: &str = "Rust · Proton";
pub const FASTWARDEN_TAGS: &str = "Rust · GPUI · Wayland · v0.1.0 alpha";
pub const FASTWARDEN_DESC: &str = "A native Bitwarden client for the Linux desktop. One Rust process holds the vault, serves your SSH keys to ssh and git, and unlocks the browser extension. Locked in the background, it uses 43 MB of memory.";
pub const ABORDAGE_DESC: &str = "A launcher for Windows games on Linux. Bring your games, it installs them and runs them with Proton.";

/// (group, items, main stack). The main stack gets the accent chip.
pub const STACK: [(&str, &[&str], &[&str]); 6] = [
    (
        "Languages",
        &["Rust", "Go", "Java", "TypeScript", "PHP", "Python", "C++", "C#", "Lua", "Nix"],
        &["Rust", "Go", "Java", "TypeScript", "PHP", "Python"],
    ),
    (
        "Infra & DevOps",
        &["Kubernetes", "Docker", "Proxmox", "Helm", "ArgoCD", "cert-manager", "Prometheus", "GitHub Actions"],
        &["Kubernetes", "Docker", "Proxmox", "ArgoCD", "cert-manager"],
    ),
    ("Network", &["MikroTik", "Fortinet", "BIND"], &["MikroTik", "Fortinet"]),
    ("Web & UI", &["Svelte/SvelteKit", "NestJS", "React", "GPUI"], &["Svelte/SvelteKit"]),
    ("Systems", &["NixOS", "Arch Linux", "Hyprland", "Wayland", "Neovim"], &["Arch Linux"]),
    ("Games & mods", &["Minecraft Forge", "Minecraft Fabric", "Unreal Engine", "RakNet"], &["Minecraft Forge"]),
];

/// The icon of a stack item: a file in gen/img/stack, without .svg.
pub fn stack_icon(item: &str) -> &'static str {
    match item {
        "Rust" => "rust",
        "Go" => "go",
        "Java" => "openjdk",
        "TypeScript" => "typescript",
        "PHP" => "php",
        "Python" => "python",
        "C++" => "cplusplus",
        "C#" => "csharp",
        "Lua" => "lua",
        "Nix" | "NixOS" => "nixos",
        "Kubernetes" => "kubernetes",
        "Docker" => "docker",
        "Proxmox" => "proxmox",
        "Helm" => "helm",
        "ArgoCD" => "argo",
        "cert-manager" => "letsencrypt",
        "Prometheus" => "prometheus",
        "GitHub Actions" => "githubactions",
        "MikroTik" => "mikrotik",
        "Fortinet" => "fortinet",
        "BIND" => "dns",
        "Svelte/SvelteKit" => "svelte",
        "NestJS" => "nestjs",
        "React" => "react",
        "GPUI" => "zedindustries",
        "Arch Linux" => "archlinux",
        "Hyprland" => "hyprland",
        "Wayland" => "wayland",
        "Neovim" => "neovim",
        "Minecraft Forge" | "Minecraft Fabric" => "cube",
        "Unreal Engine" => "unrealengine",
        "RakNet" => "network",
        other => panic!("no icon for stack item {other}"),
    }
}

pub const UNX_ROLE: &str = "Founder & CEO since 2025";
pub const UNX_URL: &str = "unxwares.com";
pub const UNX_DIVISIONS: [(&str, &str); 2] = [
    ("Studio", "Web, mobile and game development"),
    ("Cloud", "Sovereign cloud hosting"),
];

pub const STATUS: [(&str, &str); 4] = [
    ("name", "Davidutz"),
    ("class", "Developer / SysAdmin"),
    ("guild", "UnxWares"),
    ("home", "Liège"),
];
/// (skill, detail). The second detail ends with a small pirate flag.
pub const OFF_DUTY: [(&str, &str); 2] = [("Workout", "5x per week"), ("Anime & manga", "Currently watching One Piece")];

pub struct Contact {
    pub key: &'static str,
    /// The name or @handle on that platform.
    pub value: &'static str,
    pub url: &'static str,
    /// The platform name, above the value.
    pub label: &'static str,
}

pub const CONTACT: [Contact; 2] = [
    Contact {
        key: "linkedin",
        value: "David Gheghea",
        url: "https://www.linkedin.com/in/david-gheghea-87bb393b1/",
        label: "LinkedIn",
    },
    Contact { key: "discord", value: "@davidutz_", url: "https://discordapp.com/users/389440786355191818", label: "Discord" },
];

pub const MAIL: &str = "david.gheghea@unxwares.com";
pub const MAIL_NOTE: &str = "Questions, commissions, freelance work: write to me here.";

pub enum Logo {
    /// A file in gen/img.
    Image(&'static str),
    /// A short monogram, for projects without a usable logo.
    Mark(&'static str),
}

/// What I did upstream. Issues are listed as issues, PRs as PRs: nothing is
/// rounded up.
pub struct Upstream {
    pub org: &'static str,
    pub repo: &'static str,
    pub merged: bool,
    pub tag: &'static str,
    pub desc: &'static str,
    pub logo: Logo,
}

pub const UPSTREAM_URL: &str = "https://github.com/search?q=author%3ADavidutzDev+-user%3ADavidutzDev+-org%3AUnxWares&type=pullrequests";
pub const UPSTREAM: [Upstream; 6] = [
    Upstream {
        org: "Infomaniak",
        repo: "cert-manager-webhook-infomaniak",
        merged: true,
        tag: "PR merged",
        desc: "The Helm RBAC role now supports several secretNames.",
        logo: Logo::Image("org-Infomaniak.png"),
    },
    Upstream {
        org: "Matrix",
        repo: "tuwunel",
        merged: false,
        tag: "2 issues",
        desc: "S3 on Infomaniak Swiss Backup, device revocation with an external IdP.",
        logo: Logo::Mark("[m]"),
    },
    Upstream {
        org: "OVHcloud",
        repo: "the-bastion",
        merged: false,
        tag: "3 issues",
        desc: "Reverse proxies, /home encryption, HTTP proxy over group access.",
        logo: Logo::Image("org-ovh.png"),
    },
    Upstream {
        org: "darling-lol",
        repo: "lucannez64/darling-lol",
        merged: true,
        tag: "6 PRs merged",
        desc: "NVIDIA and NixOS EGL fixes, clean shutdown, prefix on another drive.",
        logo: Logo::Mark("dl"),
    },
    Upstream {
        org: "ExcaliDash",
        repo: "ZimengXiong/ExcaliDash",
        merged: true,
        tag: "PR merged",
        desc: "The database provider is now set by an environment variable.",
        logo: Logo::Mark("ED"),
    },
    Upstream {
        org: "wepapered",
        repo: "arca-inc/wepapered",
        merged: true,
        tag: "PR merged",
        desc: "Support for almost every Wayland window manager and desktop.",
        logo: Logo::Mark("wp"),
    },
];
