use std::collections::VecDeque;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

use eframe::egui;

use crate::api::ApiVersion;
use crate::config::AppConfig;
use crate::i18n::{self, Language};
use crate::theme::{self, ThemeColors, ThemeMode};
use crate::worker::{self, WorkerSharedState};

// ═══════════════════════════════════════════════════
//  APP STATE
// ═══════════════════════════════════════════════════
pub struct IavApp {
    state: Arc<WorkerSharedState>,
    config: AppConfig,
    runtime: tokio::runtime::Runtime,
    start_time: Option<Instant>,
    api_index: usize,
    proxy_count: usize,
    account_count: usize,
    // Theme & i18n
    theme_mode: ThemeMode,
    colors: ThemeColors,
    lang: Language,
    show_lang_popup: bool,
    // Icon texture
    icon_texture: Option<egui::TextureHandle>,
    // Data format
    format_index: usize,
}

impl IavApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // ── Load custom fonts ──
        // Inter = primary (beautiful modern UI font for Latin/Cyrillic/Vietnamese)
        // Noto Sans SC = fallback for Chinese (CJK)
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "Inter".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!("fonts/Inter.ttf"))),
        );
        fonts.font_data.insert(
            "NotoSansSC".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(include_bytes!("fonts/NotoSansSC.ttf"))),
        );
        // Inter first, Noto Sans SC as CJK fallback
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "NotoSansSC".to_owned());
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "Inter".to_owned());
        fonts.families.entry(egui::FontFamily::Monospace).or_default().push("Inter".to_owned());
        fonts.families.entry(egui::FontFamily::Monospace).or_default().push("NotoSansSC".to_owned());
        cc.egui_ctx.set_fonts(fonts);

        let config = AppConfig::load();
        let theme_mode = ThemeMode::from_str(&config.theme);
        let colors = ThemeColors::from_mode(theme_mode);
        let lang = Language::from_str(&config.language);
        theme::apply_visuals(&cc.egui_ctx, &colors, theme_mode);

        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        cc.egui_ctx.set_style(style);

        // ── Load icon as texture ──
        let icon_texture = {
            let ico_bytes = include_bytes!("img/hasoftware.ico");
            if let Ok(img) = image::load_from_memory(ico_bytes) {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                let tex = cc.egui_ctx.load_texture(
                    "app_icon",
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba.into_raw()),
                    egui::TextureOptions::LINEAR,
                );
                Some(tex)
            } else {
                None
            }
        };

        let api_index = match config.get_api_version() {
            ApiVersion::Web => 0,
            ApiVersion::Android => 1,
        };
        let state = Arc::new(WorkerSharedState::new());
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");

        let mut proxy_count = 0;
        let proxy_path = AppConfig::proxy_list_path();
        if proxy_path.exists() {
            if let Ok(c) = std::fs::read_to_string(&proxy_path) {
                let proxies: Vec<String> = c.lines().filter(|l| !l.trim().is_empty()).map(|l| l.trim().to_string()).collect();
                proxy_count = proxies.len();
                rt.block_on(async { *state.proxy_pool.lock().await = proxies; });
            }
        }

        Self {
            state, config: config.clone(), runtime: rt, start_time: None,
            api_index, proxy_count, account_count: 0,
            theme_mode, colors, lang, show_lang_popup: false,
            icon_texture,
            format_index: if config.data_format == "colon" { 1 } else { 0 },
        }
    }

    fn switch_theme(&mut self, ctx: &egui::Context) {
        self.theme_mode = self.theme_mode.toggle();
        self.colors = ThemeColors::from_mode(self.theme_mode);
        self.config.theme = self.theme_mode.to_key().to_string();
        self.config.save();
        theme::apply_visuals(ctx, &self.colors, self.theme_mode);
    }

    fn switch_lang(&mut self, lang: Language) {
        self.lang = lang;
        self.config.language = lang.to_key().to_string();
        self.config.save();
        self.show_lang_popup = false;
    }

    fn import_data(&mut self) {
        if let Some(path) = rfd::FileDialog::new().set_title("Import IG Data").add_filter("Text", &["txt"]).pick_file() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                let mut unique = Vec::new();
                let mut seen = std::collections::HashSet::new();
                for line in content.lines().filter(|l| !l.trim().is_empty()) {
                    let l = line.trim().to_string();
                    if seen.insert(l.clone()) { unique.push(l); }
                }
                self.account_count = unique.len();
                let s = Arc::clone(&self.state);
                self.runtime.block_on(async {
                    let mut q = s.account_queue.lock().await;
                    *q = VecDeque::from(unique);
                    s.total_loaded.store(q.len() as u32, Ordering::Relaxed);
                });
            }
        }
    }

    fn import_proxy(&mut self) {
        if let Some(path) = rfd::FileDialog::new().set_title("Import Proxies").add_filter("Text", &["txt"]).pick_file() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                let proxies: Vec<String> = content.lines().filter(|l| !l.trim().is_empty()).map(|l| l.trim().to_string()).collect();
                self.proxy_count = proxies.len();
                std::fs::write(AppConfig::proxy_list_path(), proxies.join("\n")).ok();
                let s = Arc::clone(&self.state);
                self.runtime.block_on(async { *s.proxy_pool.lock().await = proxies; });
            }
        }
    }

    fn start_check(&mut self) {
        let s = Arc::clone(&self.state);
        let n = self.config.threads;
        let api = if self.api_index == 0 { ApiVersion::Web } else { ApiVersion::Android };
        let t = self.config.timeout_secs;
        let fmt = self.config.data_format.clone();
        self.start_time = Some(Instant::now());
        self.runtime.spawn(async move { worker::start_checking(s, n, api, t, fmt).await; });
    }

    fn stop_check(&self) { self.state.cancel_requested.store(true, Ordering::Relaxed); }

    fn open_result_folder(&self) {
        let p = self.runtime.block_on(async { self.state.save_path.lock().await.clone() });
        let path = if p.exists() { p } else {
            std::env::current_exe().unwrap_or_default().parent().unwrap_or(std::path::Path::new(".")).to_path_buf()
        };
        #[cfg(target_os = "windows")] { let _ = std::process::Command::new("explorer").arg(&path).spawn(); }
        #[cfg(target_os = "macos")] { let _ = std::process::Command::new("open").arg(&path).spawn(); }
        #[cfg(target_os = "linux")] { let _ = std::process::Command::new("xdg-open").arg(&path).spawn(); }
    }

    fn elapsed_str(&self) -> String {
        match self.start_time {
            Some(t) => {
                let s = t.elapsed().as_secs();
                format!("{:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
            }
            None => "00:00:00".into(),
        }
    }
}

// ═══════════════════════════════════════════════════
//  HELPER FUNCTIONS
// ═══════════════════════════════════════════════════
fn premium_card(ui: &mut egui::Ui, c: &ThemeColors, accent: Option<egui::Color32>, contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(c.bg_surface)
        .corner_radius(egui::CornerRadius::same(10))
        .stroke(egui::Stroke::new(1.0, c.border_subtle))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if let Some(color) = accent {
                let pos = ui.min_rect().min;
                let accent_rect = egui::Rect::from_min_size(
                    egui::pos2(pos.x - 16.0, pos.y - 16.0),
                    egui::vec2(ui.min_rect().width() + 32.0, 3.0),
                );
                ui.painter().rect_filled(accent_rect, egui::CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 }, color);
            }
            contents(ui);
        });
}

fn card_header(ui: &mut egui::Ui, title: &str, c: &ThemeColors) {
    ui.label(egui::RichText::new(title).size(12.0).color(c.text_secondary).strong());
    ui.add_space(10.0);
}

fn big_stat(ui: &mut egui::Ui, value: u32, label: &str, color: egui::Color32, c: &ThemeColors) {
    egui::Frame::NONE
        .fill(c.bg_stat_box)
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 14))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(format!("{}", value)).size(36.0).color(color).strong());
                ui.add_space(2.0);
                ui.label(egui::RichText::new(label).size(10.0).color(c.text_muted).strong());
            });
        });
}

fn action_button(ui: &mut egui::Ui, text: &str, bg: egui::Color32, enabled: bool, c: &ThemeColors) -> bool {
    let (fill, text_color) = if enabled {
        (bg, egui::Color32::WHITE)
    } else {
        (c.btn_disabled_bg, c.btn_disabled_text)
    };
    ui.add_enabled(
        enabled,
        egui::Button::new(egui::RichText::new(text).size(13.0).color(text_color).strong())
            .fill(fill)
            .stroke(egui::Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(8))
            .min_size(egui::vec2(ui.available_width(), 38.0)),
    ).clicked()
}

fn info_badge(ui: &mut egui::Ui, value: &str, label: &str, color: egui::Color32, c: &ThemeColors) {
    egui::Frame::NONE
        .fill(c.bg_stat_box)
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(value).size(20.0).color(color).strong());
                ui.add_space(2.0);
                ui.label(egui::RichText::new(label).size(9.0).color(c.text_muted));
            });
        });
}

fn paint_vn_flag(ui: &mut egui::Ui) {
    let flag_size = egui::vec2(20.0, 14.0);
    let (flag_rect, _) = ui.allocate_exact_size(flag_size, egui::Sense::hover());
    let p = ui.painter_at(flag_rect);
    p.rect_filled(flag_rect, egui::CornerRadius::same(2), egui::Color32::from_rgb(218, 37, 29));
    let cx = flag_rect.center().x;
    let cy = flag_rect.center().y;
    let star_r = 4.5_f32;
    let star_color = egui::Color32::from_rgb(255, 218, 68);
    let pts: Vec<egui::Pos2> = (0..5).map(|i| {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI * 2.0 / 5.0;
        egui::pos2(cx + star_r * angle.cos(), cy + star_r * angle.sin())
    }).collect();
    let inner: Vec<egui::Pos2> = (0..5).map(|i| {
        let angle = -std::f32::consts::FRAC_PI_2 + (i as f32 + 0.5) * std::f32::consts::PI * 2.0 / 5.0;
        egui::pos2(cx + star_r * 0.4 * angle.cos(), cy + star_r * 0.4 * angle.sin())
    }).collect();
    for i in 0..5 {
        p.add(egui::Shape::convex_polygon(vec![pts[i], inner[i], inner[if i == 0 { 4 } else { i - 1 }]], star_color, egui::Stroke::NONE));
        p.add(egui::Shape::convex_polygon(vec![pts[i], inner[i], egui::pos2(cx, cy)], star_color, egui::Stroke::NONE));
    }
}

fn lang_flag_label(lang: Language) -> (&'static str, egui::Color32, egui::Color32) {
    match lang {
        Language::Vi => ("VN", egui::Color32::from_rgb(255, 218, 68), egui::Color32::from_rgb(218, 37, 29)),
        Language::En => ("EN", egui::Color32::WHITE, egui::Color32::from_rgb(0, 82, 165)),
        Language::Ru => ("RU", egui::Color32::WHITE, egui::Color32::from_rgb(213, 43, 30)),
        Language::Zh => ("CN", egui::Color32::from_rgb(255, 222, 0), egui::Color32::from_rgb(222, 41, 16)),
    }
}

/// Draw a Windows-style window control button using the painter.
fn win_btn(ui: &mut egui::Ui, kind: &str, hover_bg: egui::Color32, text_color: egui::Color32) -> bool {
    let btn_size = egui::vec2(46.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(btn_size, egui::Sense::click());
    let painter = ui.painter();

    // Hover background
    if resp.hovered() {
        painter.rect_filled(rect, 0.0, hover_bg);
    }

    let center = rect.center();
    let col = if resp.hovered() && kind == "close" { egui::Color32::WHITE } else { text_color };

    match kind {
        "minimize" => {
            // Horizontal line ─
            let y = center.y;
            painter.line_segment(
                [egui::pos2(center.x - 5.0, y), egui::pos2(center.x + 5.0, y)],
                egui::Stroke::new(1.0, col),
            );
        }
        "maximize" => {
            // Square □
            let half = 5.0;
            let tl = egui::pos2(center.x - half, center.y - half);
            let br = egui::pos2(center.x + half, center.y + half);
            painter.line_segment([tl, egui::pos2(br.x, tl.y)], egui::Stroke::new(1.0, col));
            painter.line_segment([egui::pos2(br.x, tl.y), br], egui::Stroke::new(1.0, col));
            painter.line_segment([br, egui::pos2(tl.x, br.y)], egui::Stroke::new(1.0, col));
            painter.line_segment([egui::pos2(tl.x, br.y), tl], egui::Stroke::new(1.0, col));
        }
        "close" => {
            // X shape ✕
            let half = 5.0;
            painter.line_segment(
                [egui::pos2(center.x - half, center.y - half), egui::pos2(center.x + half, center.y + half)],
                egui::Stroke::new(1.0, col),
            );
            painter.line_segment(
                [egui::pos2(center.x + half, center.y - half), egui::pos2(center.x - half, center.y + half)],
                egui::Stroke::new(1.0, col),
            );
        }
        _ => {}
    }

    resp.clicked()
}

// ═══════════════════════════════════════════════════
//  MAIN UI RENDER
// ═══════════════════════════════════════════════════
impl eframe::App for IavApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let running = self.state.is_running.load(Ordering::Relaxed);
        let live = self.state.live_count.load(Ordering::Relaxed);
        let die = self.state.die_count.load(Ordering::Relaxed);
        let retries = self.state.retry_count.load(Ordering::Relaxed);
        let unknown = self.state.unknown_count.load(Ordering::Relaxed);
        let total = self.state.total_loaded.load(Ordering::Relaxed);
        let done = live + die + unknown;
        let t = i18n::get(self.lang);
        let c = self.colors.clone();

        if running { ctx.request_repaint(); }

        // ─────────────────────────────────────
        //  ROUNDED WINDOW BACKGROUND
        // ─────────────────────────────────────
        let screen_rect = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::background()).rect_filled(
            screen_rect,
            egui::CornerRadius::same(12),
            c.bg_base,
        );

        // ─────────────────────────────────────
        //  CUSTOM TITLE BAR
        // ─────────────────────────────────────
        let tb_h = 32.0;
        egui::TopBottomPanel::top("titlebar")
            .frame(egui::Frame::NONE.fill(c.bg_surface).inner_margin(egui::Margin::ZERO))
            .exact_height(tb_h)
            .show(ctx, |ui| {
                let full_rect = ui.max_rect();

                // Draggable area (entire title bar)
                let drag_resp = ui.interact(full_rect, ui.id().with("tb_drag"), egui::Sense::click_and_drag());
                if drag_resp.dragged() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if drag_resp.double_clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(
                        !ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
                    ));
                }

                // Paint content on top of drag area
                ui.allocate_ui_at_rect(full_rect, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.add_space(8.0);

                        // ── App Icon ──
                        if let Some(tex) = &self.icon_texture {
                            let icon_h = 18.0;
                            let aspect = tex.size()[0] as f32 / tex.size()[1] as f32;
                            let icon_w = icon_h * aspect;
                            ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(icon_w, icon_h)));
                        }

                        ui.add_space(6.0);

                        // ── Window Title ──
                        ui.label(
                            egui::RichText::new("IAV - Instagram Account Validator")
                                .size(12.0)
                                .color(c.text_primary),
                        );
                        // Version badge — paint brush stroke style
                        let ver_text = format!(" Version {} ", env!("CARGO_PKG_VERSION"));
                        let ver_resp = ui.label(
                            egui::RichText::new(&ver_text)
                                .size(10.0)
                                .color(egui::Color32::TRANSPARENT)
                                .strong(),
                        );
                        // Paint brush stroke background behind the text
                        let r = ver_resp.rect.expand2(egui::vec2(2.0, 1.0));
                        let brush = vec![
                            egui::pos2(r.left() - 1.0, r.top() + 2.0),
                            egui::pos2(r.left() + 3.0, r.top() - 1.0),
                            egui::pos2(r.right() - 2.0, r.top() + 0.5),
                            egui::pos2(r.right() + 1.0, r.top() + 2.5),
                            egui::pos2(r.right() + 0.5, r.bottom() - 1.0),
                            egui::pos2(r.right() - 3.0, r.bottom() + 1.0),
                            egui::pos2(r.left() + 2.0, r.bottom() + 0.5),
                            egui::pos2(r.left() - 0.5, r.bottom() - 1.5),
                        ];
                        ui.painter().add(egui::Shape::convex_polygon(
                            brush,
                            egui::Color32::from_rgb(255, 203, 5),
                            egui::Stroke::NONE,
                        ));
                        // Re-draw text on top of the brush stroke
                        ui.painter().text(
                            ver_resp.rect.center(),
                            egui::Align2::CENTER_CENTER,
                            &ver_text,
                            egui::FontId::proportional(10.0),
                            egui::Color32::from_rgb(0, 48, 135),
                        );

                        // ── Right side ──
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // Window controls (right-most)
                            if win_btn(ui, "close", egui::Color32::from_rgb(232, 17, 35), c.text_secondary) {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                            if win_btn(ui, "maximize", c.bg_elevated, c.text_secondary) {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(
                                    !ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
                                ));
                            }
                            if win_btn(ui, "minimize", c.bg_elevated, c.text_secondary) {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                            }

                            ui.add_space(8.0);

                            // ── Language dropdown ──
                            let (flag_text, flag_fg, flag_bg) = lang_flag_label(self.lang);
                            let lang_btn = ui.add(
                                egui::Button::new(
                                    egui::RichText::new(format!("{} ▼", flag_text)).size(10.0).color(flag_fg).strong()
                                )
                                .fill(flag_bg)
                                .corner_radius(egui::CornerRadius::same(4))
                                .min_size(egui::vec2(48.0, 20.0))
                            );
                            if lang_btn.clicked() {
                                self.show_lang_popup = !self.show_lang_popup;
                            }
                            let popup_id = ui.make_persistent_id("lang_popup");
                            if self.show_lang_popup {
                                egui::Area::new(popup_id)
                                    .fixed_pos(lang_btn.rect.left_bottom() + egui::vec2(0.0, 2.0))
                                    .order(egui::Order::Foreground)
                                    .show(ctx, |ui| {
                                        egui::Frame::NONE
                                            .fill(c.bg_surface)
                                            .corner_radius(egui::CornerRadius::same(6))
                                            .stroke(egui::Stroke::new(1.0, c.border_subtle))
                                            .inner_margin(egui::Margin::same(4))
                                            .show(ui, |ui| {
                                                for l in Language::ALL {
                                                    let (lt, lf, lb) = lang_flag_label(l);
                                                    let selected = l == self.lang;
                                                    if ui.add(
                                                        egui::Button::new(
                                                            egui::RichText::new(lt).size(10.0).color(lf).strong()
                                                        )
                                                        .fill(if selected { lb } else { c.bg_elevated })
                                                        .corner_radius(egui::CornerRadius::same(4))
                                                        .min_size(egui::vec2(44.0, 20.0))
                                                    ).clicked() {
                                                        self.switch_lang(l);
                                                    }
                                                }
                                            });
                                    });
                            }

                            ui.add_space(4.0);

                            // ── Theme toggle ──
                            if ui.add(
                                egui::Button::new(egui::RichText::new(self.theme_mode.icon()).size(14.0))
                                    .fill(egui::Color32::TRANSPARENT)
                                    .corner_radius(egui::CornerRadius::same(4))
                                    .min_size(egui::vec2(28.0, 20.0))
                            ).clicked() {
                                self.switch_theme(ctx);
                            }

                            ui.add_space(8.0);

                            // ── Status dot ──
                            if running {
                                ui.label(egui::RichText::new("●").size(8.0).color(c.accent_green));
                            } else {
                                ui.label(egui::RichText::new("●").size(8.0).color(c.text_muted));
                            }
                        });
                    });
                });
            });

        // ─────────────────────────────────────
        //  FOOTER
        // ─────────────────────────────────────
        egui::TopBottomPanel::bottom("footer")
            .frame(egui::Frame::NONE.fill(c.bg_surface).inner_margin(egui::Margin::symmetric(16, 8)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(t.elapsed).size(10.0).color(c.text_muted));
                    ui.label(egui::RichText::new(self.elapsed_str()).size(10.0).color(c.accent_cyan).strong());
                    if total > 0 && running {
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new("●").size(4.0).color(c.text_muted));
                        ui.add_space(4.0);
                        let secs = self.start_time.map(|st| st.elapsed().as_secs()).unwrap_or(1).max(1);
                        let speed = done as f64 / secs as f64;
                        ui.label(egui::RichText::new(format!("{:.1} checks/s", speed)).size(10.0).color(c.accent_green));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        paint_vn_flag(ui);
                        ui.add_space(4.0);
                        if ui.add(egui::Label::new(
                            egui::RichText::new("© 2025 HASOFTWARE").size(10.0).color(c.text_primary).strong()
                        ).sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            let _ = open::that("https://t.me/Hoanganhdev");
                        }
                    });
                });
            });

        // ─────────────────────────────────────
        //  MAIN CONTENT
        // ─────────────────────────────────────
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(c.bg_base).inner_margin(egui::Margin::symmetric(14, 12)))
            .show(ctx, |ui| {
                let total_width = ui.available_width();
                let left_width = total_width * 0.44;
                let right_width = total_width - left_width - 12.0;

                ui.horizontal(|ui| {
                    // ════════ LEFT PANEL ════════
                    ui.vertical(|ui| {
                        ui.set_width(left_width);

                        premium_card(ui, &c, Some(c.accent_purple), |ui| {
                            card_header(ui, t.controls, &c);
                            ui.columns(2, |cols| {
                                if action_button(&mut cols[0], &format!("▶  {}", t.start), c.accent_green, !running, &c) {
                                    self.start_check();
                                }
                                if action_button(&mut cols[1], &format!("■  {}", t.stop), c.accent_red, running, &c) {
                                    self.stop_check();
                                }
                            });
                            ui.add_space(6.0);
                            ui.columns(2, |cols| {
                                if action_button(&mut cols[0], &format!("📂  {}", t.data), c.accent_blue, !running, &c) {
                                    self.import_data();
                                }
                                if action_button(&mut cols[1], &format!("🌐  {}", t.proxy), c.accent_purple, !running, &c) {
                                    self.import_proxy();
                                }
                            });
                            ui.add_space(6.0);
                            if action_button(ui, &format!("📁  {}", t.result_folder), c.btn_neutral, true, &c) {
                                self.open_result_folder();
                            }
                        });

                        ui.add_space(8.0);

                        premium_card(ui, &c, Some(c.accent_cyan), |ui| {
                            card_header(ui, t.configuration, &c);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(t.threads).size(12.0).color(c.text_secondary));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let mut tv = self.config.threads as i32;
                                    if ui.add_enabled(!running, egui::DragValue::new(&mut tv).range(1..=1000).speed(1)).changed() {
                                        self.config.threads = tv.max(1) as u32;
                                        self.config.save();
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(t.api_version).size(12.0).color(c.text_secondary));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let labels = ["Web GraphQL", "Android"];
                                    let prev = self.api_index;
                                    egui::ComboBox::from_id_salt("api_sel")
                                        .selected_text(labels[self.api_index])
                                        .width(120.0)
                                        .show_ui(ui, |ui| {
                                            for (i, l) in labels.iter().enumerate() {
                                                ui.selectable_value(&mut self.api_index, i, *l);
                                            }
                                        });
                                    if self.api_index != prev {
                                        self.config.set_api_version(if self.api_index == 0 { ApiVersion::Web } else { ApiVersion::Android });
                                        self.config.save();
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(t.data_format).size(12.0).color(c.text_secondary));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let fmt_labels = ["user|pass|...", "user:pass|..."];
                                    let prev_fmt = self.format_index;
                                    egui::ComboBox::from_id_salt("fmt_sel")
                                        .selected_text(fmt_labels[self.format_index])
                                        .width(120.0)
                                        .show_ui(ui, |ui| {
                                            for (i, l) in fmt_labels.iter().enumerate() {
                                                ui.selectable_value(&mut self.format_index, i, *l);
                                            }
                                        });
                                    if self.format_index != prev_fmt {
                                        self.config.data_format = if self.format_index == 0 { "pipe".to_string() } else { "colon".to_string() };
                                        self.config.save();
                                    }
                                });
                            });
                        });

                        ui.add_space(8.0);

                        premium_card(ui, &c, None, |ui| {
                            card_header(ui, t.loaded_data, &c);
                            ui.columns(2, |cols| {
                                info_badge(&mut cols[0], &format!("{}", self.proxy_count), t.proxies, c.accent_purple, &c);
                                info_badge(&mut cols[1], &format!("{}", self.account_count), t.accounts, c.accent_blue, &c);
                            });
                        });

                        ui.add_space(8.0);

                        // ════════ TRUSTED PARTNERS (left) ════════
                        premium_card(ui, &c, Some(c.accent_orange), |ui| {
                            card_header(ui, t.trusted_partners, &c);
                            ui.horizontal_wrapped(|ui| {
                                let partners = [
                                    ("Ukey.vn", "https://ukey.vn"),
                                    ("UCerts.io", "https://ucerts.io"),
                                    ("UApps.io", "https://uapps.io"),
                                    ("Umulti.com", "https://umulti.com"),
                                    ("Muafollowgiare.com", "https://muafollowgiare.com"),
                                ];
                                for (name, url) in &partners {
                                    if ui.add(
                                        egui::Button::new(egui::RichText::new(*name).size(10.0).color(c.accent_blue).strong())
                                            .fill(c.bg_stat_box)
                                            .stroke(egui::Stroke::new(1.0, c.border_subtle))
                                            .corner_radius(egui::CornerRadius::same(4))
                                            .min_size(egui::vec2(0.0, 22.0))
                                    ).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        let _ = open::that(url);
                                    }
                                }
                            });
                        });
                    });

                    ui.add_space(12.0);

                    // ════════ RIGHT PANEL ════════
                    ui.vertical(|ui| {
                        ui.set_width(right_width);

                        premium_card(ui, &c, Some(c.accent_green), |ui| {
                            card_header(ui, t.statistics, &c);
                            ui.columns(2, |cols| {
                                big_stat(&mut cols[0], live, t.live, c.accent_green, &c);
                                big_stat(&mut cols[1], die, t.die, c.accent_red, &c);
                            });
                            ui.add_space(6.0);
                            ui.columns(2, |cols| {
                                big_stat(&mut cols[0], retries, t.retries, c.accent_orange, &c);
                                big_stat(&mut cols[1], unknown, t.unknown, c.accent_gray, &c);
                            });
                        });

                        ui.add_space(8.0);

                        premium_card(ui, &c, Some(c.accent_pink), |ui| {
                            card_header(ui, t.progress, &c);
                            let progress = if total > 0 { done as f32 / total as f32 } else { 0.0 };
                            let pct = (progress * 100.0) as u32;
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("{}%", pct))
                                        .size(44.0)
                                        .color(if pct >= 100 { c.accent_green } else { c.accent_purple })
                                        .strong(),
                                );
                                ui.add_space(2.0);
                                ui.label(egui::RichText::new(format!("{} / {} {}", done, total, t.checked)).size(11.0).color(c.text_secondary));
                            });
                            ui.add_space(10.0);
                            ui.add(
                                egui::ProgressBar::new(progress)
                                    .fill(c.accent_purple)
                                    .animate(running)
                                    .desired_height(10.0),
                            );
                            if total > 0 {
                                ui.add_space(6.0);
                                ui.vertical_centered(|ui| {
                                    let rem = total.saturating_sub(done);
                                    ui.label(egui::RichText::new(format!("{} {}", rem, t.remaining)).size(10.0).color(c.text_muted));
                                });
                            }
                        });

                        ui.add_space(8.0);

                        // ════════ CONTACT US (right) ════════
                        premium_card(ui, &c, Some(c.accent_blue), |ui| {
                            card_header(ui, t.contact_us, &c);
                            ui.horizontal_wrapped(|ui| {
                                // Telegram with paper-plane icon
                                let tg_btn = ui.add(
                                    egui::Button::new(egui::RichText::new("     Telegram").size(11.0).color(egui::Color32::WHITE).strong())
                                        .fill(egui::Color32::from_rgb(36, 161, 222))
                                        .corner_radius(egui::CornerRadius::same(6))
                                        .min_size(egui::vec2(0.0, 28.0))
                                );
                                // Draw Telegram paper-plane icon
                                {
                                    let r = tg_btn.rect;
                                    let p = ui.painter();
                                    let cx = r.left() + 18.0;
                                    let cy = r.center().y;
                                    let col = egui::Color32::WHITE;
                                    // Paper plane shape
                                    p.add(egui::Shape::convex_polygon(
                                        vec![
                                            egui::pos2(cx - 6.0, cy - 1.0),
                                            egui::pos2(cx + 6.0, cy - 4.0),
                                            egui::pos2(cx + 1.0, cy + 1.0),
                                            egui::pos2(cx - 1.0, cy + 4.0),
                                        ],
                                        col, egui::Stroke::NONE,
                                    ));
                                }
                                if tg_btn.clicked() {
                                    let _ = open::that("https://t.me/Hoanganhdev");
                                }

                                ui.add_space(4.0);

                                // Facebook with 'f' icon
                                let fb_btn = ui.add(
                                    egui::Button::new(egui::RichText::new("     Facebook").size(11.0).color(egui::Color32::WHITE).strong())
                                        .fill(egui::Color32::from_rgb(24, 119, 242))
                                        .corner_radius(egui::CornerRadius::same(6))
                                        .min_size(egui::vec2(0.0, 28.0))
                                );
                                // Draw Facebook 'f' icon
                                {
                                    let r = fb_btn.rect;
                                    let cx = r.left() + 18.0;
                                    let cy = r.center().y;
                                    ui.painter().text(
                                        egui::pos2(cx, cy),
                                        egui::Align2::CENTER_CENTER,
                                        "f",
                                        egui::FontId::proportional(14.0),
                                        egui::Color32::WHITE,
                                    );
                                }
                                if fb_btn.clicked() {
                                    let _ = open::that("https://facebook.com/100007353125377");
                                }

                                ui.add_space(4.0);

                                // Buy IG with Instagram icon
                                let ig_btn = ui.add(
                                    egui::Button::new(egui::RichText::new(format!("     {}", t.buy_ig)).size(11.0).color(egui::Color32::WHITE).strong())
                                        .fill(egui::Color32::from_rgb(225, 48, 108))
                                        .corner_radius(egui::CornerRadius::same(6))
                                        .min_size(egui::vec2(0.0, 28.0))
                                );
                                // Draw Instagram camera icon
                                {
                                    let r = ig_btn.rect;
                                    let p = ui.painter();
                                    let cx = r.left() + 18.0;
                                    let cy = r.center().y;
                                    let col = egui::Color32::WHITE;
                                    // Rounded square outline
                                    let half = 5.5;
                                    let tl = egui::pos2(cx - half, cy - half);
                                    let br = egui::pos2(cx + half, cy + half);
                                    let sq = egui::Rect::from_min_max(tl, br);
                                    p.rect_filled(sq, 2.5, egui::Color32::TRANSPARENT);
                                    // Square border
                                    let pts = [
                                        [egui::pos2(tl.x + 2.0, tl.y), egui::pos2(br.x - 2.0, tl.y)],
                                        [egui::pos2(br.x, tl.y + 2.0), egui::pos2(br.x, br.y - 2.0)],
                                        [egui::pos2(br.x - 2.0, br.y), egui::pos2(tl.x + 2.0, br.y)],
                                        [egui::pos2(tl.x, br.y - 2.0), egui::pos2(tl.x, tl.y + 2.0)],
                                    ];
                                    for seg in &pts {
                                        p.line_segment(*seg, egui::Stroke::new(1.2, col));
                                    }
                                    // Lens circle
                                    p.circle_stroke(egui::pos2(cx, cy), 3.0, egui::Stroke::new(1.2, col));
                                    // Flash dot
                                    p.circle_filled(egui::pos2(cx + 3.5, cy - 3.5), 1.0, col);
                                }
                                if ig_btn.clicked() {
                                    let _ = open::that("https://t.me/Hoanganhdev");
                                }
                            });
                        });
                    });
                });
            });
    }
}
