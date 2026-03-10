use eframe::egui;
use serde::{Deserialize, Serialize};

/// Theme mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn from_str(s: &str) -> Self {
        match s {
            "light" => ThemeMode::Light,
            _ => ThemeMode::Dark,
        }
    }

    pub fn to_key(self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            ThemeMode::Dark => "☀",   // show sun = switch to light
            ThemeMode::Light => "🌙", // show moon = switch to dark
        }
    }
}

/// All colors used in the UI, varying by theme.
#[derive(Clone)]
pub struct ThemeColors {
    pub bg_base: egui::Color32,
    pub bg_surface: egui::Color32,
    pub bg_elevated: egui::Color32,
    pub bg_input: egui::Color32,
    pub bg_stat_box: egui::Color32,

    pub text_primary: egui::Color32,
    pub text_secondary: egui::Color32,
    pub text_muted: egui::Color32,

    pub border_subtle: egui::Color32,
    pub border_accent: egui::Color32,

    pub accent_green: egui::Color32,
    pub accent_red: egui::Color32,
    pub accent_orange: egui::Color32,
    pub accent_gray: egui::Color32,
    pub accent_purple: egui::Color32,
    pub accent_pink: egui::Color32,
    pub accent_blue: egui::Color32,
    pub accent_cyan: egui::Color32,

    pub btn_disabled_bg: egui::Color32,
    pub btn_disabled_text: egui::Color32,
    pub btn_neutral: egui::Color32,
}

impl ThemeColors {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }

    fn dark() -> Self {
        Self {
            bg_base: egui::Color32::from_rgb(10, 10, 20),
            bg_surface: egui::Color32::from_rgb(20, 20, 38),
            bg_elevated: egui::Color32::from_rgb(28, 28, 50),
            bg_input: egui::Color32::from_rgb(16, 16, 32),
            bg_stat_box: egui::Color32::from_rgb(10, 10, 20),

            text_primary: egui::Color32::from_rgb(245, 245, 255),
            text_secondary: egui::Color32::from_rgb(130, 130, 170),
            text_muted: egui::Color32::from_rgb(70, 70, 100),

            border_subtle: egui::Color32::from_rgb(38, 38, 65),
            border_accent: egui::Color32::from_rgb(55, 55, 90),

            accent_green: egui::Color32::from_rgb(34, 197, 94),
            accent_red: egui::Color32::from_rgb(239, 68, 68),
            accent_orange: egui::Color32::from_rgb(251, 146, 60),
            accent_gray: egui::Color32::from_rgb(148, 163, 184),
            accent_purple: egui::Color32::from_rgb(147, 51, 234),
            accent_pink: egui::Color32::from_rgb(236, 72, 153),
            accent_blue: egui::Color32::from_rgb(59, 130, 246),
            accent_cyan: egui::Color32::from_rgb(6, 182, 212),

            btn_disabled_bg: egui::Color32::from_rgb(30, 30, 50),
            btn_disabled_text: egui::Color32::from_rgb(80, 80, 110),
            btn_neutral: egui::Color32::from_rgb(45, 45, 75),
        }
    }

    fn light() -> Self {
        Self {
            // Warm Sand — soft cream tones, premium & readable
            bg_base: egui::Color32::from_rgb(242, 240, 236),       // warm sand base
            bg_surface: egui::Color32::from_rgb(252, 251, 248),    // cream white
            bg_elevated: egui::Color32::from_rgb(247, 245, 241),   // warm elevated
            bg_input: egui::Color32::from_rgb(235, 232, 226),      // sand input
            bg_stat_box: egui::Color32::from_rgb(238, 236, 230),   // warm stat box

            text_primary: egui::Color32::from_rgb(28, 25, 23),     // warm dark brown
            text_secondary: egui::Color32::from_rgb(87, 83, 78),   // warm grey
            text_muted: egui::Color32::from_rgb(150, 145, 138),    // soft muted

            border_subtle: egui::Color32::from_rgb(212, 208, 200), // warm border
            border_accent: egui::Color32::from_rgb(140, 130, 115), // strong warm accent

            accent_green: egui::Color32::from_rgb(22, 163, 74),
            accent_red: egui::Color32::from_rgb(220, 38, 38),
            accent_orange: egui::Color32::from_rgb(234, 88, 12),
            accent_gray: egui::Color32::from_rgb(100, 96, 90),     // warm gray
            accent_purple: egui::Color32::from_rgb(124, 58, 237),
            accent_pink: egui::Color32::from_rgb(219, 39, 119),
            accent_blue: egui::Color32::from_rgb(37, 99, 235),
            accent_cyan: egui::Color32::from_rgb(8, 145, 178),

            btn_disabled_bg: egui::Color32::from_rgb(225, 222, 215),
            btn_disabled_text: egui::Color32::from_rgb(160, 155, 148),
            btn_neutral: egui::Color32::from_rgb(175, 170, 160),   // darker for visibility
        }
    }
}

/// Apply theme colors to egui visuals.
pub fn apply_visuals(ctx: &egui::Context, c: &ThemeColors, mode: ThemeMode) {
    let mut v = match mode {
        ThemeMode::Dark => egui::Visuals::dark(),
        ThemeMode::Light => egui::Visuals::light(),
    };

    v.panel_fill = egui::Color32::TRANSPARENT;
    v.window_fill = c.bg_base;
    v.extreme_bg_color = c.bg_input;
    v.faint_bg_color = c.bg_surface;

    v.widgets.noninteractive.bg_fill = c.bg_surface;
    v.widgets.noninteractive.weak_bg_fill = c.bg_surface;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, c.border_subtle);
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, c.text_primary);
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(6);

    v.widgets.inactive.bg_fill = c.bg_surface;
    v.widgets.inactive.weak_bg_fill = c.bg_surface;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, c.border_subtle);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, c.text_primary);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(6);

    v.widgets.hovered.bg_fill = c.bg_elevated;
    v.widgets.hovered.weak_bg_fill = c.bg_elevated;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, c.border_accent);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, c.text_primary);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(6);

    v.widgets.active.bg_fill = c.bg_elevated;
    v.widgets.active.weak_bg_fill = c.bg_elevated;
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0, c.border_accent);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0, c.text_primary);
    v.widgets.active.corner_radius = egui::CornerRadius::same(6);

    v.widgets.open.bg_fill = c.bg_elevated;
    v.widgets.open.weak_bg_fill = c.bg_elevated;
    v.widgets.open.corner_radius = egui::CornerRadius::same(6);

    v.override_text_color = Some(c.text_primary);
    v.window_corner_radius = egui::CornerRadius::same(12);
    v.selection.bg_fill = c.accent_purple.linear_multiply(0.3);
    v.selection.stroke = egui::Stroke::new(1.0, c.accent_purple);

    ctx.set_visuals(v);
}
