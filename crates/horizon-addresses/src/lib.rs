//! Every built-in address of an outside service vanilla doesn't contact, in one place
//! (docs/layers.md#built-in-addresses). `tools/check_addresses.py` keeps new ones from going
//! anywhere else.
//!
//! This is a Horizon-layer crate: the engine and the platform never depend on it. Platform code
//! that talks to a service gets the address passed in from a Horizon crate.
//!
//! RustCraft fork: the service endpoints below point at RustCraft's GitHub until it has its own
//! infrastructure. Endpoints RustCraft does not run yet are empty or neutral, and the features
//! behind them stay off.

/// RustCraft has no official server.
pub const OFFICIAL_SERVER: &str = "";

/// The official server's earlier addresses: the game and the launcher move a server list's
/// entries for them to [`OFFICIAL_SERVER`], once. A move appends the old address here (and to
/// `official_server_previous` in `launcher/links.json`).
pub const OFFICIAL_SERVER_PREVIOUS: &[&str] = &[];

/// Afri-Network, a partner server the game added once below the official server (#9299) until
/// the partnership ended: kept so the game can take back out the entry it added.
pub const WITHDRAWN_PARTNER_SERVER: &str = "afri-network.co.za";

/// [`OFFICIAL_SERVER`] with the port its SRV record gives, for askers that don't look SRV up
/// (the telemetry server's status checks).
pub const OFFICIAL_SERVER_STATUS: &str = "";

/// RustCraft's website: its GitHub repository until it has a domain.
pub const WEBSITE: &str = "https://github.com/rustcraft-launcher/rustcraft";

/// The launcher's download page, named when the game refuses a folder the launcher never
/// registered (a launcher too old to register it).
pub const LAUNCHER_DOWNLOAD: &str = "https://github.com/rustcraft-launcher/rustcraft/releases";

/// Minecraft's product links, offered by the official build's Mods screen.
pub const MINECRAFT_WEBSITE: &str = "https://minecraft.net";
pub const MINECRAFT_ISSUES: &str = "https://bugs.mojang.com";

/// The GitHub repository whose main branch is trusted for prebuilt native-mod base commits.
pub const HORIZON_GITHUB_REPO: &str = "rustcraft-launcher/rustcraft";

/// RustCraft's license and issue tracker, offered by the official build's Mods screen.
pub const LICENSE: &str =
    "https://github.com/rustcraft-launcher/rustcraft/blob/main/LICENSE";
pub const ISSUES: &str = "https://github.com/rustcraft-launcher/rustcraft/issues";
/// The launcher's README, linked from its settings.
pub const LAUNCHER_README: &str =
    "https://github.com/rustcraft-launcher/rustcraft/blob/main/launcher/README.md";

/// Modpack file hosts, including GitHub's release redirects and the loader's Maven repository.
/// The launcher and porting CLI pass this policy to the platform's checked downloader.
pub const MODPACK_DOWNLOAD_HOSTS: &[&str] = &[
    "cdn.modrinth.com",
    "github.com",
    "raw.githubusercontent.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "gitlab.com",
    "maven.neoforged.net",
];

/// The cosmetics service: RustCraft runs none, so the feature stays off.
pub const COSMETICS_API: &str = "";

/// The telemetry ingest server: RustCraft runs none, so nothing is ever uploaded.
pub const TELEMETRY: &str = "";

/// The performance viewer page a saved capture opens in.
pub const PERF_VIEWER: &str = "";

/// The capture upload API behind Share.
pub const PERF_CAPTURES: &str = "";

/// Public STUN servers for Play with Friends' NAT discovery: two independent operators, so one
/// outage doesn't break discovery (`HORIZON_STUN_SERVERS` overrides them).
pub const STUN_SERVERS: &[&str] = &["stun.cloudflare.com:3478", "stun.l.google.com:19302"];

/// Play with Friends' troubleshooting page, shown to hosts nobody can reach.
pub const FRIENDS_HELP: &str =
    "https://github.com/rustcraft-launcher/rustcraft/blob/main/docs/play-with-friends.md";

/// RustCraft community invite used by launcher defaults: none yet.
pub const COMMUNITY_DISCORD: &str = "";

/// The sponsoring hosting provider’s referral page: none.
pub const HOSTING_PARTNER: &str = "";

/// The official cosmetics shop: none.
pub const SHOP: &str = "";

/// The official launcher installer's product home.
pub const LAUNCHER_ABOUT: &str = "https://github.com/rustcraft-launcher/rustcraft";

/// Cargo's canonical source identity for the crates.io registry.
pub const CARGO_CRATES_IO_SOURCE: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// Where RustCraft's signed lists and the files they pin are fetched from, tried in order: URL
/// templates with `{tag}` and `{file}` (`horizon_release_sign::dist::fill`). The lists name their
/// own bases; these are where a client finds the lists.
///
/// RustCraft still reads Horizon's signed lists: they are the distribution the game builds and
/// this launcher are published through. `RUSTCRAFT_DIST`-style overrides (`HORIZON_DIST`) can
/// point elsewhere.
pub const DIST_BASES: &[&str] = &["https://dl.playhorizon.dev/{tag}/{file}"];

/// The pinned horizon-mixins archive the launcher downloads for `[[native.mixin]]` builds.
pub const HORIZON_MIXINS_SOURCE: &str =
    "https://codeload.github.com/horizon-rust/horizon-mixins/tar.gz";

/// Where the fork publishes each game build's mod SDK (`sdk-<build id>`) and the game releases
/// whose `sdk.json` names their build; a release's tag and file follow. `HORIZON_SDK_BASE`
/// overrides it.
pub const SDK_RELEASES: &str = "https://github.com/horizon-rust/horizon/releases/download";
