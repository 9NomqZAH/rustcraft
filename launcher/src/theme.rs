//! The launcher's view of RustCraft's design tokens (`crates/horizon-theme`, described in
//! `docs/design-system.md`): the night look (`horizon_theme::night`, a night sky or a dawn with
//! RustCraft's violet) in Bricolage Grotesque, with Geist Mono for paths and codes (all bundled, SIL
//! Open Font License). Screens not rebuilt yet draw the Blocks parts in the night's colours.
use gpui::{rgb, Hsla, WindowAppearance};
use horizon_launcher::backend::{Appearance, Settings};
use horizon_launcher::themes::{self, Accent};
use horizon_theme as tokens;
use std::time::Duration;

pub use tokens::night::{self, Night};
pub use tokens::{Step, CAPTION, DISPLAY, HEADING, LABEL, MICRO, TITLE, UI, WORDMARK};
pub const FONT: &str = night::FONT;
pub const DISPLAY_FONT: &str = night::DISPLAY_FONT;
pub const MONO: &str = tokens::MONO;
/// What the Blocks parts set in their pixel face (headings, navigation, buttons) until their
/// screens are rebuilt: the night's UI family.
pub const PIXEL: &str = "Monocraft";

pub use tokens::{BLOCK_BEVEL as BEVEL, BLOCK_LIP as LIP};
/// Shapes and controls, shared with the game's menus and the website.
pub use tokens::{CONTROL_LARGE, DISABLED, FIELD, PRESSED, RISE, ROW, SEGMENT};

/// Menus, fields and small plates round at 12 px; cards and dialogs at 18.
pub const RADIUS: f32 = 12.;
pub const RADIUS_PLATE: f32 = 18.;
/// Buttons are a little taller than the quiet look's, for their lip.
pub const CONTROL: f32 = 32.;
/// The top bar.
pub const TOPBAR: f32 = 48.;
pub const SIDEBAR: f32 = 248.;
pub const PAGE_GUTTER: f32 = 32.;

/// Motion: short and eased out, never bouncy.
pub const MOVE: Duration = tokens::MOVE.duration();
pub const ENTER: Duration = tokens::ENTER.duration();
pub const STAGGER: Duration = tokens::STAGGER;

#[derive(Clone, Copy)]
pub struct Theme {
    /// The glass look's colours for the accent (the dark appearance draws it).
    pub look: tokens::glass::Glass,
    /// The page behind everything the sky doesn't cover.
    pub page: Hsla,
    /// Hover plates, fields and the console: the raised panel colour.
    pub plate_soft: Hsla,
    /// Pressed plates, a switch that is off: the button colour.
    pub plate: Hsla,
    /// Dialogs and menus above the page: the panel colour.
    pub surface: Hsla,
    pub rule: Hsla,
    pub ink: Hsla,
    pub ink_soft: Hsla,
    pub muted: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub danger: Hsla,
    pub success: Hsla,
    pub warn: Hsla,
    /// The blocky parts (`horizon_theme::Blocks`).
    pub side: Hsla,
    pub panel: Hsla,
    pub raised: Hsla,
    pub button: Hsla,
    pub button_bevel: Hsla,
    pub well: Hsla,
    pub bevel: Hsla,
    pub lip: Hsla,
    pub outline: Hsla,
    pub face: Hsla,
    pub face_bevel: Hsla,
    pub face_lip: Hsla,
    pub on_face: Hsla,
    /// The night look's own tokens (the sky, plates with their opacity), for rebuilt screens.
    pub night: Night,
    /// The accent this look was built from, before the glass look's mixes.
    pub accent_choice: Accent,
    pub dark: bool,
    /// Whether the pages draw the redesign's glass look: both appearances do (light with ink
    /// for white and light plates, `glass_ui::light`).
    pub glass: bool,
    /// Whether the dark glass look draws the pixel sunset (`scene.rs`) behind its plates; an OLED
    /// theme draws its own black sky instead, with solid plates.
    pub scene: bool,
    /// The solid plates' 1 px edge, when the theme draws one (Hypr Neon's night).
    pub edge: Option<u32>,
}

/// The light appearance's look: the soft accent (links, ticks, the sliders) is the accent
/// itself, which reads on white where the dark look's half-white mix would not. An accent too
/// light for that (Hypr Neon's lavender, a pale typed colour) is darkened until it reads.
fn light_look(look: tokens::glass::Glass) -> tokens::glass::Glass {
    let mut look = tokens::glass::Glass::new(readable_on_white(look.accent), look.tint, look.blur);
    look.accent_soft = look.accent;
    look
}

/// How much of the accent's dark base a content plate takes over the sunset. The mockup's 22 %
/// let the bright sun shine through settings, dialogs and lists; at 85 % text sits on a steady
/// surface and the scene stays decoration around it. Glass (the white tint) still lightens it.
const STEADY_BASE: f32 = 0.85;

/// The look's plates mixed as `Glass::new` does, from `base` at [`STEADY_BASE`] instead of the
/// mockup's.
fn steady_plates(mut look: tokens::glass::Glass, base: u32) -> tokens::glass::Glass {
    let tint = look.tint;
    let alpha = tint + (1. - tint) * STEADY_BASE;
    look.plate = [16u32, 8, 0].iter().fold(0, |out, s| {
        let base = ((base >> s) & 255) as f32 / 255.;
        let premul = tint + (1. - tint) * STEADY_BASE * base;
        out | (((premul / alpha) * 255.).round().clamp(0., 255.) as u32) << s
    });
    look.plate_alpha = alpha;
    look
}

/// `c`, darkened in small OKLab steps until it reads at 4.5:1 on white; unchanged if it does.
fn readable_on_white(mut c: u32) -> u32 {
    for _ in 0..60 {
        if tokens::contrast(c, 0xffffff) >= 4.5 {
            break;
        }
        c = tokens::glass::mix_oklab(c, 0x000000, 0.95);
    }
    c
}

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// Whether the launcher is pinned dark (`Some(true)`) or light, or follows the system (`None`):
/// `HORIZON_LAUNCHER_APPEARANCE=light` or `dark` (for screenshots and tests), else the player's
/// choice in Settings.
pub fn pinned_dark(choice: Appearance) -> Option<bool> {
    match std::env::var("HORIZON_LAUNCHER_APPEARANCE").as_deref() {
        Ok("light") => Some(false),
        Ok("dark") => Some(true),
        _ => match choice {
            Appearance::Dark => Some(true),
            Appearance::Light => Some(false),
            Appearance::System => None,
        },
    }
}

/// The look Settings ask for: the accent and launcher theme, at the player's Glass and Blur. A
/// theme is one look: RustCraft's own is the night (an old light appearance became Taiga when the
/// settings were read).
pub fn from_settings(settings: &Settings, system: WindowAppearance) -> Theme {
    let mut theme = Theme::for_appearance(Appearance::Dark, settings.accent, system);
    if let Some(picked) = themes::theme(settings.theme.as_deref()) {
        theme = theme.with_launcher_theme(picked);
    }
    theme = theme.with_custom_colors(settings.colors);
    // Performance mode keeps a painted sky's colours and drops what drifts over it.
    // Its plates go solid too: no blurred copy of the sky to sample.
    if settings.performance() {
        theme.night.art.mood = night::Mood::Plain;
        theme.look.own_sky = false;
    }
    theme
}

impl Theme {
    /// The pinned look (`pinned_dark`: dark unless the player picked another), the system's when
    /// they asked to follow it, in the player's accent.
    /// A launcher theme from Settings: its palette when it brings one (dark, whatever the look
    /// it was asked on), keeping the player's accent; else only its sky, which the flat look
    /// doesn't draw.
    pub fn with_launcher_theme(self, picked: &themes::Theme) -> Self {
        let Some(night) = picked.palette else {
            let mut this = self;
            this.night.sky = picked.sky;
            return this;
        };
        let night = *night;
        let accent = self.accent_choice;
        Self::from(
            accent.apply(night.blocks()),
            accent.apply_night(night),
            accent,
        )
    }

    /// The player's own colours (`Settings::colors`) over the theme's: each channel set in
    /// `colors` replaces its token and the ones derived from it; the rest keeps the theme's.
    pub fn with_custom_colors(self, colors: Option<themes::UiColors>) -> Self {
        let Some(colors) = colors else {
            return self;
        };
        let mut night = self.night;
        if let Some(page) = colors.page {
            night.page = page;
            night.side = tokens::glass::mix_oklab(0x000000, page, 0.06);
            // The flat look draws no sky; keep its stops on the page so anything still reading
            // them agrees.
            night.sky = [page; 6];
        }
        if let Some(card) = colors.card {
            night.card = card;
            night.card_hi = tokens::glass::mix_oklab(0xffffff, card, 0.08);
        }
        if let Some(hi) = colors.hi {
            night.card_hi = hi;
        }
        if let Some(ink) = colors.ink {
            night.ink = ink;
            night.ink_soft = tokens::glass::mix_oklab(ink, night.page, 0.28);
            night.muted = tokens::glass::mix_oklab(ink, night.page, 0.55);
        }
        // The picks decide light or dark, not the theme underneath: a dark page on a light
        // theme (or the reverse) would leave the light-mode derivations — pale wells, light
        // strokes — painted over the player's colours.
        let dark = tokens::glass::luminance(night.page) < 0.4;
        if dark != night.dark {
            let inks = if dark { night::NIGHT } else { night::DAWN };
            night.dark = dark;
            if colors.ink.is_none() {
                night.ink = inks.ink;
                night.ink_soft = inks.ink_soft;
                night.muted = inks.muted;
            }
            night.stroke = inks.stroke;
            night.stroke_alpha = inks.stroke_alpha;
            night.rule_alpha = inks.rule_alpha;
            night.card_alpha = inks.card_alpha;
            night.card_hi_alpha = inks.card_hi_alpha;
            night.success = inks.success;
            night.warn = inks.warn;
            night.danger = inks.danger;
        }
        let accent = self.accent_choice;
        Self::from(
            accent.apply(night.blocks()),
            accent.apply_night(night),
            accent,
        )
    }

    /// The glass look with the player's Glass (how much white the plates take, 0 to 1) and Blur
    /// (px).
    pub fn with_glass(mut self, tint: f32, blur: f32) -> Self {
        let own_sky = self.look.own_sky;
        self.look = tokens::glass::Glass::new(self.look.accent, tint, blur);
        if own_sky {
            // A painted sky's frosted plates take the theme's own card where the sunset's take
            // the accent's dark violet; a light one's accent reads on white, as the light look's.
            if !self.dark {
                self.look = light_look(self.look);
            }
            self.look = steady_plates(self.look, self.night.card);
            self.look.own_sky = true;
        } else if !self.dark {
            self.look = light_look(self.look);
        } else if !self.scene {
            // No sunset to frost: the plates are the theme's own solid card.
            self.look.plate = self.night.card;
            self.look.plate_alpha = 1.;
        } else {
            let base = self.look.base;
            self.look = steady_plates(self.look, base);
        }
        self
    }

    pub fn for_appearance(choice: Appearance, accent: Accent, system: WindowAppearance) -> Self {
        let system_dark = !matches!(
            system,
            WindowAppearance::Light | WindowAppearance::VibrantLight
        );
        let dark = pinned_dark(choice).unwrap_or(system_dark);
        let night = if dark { night::NIGHT } else { night::DAWN };
        Self::from(
            accent.apply(night.blocks()),
            accent.apply_night(night),
            accent,
        )
    }

    fn from(p: tokens::Blocks, night: Night, accent: Accent) -> Self {
        Self {
            look: tokens::glass::Glass::default_look(),
            page: c(p.page),
            plate_soft: c(p.raised),
            plate: c(p.button),
            surface: c(p.panel),
            rule: c(p.rule),
            ink: c(p.ink),
            ink_soft: c(p.ink_soft),
            muted: c(p.muted),
            accent: c(p.accent),
            on_accent: c(p.on_face),
            danger: c(p.danger),
            success: c(p.success),
            warn: c(p.warn),
            side: c(p.side),
            panel: c(p.panel),
            raised: c(p.raised),
            button: c(p.button),
            button_bevel: c(p.button_bevel),
            well: c(p.well),
            bevel: c(p.bevel),
            lip: c(p.lip),
            outline: c(p.outline),
            face: c(p.face),
            face_bevel: c(p.face_bevel),
            face_lip: c(p.face_lip),
            on_face: c(p.on_face),
            night,
            accent_choice: accent,
            dark: p.dark,
            glass: false,
            scene: false,
            edge: None,
        }
    }
}

/// How strongly a selected suggestion in a text field is tinted with the accent.
pub const SELECTION: f32 = 0.22;

#[cfg(test)]
mod tests {
    use super::{from_settings, tokens, SELECTION};
    use gpui::WindowAppearance;
    use horizon_launcher::backend::{Appearance, Settings};
    use horizon_launcher::themes::Accent;

    /// Nord asks for the solid, square Blocks look: no glass, and its own polar-night palette
    /// with the frost accent rather than RustCraft's violet glass colours.
    #[test]
    fn a_palette_theme_is_solid_and_square() {
        let settings = Settings {
            appearance: Appearance::Dark,
            accent: Accent::from_rgb(0x88c0d0),
            theme: Some("nord".into()),
            ..Settings::default()
        };
        let theme = from_settings(&settings, WindowAppearance::Dark);
        assert!(!theme.glass, "Nord draws the blocks look");
        assert!(theme.dark);
        assert_eq!(theme.night.page, 0x2e3440);
        assert_eq!(theme.night.accent, 0x88c0d0);
        assert_eq!(theme.accent_choice.rgb(), 0x88c0d0);
    }

    /// Every theme keeps its one flat look: its palette's colours over its flat page, no glass,
    /// no scene.
    #[test]
    fn the_new_families_keep_their_flat_palette() {
        for (id, oled, dark) in [
            ("sunrise", false, true),
            ("hypr_neon", true, true),
            ("overworld", false, true),
            ("taiga", false, true),
        ] {
            let settings = Settings {
                accent: horizon_launcher::themes::starting_accent(Some(id), &Default::default()),
                theme: Some(id.into()),
                ..Settings::default()
            };
            let theme = from_settings(&settings, WindowAppearance::Light);
            assert!(!theme.glass, "{id}: flat pages");
            assert_eq!(theme.dark, dark, "{id}: one look");
            assert!(theme.edge.is_none());
            assert!(!theme.scene);
            if oled {
                assert_eq!(theme.night.page, 0x000000);
            }
            // The main action's label reads on its accent, and body text on a card over the page.
            let label = tokens::contrast(theme.night.on_accent, theme.night.accent);
            assert!(label >= 4.5, "{id}: label {label:.2}");
            if !dark {
                let card =
                    tokens::night::over(theme.night.card, theme.night.card_alpha, theme.night.page);
                let ratio = tokens::contrast(theme.night.ink, card);
                assert!(ratio >= 4.5, "{id}: ink on a card {ratio:.2}");
            }
        }
    }

    /// Dark content plates over the flat page are mostly opaque, darker than the text they hold.
    #[test]
    fn dark_plates_are_steady() {
        let theme = from_settings(&Settings::default(), WindowAppearance::Dark);
        let n = theme.night;
        assert!(n.card_alpha >= 0.6, "{}", n.card_alpha);
        // Ink over the card at its alpha over the page still reads at 4.5:1.
        let card = tokens::night::over(n.card, n.card_alpha, n.page);
        let ratio = tokens::contrast(n.ink, card);
        assert!(ratio >= 4.5, "ink on a card: {ratio:.2}");
        // Body text is `ink_soft`: it reads there too.
        let ratio = tokens::contrast(n.ink_soft, card);
        assert!(ratio >= 4.5, "body text on a card: {ratio:.2}");
    }

    /// The light look keeps RustCraft's violet as it is and darkens only accents too pale for white.
    #[test]
    fn the_light_accent_reads_on_white() {
        assert_eq!(super::readable_on_white(0x6b4bff), 0x6b4bff);
        let pale = super::readable_on_white(0xcba6f7);
        assert!(tokens::contrast(pale, 0xffffff) >= 4.5, "{pale:06x}");
    }

    /// `top` at `alpha` over `under`, as the GPU blends them.
    fn blend(top: u32, under: u32, alpha: f32) -> u32 {
        let channel = |shift: u32| {
            let (a, b) = ((top >> shift & 0xff) as f32, (under >> shift & 0xff) as f32);
            ((a * alpha + b * (1. - alpha)).round() as u32) << shift
        };
        channel(16) | channel(8) | channel(0)
    }

    /// What the Servers page draws besides text (whose colours horizon-theme's own test holds to
    /// WCAG AA on every background): the keyboard focus ring, the borders of a focused or refused
    /// field (WCAG 1.4.11 asks 3:1 for those), and text over a selected suggestion.
    #[test]
    fn marks_and_selections_read_clearly() {
        for p in [tokens::night::DAWN.blocks(), tokens::night::NIGHT.blocks()] {
            let theme = if p.dark { "dark" } else { "light" };
            for (name, bg) in [
                ("page", p.page),
                ("raised", p.raised),
                ("button", p.button),
                ("panel", p.panel),
                ("well", p.well),
            ] {
                let ring = tokens::contrast(p.accent, bg);
                assert!(ring >= 3.0, "{theme} focus ring on {name}: {ring:.2}");
                let refused = tokens::contrast(p.danger, bg);
                assert!(
                    refused >= 3.0,
                    "{theme} refused field on {name}: {refused:.2}"
                );
            }
            let selection = blend(p.accent, p.panel, SELECTION);
            let ratio = tokens::contrast(p.ink, selection);
            assert!(ratio >= 4.5, "{theme} text on a selection: {ratio:.2}");
        }
    }
}
