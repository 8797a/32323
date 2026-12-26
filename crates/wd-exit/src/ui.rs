//! 界面布局按原版桌面首页：侧边栏、连接圆环、本地代理卡片、实时流量。
//! 出口页沿用原版 exit_picker.dart 的国家列表。

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Layout, Margin, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Vec2,
};

use crate::{
    backend::{Backend, Choice, State, config_path, current_choice},
    countries::label,
    system_proxy::SystemProxy,
};
use wd_ipc::v1::ConnectionPhase;

include!(concat!(env!("OUT_DIR"), "/flags.rs"));

// 配色取自原版 wd_theme.dart。
const EMBER: Color32 = Color32::from_rgb(0xC2, 0x50, 0x0C);
const INK: Color32 = Color32::from_rgb(0x1C, 0x1B, 0x18);
const MUTED: Color32 = Color32::from_rgb(0x5D, 0x5A, 0x52);
const CANVAS: Color32 = Color32::from_rgb(0xF5, 0xF4, 0xF1);
const HAIRLINE: Color32 = Color32::from_rgb(0xE4, 0xE1, 0xDA);
const TRACK: Color32 = Color32::from_rgb(0xD8, 0xD4, 0xCB);
const QUIET: Color32 = Color32::from_rgb(0xED, 0xEB, 0xE4);
const SOFT: Color32 = Color32::from_rgb(0xFC, 0xF3, 0xEE);
const SOFT_STRONG: Color32 = Color32::from_rgb(0xF6, 0xE9, 0xDF);
const SUCCESS: Color32 = Color32::from_rgb(0x12, 0x82, 0x57);
const CAUTION: Color32 = Color32::from_rgb(0xA1, 0x5C, 0x00);
const DANGER: Color32 = Color32::from_rgb(0xB3, 0x26, 0x1E);
const INBOUND: Color32 = Color32::from_rgb(0x17, 0x70, 0x8C);
const OUTBOUND: Color32 = Color32::from_rgb(0x7A, 0x4C, 0xC9);

const SIDEBAR_WIDTH: f32 = 200.0;
const GAP: f32 = 16.0;
const SAMPLES: usize = 60;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Exit,
}

pub fn run(backend: Backend) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([920.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Usque",
        options,
        Box::new(|cc| {
            setup(&cc.egui_ctx);
            let data_dir = config_path()
                .parent()
                .map(std::path::Path::to_path_buf)
                .unwrap_or_default();
            let in_use = std::net::TcpStream::connect("127.0.0.1:8080").is_ok();
            Ok(Box::new(App {
                system_proxy: SystemProxy::open(&data_dir, in_use),
                backend,
                page: Page::Home,
                chain: None,
                search: String::new(),
                explain: false,
                manage: false,
                recent: Vec::new(),
                accepted: false,
                details: false,
                traffic: VecDeque::new(),
                sampled: Instant::now(),
            }))
        }),
    )
}

fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}

fn heading(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).family(bold()).size(size).color(INK)
}

/// egui 自带字体没有汉字，借用系统字体。
fn setup(ctx: &egui::Context) {
    egui_extras::install_image_loaders(ctx);
    let regular = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    ];
    let strong = [
        "C:\\Windows\\Fonts\\msyhbd.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Bold.ttc",
    ];
    let read = |paths: &[&str]| paths.iter().find_map(|path| std::fs::read(path).ok());
    let mut fonts = FontDefinitions::default();
    if let Some(bytes) = read(&regular) {
        fonts
            .font_data
            .insert("cjk".into(), FontData::from_owned(bytes).into());
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push("cjk".into());
        }
    }
    // "bold" 一定要注册，找不到粗体时退回常规字体。
    let mut strong_family = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(bytes) = read(&strong) {
        fonts
            .font_data
            .insert("cjk-bold".into(), FontData::from_owned(bytes).into());
        strong_family.insert(0, "cjk-bold".into());
    }
    fonts.families.insert(bold(), strong_family);
    ctx.set_fonts(fonts);
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = CANVAS;
    visuals.override_text_color = Some(INK);
    visuals.selection.bg_fill = SOFT_STRONG;
    visuals.selection.stroke = Stroke::new(1.0_f32, EMBER);
    visuals.hyperlink_color = EMBER;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, HAIRLINE);
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| style.spacing.item_spacing = Vec2::new(8.0, 6.0));
}

struct App {
    backend: Backend,
    system_proxy: SystemProxy,
    page: Page,
    /// None 表示跟随已保存的选择。
    chain: Option<bool>,
    search: String,
    explain: bool,
    manage: bool,
    recent: Vec<String>,
    accepted: bool,
    details: bool,
    /// 每秒一个 (下载, 上传) 速率。
    traffic: VecDeque<(f32, f32)>,
    sampled: Instant,
}

fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).size(13.0).color(MUTED)
}

fn radio(ui: &mut egui::Ui, selected: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
    let color = if selected { EMBER } else { MUTED };
    ui.painter()
        .circle_stroke(rect.center(), 9.0, Stroke::new(2.0_f32, color));
    if selected {
        ui.painter().circle_filled(rect.center(), 5.0, color);
    }
}

/// 一行可点击的条目。
fn row(
    ui: &mut egui::Ui,
    enabled: bool,
    fill: Color32,
    border: Color32,
    content: impl FnOnce(&mut egui::Ui),
) -> bool {
    let frame = egui::Frame::new()
        .inner_margin(Margin::symmetric(10, 9))
        .corner_radius(CornerRadius::same(12))
        .fill(fill);
    let response = frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(content);
        })
        .response;
    let response = ui.interact(response.rect, response.id.with("row"), Sense::click());
    let hovered = enabled && response.hovered();
    ui.painter().rect_stroke(
        response.rect,
        CornerRadius::same(12),
        Stroke::new(1.0_f32, if hovered { EMBER } else { border }),
        StrokeKind::Inside,
    );
    enabled && response.clicked()
}

fn country_row(ui: &mut egui::Ui, enabled: bool, code: &str, value: String, selected: bool) -> bool {
    row(ui, enabled, Color32::WHITE, Color32::TRANSPARENT, |ui| {
        match flag(code) {
            Some(bytes) => {
                ui.add(
                    egui::Image::from_bytes(format!("bytes://flag-{code}.png"), bytes)
                        .fit_to_exact_size(Vec2::new(30.0, 20.0)),
                );
            }
            None => {
                ui.add_sized([30.0, 20.0], egui::Label::new(muted(code)));
            }
        }
        ui.label(label(code));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            radio(ui, selected);
            ui.label(muted(value));
        });
    })
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(500));
        let state = self.backend.state();
        self.sample(&state);
        let connected = matches!(
            state.snapshot.phase(),
            ConnectionPhase::Connected
                | ConnectionPhase::Degraded
                | ConnectionPhase::Reconnecting
        );
        self.system_proxy.sync(connected, &http_address(&state));
        egui::SidePanel::left("nav")
            .exact_width(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(egui::Frame::new().fill(CANVAS).inner_margin(Margin::symmetric(10, 16)))
            .show(ctx, |ui| self.sidebar(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(CANVAS).inner_margin(Margin::same(24)))
            .show(ctx, |ui| match self.page {
                Page::Home => {
                    egui::ScrollArea::vertical()
                        .auto_shrink(false)
                        .show(ui, |ui| self.home(ui, &state));
                }
                Page::Exit => self.exit_page(ui, &state),
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.system_proxy.shutdown();
        self.backend.shutdown();
    }
}

fn is_active(state: &State) -> bool {
    !matches!(
        state.snapshot.phase(),
        ConnectionPhase::Unspecified | ConnectionPhase::Disconnected | ConnectionPhase::Error
    )
}

fn card<R>(
    ui: &mut egui::Ui,
    size: Vec2,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    const PADDING: f32 = 20.0;
    egui::Frame::new()
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.0_f32, HAIRLINE))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(PADDING as i8))
        .show(ui, |ui| {
            // 边框本身占 2 像素。
            let inner = size - Vec2::splat(PADDING * 2.0 + 2.0);
            ui.set_width(inner.x);
            ui.set_min_height(inner.y);
            ui.with_layout(Layout::top_down(Align::Min), content).inner
        })
}

fn divider(ui: &mut egui::Ui) {
    ui.add_space(8.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1.0_f32, HAIRLINE));
    ui.add_space(8.0);
}

#[derive(Clone, Copy)]
enum Icon {
    Home,
    Pin,
}

fn icon(painter: &egui::Painter, center: Pos2, kind: Icon, color: Color32) {
    let stroke = Stroke::new(1.6_f32, color);
    let at = |x: f32, y: f32| center + Vec2::new(x, y);
    match kind {
        Icon::Home => {
            painter.add(Shape::line(
                vec![at(-9.0, -1.0), at(0.0, -9.0), at(9.0, -1.0)],
                stroke,
            ));
            painter.add(Shape::line(
                vec![at(-7.0, -2.0), at(-7.0, 8.0), at(7.0, 8.0), at(7.0, -2.0)],
                stroke,
            ));
        }
        Icon::Pin => {
            painter.circle_stroke(at(0.0, -2.0), 6.5, stroke);
            painter.circle_stroke(at(0.0, -2.0), 2.0, stroke);
            painter.add(Shape::line(
                vec![at(-5.0, 2.0), at(0.0, 9.0), at(5.0, 2.0)],
                stroke,
            ));
        }
    }
}

/// 圆环的状态，对应原版 ConnectionRing。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ring {
    Idle,
    Scan,
    Steady,
    Fault,
}

/// 画刻度圆环和中间的电源按钮，返回按钮是否被点击。
fn connection_ring(
    ui: &mut egui::Ui,
    size: f32,
    ring: Ring,
    accent: Color32,
    action: &str,
    enabled: bool,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let center = rect.center();
    let outer = size / 2.0 - 1.0;
    let radius = outer - 17.0;
    let engaged = ring == Ring::Steady;
    let button = Rect::from_center_size(center, Vec2::splat(size * 0.5));
    let response = ui.interact(button, ui.id().with("power"), Sense::click());
    let hovered = enabled && response.hovered() && ui.rect_contains_pointer(button);
    let time = ui.input(|input| input.time) as f32;
    let painter = ui.painter();

    painter.circle_stroke(center, radius, Stroke::new(2.0_f32, TRACK));
    if engaged {
        painter.circle_stroke(center, radius, Stroke::new(2.8_f32, accent));
    }
    let head = (time / 1.6).fract();
    for tick in 0..60_u8 {
        let fraction = f32::from(tick) / 60.0;
        let angle = fraction * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let length = if tick % 5 == 0 { 10.0 } else { 5.5 };
        let lit = match ring {
            Ring::Idle => false,
            Ring::Scan => (head - fraction).rem_euclid(1.0) < 0.24,
            Ring::Steady | Ring::Fault => true,
        };
        let direction = Vec2::angled(angle);
        painter.line_segment(
            [
                center + direction * (outer - length),
                center + direction * outer,
            ],
            Stroke::new(1.5_f32, if lit { accent } else { TRACK }),
        );
    }
    if ring == Ring::Scan {
        ui.ctx().request_repaint();
    }

    let (fill, text) = if !enabled {
        (QUIET, MUTED)
    } else if engaged {
        (QUIET, INK)
    } else {
        (EMBER, Color32::WHITE)
    };
    let painter = ui.painter();
    painter.circle_filled(center, size * 0.25, fill);
    if hovered {
        painter.circle_stroke(center, size * 0.25 + 4.0, Stroke::new(2.0_f32, EMBER));
    }
    // 电源图标：上方留口的圆弧加一条竖线。
    let icon_center = center - Vec2::new(0.0, 14.0);
    let arc: Vec<Pos2> = (0..=28_u8)
        .map(|step| {
            let angle = -std::f32::consts::FRAC_PI_2 + 0.65 + f32::from(step) / 28.0 * 4.98;
            icon_center + Vec2::angled(angle) * 11.0
        })
        .collect();
    painter.add(Shape::line(arc, Stroke::new(2.4_f32, text)));
    painter.line_segment(
        [
            icon_center - Vec2::new(0.0, 14.0),
            icon_center - Vec2::new(0.0, 2.0),
        ],
        Stroke::new(2.4_f32, text),
    );
    painter.text(
        center + Vec2::new(0.0, 20.0),
        Align2::CENTER_CENTER,
        action,
        FontId::new(17.0, bold()),
        text,
    );
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && response.clicked()
}

fn readout(ui: &mut egui::Ui, title: &str, value: &str) {
    ui.vertical(|ui| {
        ui.set_min_width(64.0);
        ui.label(muted(title));
        ui.label(RichText::new(value).size(14.0));
    });
}

fn rate(bytes: f32) -> String {
    if bytes >= 1024.0 * 1024.0 {
        format!("{:.1} MB/s", bytes / 1024.0 / 1024.0)
    } else {
        format!("{:.0} KB/s", bytes / 1024.0)
    }
}

fn choice_text(choice: Option<&Choice>) -> String {
    match choice {
        None | Some(Choice::Default) => "默认出口".to_owned(),
        Some(Choice::Region(code)) => format!("WARP · {}", label(code)),
        Some(Choice::ChainCountry(code)) => format!("链式代理 · {}", label(code)),
        Some(Choice::ChainNode { .. }) => "链式代理 · 指定节点".to_owned(),
    }
}

/// 界面只给中文提示和错误码，不显示内核的英文报错。
fn error_text(state: &State) -> Option<String> {
    if let Some(error) = &state.error {
        return Some(error.clone());
    }
    state
        .snapshot
        .error
        .as_ref()
        .map(|error| format!("连接失败，请检查网络后重试。（{}）", error.code))
}

impl App {
    fn search_box(&mut self, ui: &mut egui::Ui) {
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text("搜索国家/地区")
                .margin(Margin::symmetric(12, 10))
                .desired_width(f32::INFINITY),
        );
    }

    fn matches(&self, code: &str) -> bool {
        let query = self.search.trim().to_lowercase();
        query.is_empty()
            || code.to_lowercase().contains(&query)
            || label(code).to_lowercase().contains(&query)
    }

    fn heading(&self, ui: &mut egui::Ui, state: &State, text: &str) {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(text).size(16.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let working = !matches!(state.refresh_stage.as_str(), "" | "idle" | "complete")
                    && !state.refresh_stage.eq_ignore_ascii_case("failed");
                if working {
                    ui.spinner();
                } else if ui.button("刷新").clicked() {
                    self.backend.refresh_directory();
                }
            });
        });
    }

    fn ranked(&self, state: &State, count: fn(&wd_ipc::v1::VpnGateCountry) -> u32) -> Vec<(String, u32)> {
        let mut list: Vec<(String, u32)> = state
            .countries
            .iter()
            .map(|c| (c.country_code.clone(), count(c)))
            .filter(|(code, n)| !code.is_empty() && *n > 0 && self.matches(code))
            .collect();
        list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        list
    }

    fn warp_rows(&mut self, ui: &mut egui::Ui, state: &State, saved: Option<&Choice>) -> Option<Choice> {
        let enabled = state.busy.is_none() && state.profile.is_some();
        let mut picked = None;
        let is_default = saved == Some(&Choice::Default);
        let (fill, border) = if is_default {
            (SOFT, EMBER)
        } else {
            (Color32::WHITE, HAIRLINE)
        };
        if row(ui, enabled, fill, border, |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("默认").strong());
                ui.label(muted("WARP 按你的网络位置分配出口，不使用辅助节点。"));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| radio(ui, is_default));
        }) {
            picked = Some(Choice::Default);
        }
        self.heading(ui, state, "选择国家或地区");
        ui.label(muted("直连 Cloudflare WARP，出口位于所选国家\n辅助节点仅用于建立连接，随后断开，不转发你的流量。"));
        if self.explain {
            ui.label(muted("1. 经辅助节点建立 WARP 连接，Cloudflare 分配该国出口。\n2. 同一条连接迁回你的网络，直连官方端点。\n3. 断开辅助节点，核对出口国家，不符则换节点重连。"));
        }
        self.search_box(ui);
        let counts = self.ranked(state, |c| c.verified_count);
        let selected = |code: &str| matches!(saved, Some(Choice::Region(c)) if c == code);
        let mut list = |ui: &mut egui::Ui, code: &str, n: u32| {
            if country_row(ui, enabled, code, format!("{n} 个辅助节点"), selected(code)) {
                picked = Some(Choice::Region(code.to_owned()));
            }
        };
        let recent: Vec<(String, u32)> = if self.search.is_empty() {
            self.recent
                .iter()
                .filter_map(|code| counts.iter().find(|(c, _)| c == code).cloned())
                .collect()
        } else {
            Vec::new()
        };
        if !recent.is_empty() {
            ui.label(muted("最近使用"));
            for (code, n) in &recent {
                list(ui, code, *n);
            }
            ui.label(muted("所有国家和地区"));
        }
        for (code, n) in &counts {
            if !recent.iter().any(|(c, _)| c == code) {
                list(ui, code, *n);
            }
        }
        if counts.is_empty() {
            ui.label(muted("暂无可用节点。节点要先通过隧道测试才会计数。"));
        }
        self.failures(ui, state);
        if ui.button(if self.explain { "收起说明" } else { "更多选项" }).clicked() {
            self.explain = !self.explain;
        }
        picked
    }

    fn chain_rows(&mut self, ui: &mut egui::Ui, state: &State, saved: Option<&Choice>) -> Option<Choice> {
        let enabled = state.busy.is_none() && state.profile.is_some();
        let mut picked = None;
        self.heading(ui, state, "VPN Gate");
        ui.label(muted("经 WARP 连接志愿者节点作为最终出口。节点运营者能看到你访问的地址和未加密内容。"));
        self.search_box(ui);
        if ui.button(if self.manage { "按国家选择" } else { "管理链式代理" }).clicked() {
            self.manage = !self.manage;
        }
        if self.manage {
            let query = self.search.trim();
            for server in state
                .servers
                .iter()
                .filter(|s| s.unsupported_reason.is_empty())
                .filter(|s| self.matches(&s.country_code) || s.ip.contains(query))
            {
                let selected = matches!(saved, Some(Choice::ChainNode { id, .. }) if *id == server.id);
                let ping = server.ping_ms.map_or(String::new(), |ms| format!("{ms} ms"));
                if row(ui, enabled, Color32::WHITE, Color32::TRANSPARENT, |ui| {
                    ui.label(format!("{} · {}", label(&server.country_code), server.ip));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        radio(ui, selected);
                        ui.label(muted(ping));
                    });
                }) {
                    picked = Some(Choice::ChainNode {
                        id: server.id.clone(),
                        sha256: server.config_sha256.clone(),
                    });
                }
            }
        } else {
            for (code, n) in self.ranked(state, |c| c.server_count) {
                let selected = matches!(saved, Some(Choice::ChainCountry(c)) if *c == code);
                if country_row(ui, enabled, &code, format!("{n} 个节点"), selected) {
                    picked = Some(Choice::ChainCountry(code));
                }
            }
        }
        if state.countries.is_empty() {
            ui.label(muted("还没有节点列表，点“刷新”。"));
        }
        self.failures(ui, state);
        picked
    }

    fn failures(&self, ui: &mut egui::Ui, state: &State) {
        // 内核会依次尝试多个下载地址，前面的失败、后面的成功是正常情况，
        // 只有全部失败时才提示。
        if !state.refresh_stage.eq_ignore_ascii_case("failed") {
            return;
        }
        ui.label(muted(if state.countries.is_empty() {
            "节点列表下载失败，请点“刷新”重试。"
        } else {
            "节点列表刷新失败，当前显示的是上次缓存的列表。"
        }));
    }

    fn sample(&mut self, state: &State) {
        if !is_active(state) {
            self.traffic.clear();
            return;
        }
        if self.sampled.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.sampled = Instant::now();
        if let Some(statistics) = &state.snapshot.statistics {
            self.traffic.push_back((
                statistics.download_bytes_per_second as f32,
                statistics.upload_bytes_per_second as f32,
            ));
            while self.traffic.len() > SAMPLES {
                self.traffic.pop_front();
            }
        }
    }

    fn tunnel_row(&mut self, ui: &mut egui::Ui, state: &State) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - 64.0).max(120.0));
                ui.label(heading("虚拟网卡", 15.0));
                let text = if state.tunnel_available {
                    "连接后，让全部应用的流量经过虚拟网卡"
                } else {
                    "先运行安装脚本，再从开始菜单打开本程序"
                };
                ui.add(egui::Label::new(muted(text)).wrap());
            });
            if state.tunnel_available {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if switch(ui, state.tunnel) && state.busy.is_none() {
                        self.backend.set_tunnel(!state.tunnel, is_active(state));
                    }
                });
            }
        });
        ui.add_space(4.0);
    }

    fn system_proxy_row(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - 64.0).max(120.0));
                ui.label(heading("系统代理", 15.0));
                ui.add(egui::Label::new(muted("连接后，让遵循系统代理的应用使用 HTTP 代理")).wrap());
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let on = self.system_proxy.enabled();
                if switch(ui, on) {
                    self.system_proxy.set_enabled(!on);
                }
            });
        });
        if self.system_proxy.failed() {
            ui.label(
                RichText::new("无法修改系统代理，请关掉开关后重试。")
                    .size(13.0)
                    .color(DANGER),
            );
        }
        ui.add_space(4.0);
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
            let painter = ui.painter();
            painter.circle_filled(rect.center(), 15.0, EMBER);
            painter.circle_stroke(rect.center(), 8.0, Stroke::new(2.0_f32, Color32::WHITE));
            ui.add_space(8.0);
            ui.label(heading("Usque", 18.0));
        });
        ui.add_space(20.0);
        for (page, kind, text) in [(Page::Home, Icon::Home, "首页"), (Page::Exit, Icon::Pin, "出口")] {
            let selected = self.page == page;
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::click());
            let painter = ui.painter();
            let pill = Rect::from_min_size(rect.min, Vec2::new(60.0, rect.height()));
            if selected {
                painter.rect_filled(pill, CornerRadius::same(12), SOFT_STRONG);
            } else if response.hovered() {
                painter.rect_filled(rect, CornerRadius::same(12), QUIET);
            }
            icon(painter, pill.center(), kind, if selected { EMBER } else { MUTED });
            painter.text(
                Pos2::new(pill.right() + 14.0, rect.center().y),
                Align2::LEFT_CENTER,
                text,
                FontId::new(15.0, bold()),
                if selected { INK } else { MUTED },
            );
            if response.clicked() {
                self.page = page;
            }
            ui.add_space(4.0);
        }
    }

    fn home(&mut self, ui: &mut egui::Ui, state: &State) {
        let width = ui.available_width() - 2.0;
        let side = if width >= 860.0 { 320.0 } else { 260.0 };
        let top = ui.cursor().top();
        let mut height = 340.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            let hero = card(ui, Vec2::new(width - side - GAP, height), |ui| self.hero(ui, state));
            height = hero.response.rect.height();
            card(ui, Vec2::new(side, height), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                self.tunnel_row(ui, state);
                divider(ui);
                self.system_proxy_row(ui);
                divider(ui);
                local_proxies(ui, state);
            });
        });
        ui.add_space(GAP - ui.spacing().item_spacing.y);
        let rest = (ui.clip_rect().bottom() - top - height - GAP - 2.0).clamp(220.0, 420.0);
        card(ui, Vec2::new(width, rest), |ui| self.traffic_card(ui, state));
    }

    fn hero(&mut self, ui: &mut egui::Ui, state: &State) {
        let phase = state.snapshot.phase();
        let (status, color, ring) = match phase {
            ConnectionPhase::Unspecified | ConnectionPhase::Disconnected => {
                ("未连接", TRACK, Ring::Idle)
            }
            ConnectionPhase::Preparing => ("准备中", EMBER, Ring::Scan),
            ConnectionPhase::ConnectingHttp3 | ConnectionPhase::ConnectingHttp2 => {
                ("连接中", EMBER, Ring::Scan)
            }
            ConnectionPhase::Connected => ("已连接", SUCCESS, Ring::Steady),
            ConnectionPhase::Degraded => ("已连接（不稳定）", CAUTION, Ring::Steady),
            ConnectionPhase::Reconnecting => ("重连中", CAUTION, Ring::Scan),
            ConnectionPhase::Disconnecting => ("断开中", EMBER, Ring::Scan),
            ConnectionPhase::Error => ("连接失败", DANGER, Ring::Fault),
        };
        let connecting = state.busy == Some("正在连接");
        let ring = if state.busy.is_some() && ring == Ring::Idle {
            Ring::Scan
        } else {
            ring
        };
        let registering = state.profile.is_some() && !state.identity_ready;
        let disconnecting = !registering && (is_active(state) || connecting);
        let (action, enabled) = if state.profile.is_none() {
            ("读取中", false)
        } else if registering {
            ("注册", self.accepted && state.busy.is_none())
        } else if disconnecting {
            ("断开", true)
        } else if phase == ConnectionPhase::Error {
            ("重试", state.busy.is_none())
        } else {
            ("连接", state.busy.is_none())
        };
        let choice = state.profile.as_ref().map(current_choice);
        let ring_color = if ring == Ring::Scan { EMBER } else { color };

        ui.horizontal(|ui| {
            ui.set_min_height(264.0);
            if connection_ring(ui, 248.0, ring, ring_color, action, enabled) {
                if registering {
                    self.backend.register();
                } else if disconnecting {
                    self.backend.disconnect();
                } else {
                    self.backend.connect();
                }
            }
            ui.add_space(20.0);
            ui.vertical(|ui| {
                ui.add_space(12.0);
                ui.label(RichText::new("默认账号").size(14.0).color(MUTED));
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 5.0, color);
                    ui.label(heading(status, 24.0));
                });
                ui.add_space(4.0);
                let exit = ui.add(
                    egui::Button::new(
                        RichText::new(format!("{}  ›", choice_text(choice.as_ref()))).size(14.0),
                    )
                    .frame(false),
                );
                if exit.clicked() {
                    self.page = Page::Exit;
                }
                ui.add_space(10.0);
                let transport = state.snapshot.transport.to_ascii_lowercase();
                let protocol = match () {
                    () if !is_active(state) || transport.is_empty() => "—",
                    () if transport.contains('3') => "HTTP/3",
                    () if transport.contains('2') => "HTTP/2",
                    () => transport.as_str(),
                };
                let family = state.snapshot.address_family.replace("ip", "IP");
                let family = if !is_active(state) || family.is_empty() {
                    "—".to_owned()
                } else {
                    family
                };
                let duration = state
                    .snapshot
                    .statistics
                    .as_ref()
                    .filter(|_| is_active(state))
                    .map_or("—".to_owned(), |statistics| {
                        let s = statistics.connected_seconds;
                        format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
                    });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    readout(ui, "协议", protocol);
                    readout(ui, "IP 类型", &family);
                    readout(ui, "持续时间", &duration);
                });
                ui.add_space(10.0);
                if let Some(region) = &state.snapshot.region {
                    if region.searching {
                        ui.label(muted(format!(
                            "正在寻找辅助节点 {}/{}",
                            region.attempts, region.max_attempts
                        )));
                    } else if !region.verified_country.is_empty() {
                        ui.label(muted(format!("出口国家：{}", label(&region.verified_country))));
                    }
                }
                if let Some(busy) = state.busy {
                    ui.label(muted(busy));
                }
                if registering {
                    ui.checkbox(&mut self.accepted, "我同意 Cloudflare WARP 服务条款");
                    ui.hyperlink_to("查看条款", "https://www.cloudflare.com/application/terms/");
                }
                if let Some(error) = error_text(state) {
                    ui.add(
                        egui::Label::new(RichText::new(error).size(13.0).color(DANGER)).wrap(),
                    );
                }
            });
        });
        divider(ui);
        let arrow = if self.details { "收起" } else { "展开" };
        ui.horizontal(|ui| {
            ui.label(heading("连接详情", 14.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(egui::Button::new(muted(arrow)).frame(false)).clicked() {
                    self.details = !self.details;
                }
            });
        });
        if self.details {
            let exit = state.snapshot.exit.as_ref().filter(|_| is_active(state));
            let text = |value: Option<&String>| {
                value
                    .filter(|value| !value.is_empty())
                    .cloned()
                    .unwrap_or_else(|| "—".to_owned())
            };
            egui::Grid::new("details")
                .num_columns(2)
                .spacing([24.0, 6.0])
                .show(ui, |ui| {
                    for (title, value) in [
                        ("出口 IPv4", text(exit.map(|exit| &exit.ipv4))),
                        ("出口 IPv6", text(exit.map(|exit| &exit.ipv6))),
                        ("重连次数", state.snapshot.reconnect_count.to_string()),
                    ] {
                        ui.label(muted(title));
                        ui.label(value);
                        ui.end_row();
                    }
                });
        }
    }

    fn traffic_card(&self, ui: &mut egui::Ui, state: &State) {
        let latest = self.traffic.back().copied();
        ui.horizontal(|ui| {
            ui.label(heading("实时流量", 16.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for (title, color, value) in [
                    ("↑ 上传", OUTBOUND, latest.map(|l| l.1)),
                    ("↓ 下载", INBOUND, latest.map(|l| l.0)),
                ] {
                    ui.vertical(|ui| {
                        ui.set_width(96.0);
                        ui.label(RichText::new(title).size(13.0).color(color));
                        ui.label(heading(value.map_or("—".to_owned(), rate), 16.0));
                    });
                }
            });
        });
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), ui.available_height().max(100.0)),
            Sense::hover(),
        );
        let painter = ui.painter();
        painter.hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0_f32, HAIRLINE));
        if !is_active(state) || self.traffic.len() < 2 {
            let hint = if is_active(state) {
                "正在收集流量数据"
            } else {
                "连接后显示流量"
            };
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                hint,
                FontId::proportional(14.0),
                MUTED,
            );
            return;
        }
        let peak = self
            .traffic
            .iter()
            .fold(1024.0_f32, |peak, (down, up)| peak.max(*down).max(*up));
        let step = rect.width() / (SAMPLES - 1) as f32;
        let start = SAMPLES - self.traffic.len();
        for (upload, color) in [(false, INBOUND), (true, OUTBOUND)] {
            let points = self
                .traffic
                .iter()
                .enumerate()
                .map(|(index, (down, up))| {
                    let value = if upload { *up } else { *down };
                    Pos2::new(
                        rect.left() + (start + index) as f32 * step,
                        rect.bottom() - 1.0 - value / peak * (rect.height() - 10.0),
                    )
                })
                .collect();
            painter.add(Shape::line(points, Stroke::new(2.0_f32, color)));
        }
    }

    fn exit_page(&mut self, ui: &mut egui::Ui, state: &State) {
        let size = Vec2::new(ui.available_width().min(640.0), ui.available_height());
        let choice = state.profile.as_ref().map(current_choice);
        card(ui, size, |ui| {
            ui.set_max_height(size.y - 42.0);
            ui.label(heading("出口", 20.0));
            ui.add_space(8.0);
            let saved_chain = matches!(
                choice,
                Some(Choice::ChainCountry(_) | Choice::ChainNode { .. })
            );
            let chain = self.chain.unwrap_or(saved_chain);
            ui.columns(2, |columns| {
                for (column, (value, text)) in columns
                    .iter_mut()
                    .zip([(false, "WARP"), (true, "链式代理")])
                {
                    let button = egui::Button::new(heading(text, 14.0).color(EMBER))
                        .fill(if chain == value { SOFT_STRONG } else { Color32::WHITE })
                        .stroke(Stroke::new(1.0_f32, HAIRLINE))
                        .corner_radius(CornerRadius::same(10));
                    let size = Vec2::new(column.available_width(), 42.0);
                    if column.add_sized(size, button).clicked() {
                        self.chain = Some(value);
                        self.search.clear();
                    }
                }
            });
            let connected = is_active(state);
            ui.label(muted(if connected {
                "选择后立即重新连接。"
            } else {
                "选择后立即保存，连接时使用。"
            }));
            if let Some(error) = &state.error {
                ui.label(RichText::new(error).size(13.0).color(DANGER));
            }
            egui::ScrollArea::vertical()
                .id_salt(chain)
                .auto_shrink(false)
                .show(ui, |ui| {
                    let picked = if chain {
                        self.chain_rows(ui, state, choice.as_ref())
                    } else {
                        self.warp_rows(ui, state, choice.as_ref())
                    };
                    if let Some(picked) = picked {
                        if let Choice::Region(code) = &picked {
                            self.recent.retain(|c| c != code);
                            self.recent.insert(0, code.clone());
                            self.recent.truncate(5);
                        }
                        self.backend.choose(picked, connected);
                    }
                });
        });
    }
}

fn http_address(state: &State) -> String {
    state
        .profile
        .as_ref()
        .and_then(|profile| profile.proxy.as_ref())
        .and_then(|proxy| proxy.http_listeners.first())
        .cloned()
        .unwrap_or_else(|| "127.0.0.1:8080".to_owned())
}

/// 原版样式的滑动开关。
fn switch(ui: &mut egui::Ui, on: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(52.0, 30.0), Sense::click());
    let painter = ui.painter();
    let (track, knob, radius, x) = if on {
        (EMBER, Color32::WHITE, 11.0, rect.right() - 15.0)
    } else {
        (QUIET, MUTED, 8.0, rect.left() + 15.0)
    };
    painter.rect(
        rect,
        CornerRadius::same(15),
        track,
        Stroke::new(1.5_f32, if on { EMBER } else { TRACK }),
        StrokeKind::Inside,
    );
    painter.circle_filled(Pos2::new(x, rect.center().y), radius, knob);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn local_proxies(ui: &mut egui::Ui, state: &State) {
    ui.label(heading("本地代理", 16.0));
    ui.add_space(4.0);
    let proxy = state
        .profile
        .as_ref()
        .and_then(|profile| profile.proxy.as_ref());
    for (name, listeners, fallback) in [
        ("HTTP", proxy.map(|p| &p.http_listeners), "127.0.0.1:8080"),
        ("SOCKS5", proxy.map(|p| &p.socks5_listeners), "127.0.0.1:1080"),
    ] {
        let address = listeners
            .and_then(|list| list.first())
            .map_or(fallback, String::as_str);
        ui.horizontal(|ui| {
            ui.add_sized([60.0, 24.0], egui::Label::new(muted(name)));
            ui.monospace(address);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(egui::Button::new(RichText::new("复制").color(EMBER)).frame(false))
                    .clicked()
                {
                    ui.ctx().copy_text(address.to_owned());
                }
            });
        });
    }
}
