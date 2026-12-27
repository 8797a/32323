//! 界面布局按原版桌面首页：侧边栏、连接圆环、本地代理卡片、实时流量。
//! 出口页沿用原版 exit_picker.dart 的国家列表。

use std::{
    collections::VecDeque,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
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
/// 原版 WD 的图标。
const APP_ICON: &[u8] = include_bytes!("../assets/wd-ui-icon.png");
const TILE_WIDTH: f32 = 230.0;
const TILE_HEIGHT: f32 = 58.0;
const TILE_GAP: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Exit,
}

pub fn run(backend: Backend) -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1120.0, 760.0])
        .with_min_inner_size([920.0, 620.0]);
    if let Ok(image) = image::load_from_memory(APP_ICON) {
        let image = image.into_rgba8();
        let (width, height) = image.dimensions();
        viewport = viewport.with_icon(egui::IconData {
            rgba: image.into_raw(),
            width,
            height,
        });
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "WD",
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

/// 可点击的出口卡片：国旗、名称、说明和单选圈。
fn tile(
    ui: &mut egui::Ui,
    width: f32,
    enabled: bool,
    code: Option<&str>,
    title: &str,
    detail: &str,
    selected: bool,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, TILE_HEIGHT), Sense::click());
    if !ui.is_rect_visible(rect) {
        return false;
    }
    let hovered = enabled && response.hovered();
    ui.painter().rect(
        rect,
        CornerRadius::same(12),
        if selected { SOFT } else { Color32::WHITE },
        Stroke::new(1.0_f32, if selected || hovered { EMBER } else { HAIRLINE }),
        StrokeKind::Inside,
    );
    let mut left = rect.left() + 14.0;
    if let Some(code) = code {
        let area = Rect::from_min_size(Pos2::new(left, rect.center().y - 10.0), Vec2::new(30.0, 20.0));
        match flag(code) {
            Some(bytes) => {
                egui::Image::from_bytes(format!("bytes://flag-{code}.png"), bytes).paint_at(ui, area);
            }
            None => {
                ui.painter().text(
                    area.center(),
                    Align2::CENTER_CENTER,
                    code,
                    FontId::proportional(13.0),
                    MUTED,
                );
            }
        }
        left += 42.0;
    }
    let text = ui.painter().with_clip_rect(Rect::from_min_max(
        rect.min,
        Pos2::new(rect.right() - 36.0, rect.bottom()),
    ));
    text.text(
        Pos2::new(left, rect.center().y - 10.0),
        Align2::LEFT_CENTER,
        title,
        FontId::new(15.0, bold()),
        INK,
    );
    text.text(
        Pos2::new(left, rect.center().y + 11.0),
        Align2::LEFT_CENTER,
        detail,
        FontId::proportional(12.0),
        MUTED,
    );
    let center = Pos2::new(rect.right() - 22.0, rect.center().y);
    let color = if selected { EMBER } else { TRACK };
    ui.painter()
        .circle_stroke(center, 8.0, Stroke::new(2.0_f32, color));
    if selected {
        ui.painter().circle_filled(center, 4.5, EMBER);
    }
    enabled
        && response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
}

/// 按窗口宽度分列排卡片，铺满整行。
fn grid<T>(ui: &mut egui::Ui, items: &[T], mut item: impl FnMut(&mut egui::Ui, f32, &T)) {
    let available = ui.available_width();
    let columns = (((available + TILE_GAP) / (TILE_WIDTH + TILE_GAP)) as usize).max(1);
    let width = (available - TILE_GAP * (columns - 1) as f32) / columns as f32;
    for line in items.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = TILE_GAP;
            for value in line {
                item(ui, width, value);
            }
        });
        ui.add_space(TILE_GAP - ui.spacing().item_spacing.y);
    }
}

fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(heading(text, 15.0));
    ui.add_space(2.0);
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

/// 按比例混合两种不透明颜色。
fn mix(from: Color32, to: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    Color32::from_rgb(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
    )
}

fn arc(center: Pos2, radius: f32, start: f32, sweep: f32) -> Vec<Pos2> {
    (0..=96_u8)
        .map(|step| center + Vec2::angled(start + sweep * f32::from(step) / 96.0) * radius)
        .collect()
}

/// 画刻度圆环和中间的电源按钮，返回按钮是否被点击。
/// 画法对应原版 connection_ring.dart。
#[allow(clippy::too_many_arguments)]
fn connection_ring(
    ui: &mut egui::Ui,
    size: f32,
    ring: Ring,
    accent: Color32,
    action: &str,
    enabled: bool,
    busy: bool,
) -> bool {
    use std::f32::consts::{FRAC_PI_2, TAU};
    const TAIL: f32 = 0.24;
    const FAULT_GAP: f32 = 0.22;

    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let center = rect.center();
    let outer = size / 2.0 - 1.0;
    let radius = outer - 17.0;
    let knob = size * 0.235;
    let engaged = ring == Ring::Steady;
    let button = Rect::from_center_size(center, Vec2::splat(knob * 2.0));
    let response = ui.interact(button, ui.id().with("power"), Sense::click());
    let hovered = enabled && response.hovered() && ui.rect_contains_pointer(button);
    // 扫描一圈 1.6 秒。
    let head = (ui.input(|input| input.time) / 1.6).fract() as f32;
    let painter = ui.painter();

    match ring {
        Ring::Idle => {
            painter.circle_stroke(center, radius, Stroke::new(2.0_f32, TRACK));
        }
        Ring::Scan => {
            painter.circle_stroke(center, radius, Stroke::new(2.0_f32, TRACK));
            // 渐隐的尾巴跟着亮点转。
            let start = -FRAC_PI_2 + (head - TAIL) * TAU;
            let step = TAIL * TAU / 40.0;
            for part in 0..40_u8 {
                let from = start + step * f32::from(part);
                painter.line_segment(
                    [
                        center + Vec2::angled(from) * radius,
                        center + Vec2::angled(from + step) * radius,
                    ],
                    Stroke::new(2.8_f32, mix(TRACK, accent, f32::from(part + 1) / 40.0)),
                );
            }
        }
        Ring::Steady => {
            painter.circle_stroke(
                center,
                radius,
                Stroke::new(14.0_f32, accent.gamma_multiply(0.05)),
            );
            painter.circle_stroke(
                center,
                radius,
                Stroke::new(8.0_f32, accent.gamma_multiply(0.09)),
            );
            painter.circle_stroke(center, radius, Stroke::new(2.8_f32, accent));
        }
        Ring::Fault => {
            painter.add(Shape::line(
                arc(center, radius, -FRAC_PI_2 + FAULT_GAP, TAU - 2.0 * FAULT_GAP),
                Stroke::new(2.8_f32, accent),
            ));
        }
    }

    for tick in 0..60_u8 {
        let fraction = f32::from(tick) / 60.0;
        let angle = fraction * TAU;
        let length = if tick % 5 == 0 { 10.0 } else { 5.5 };
        let intensity = match ring {
            Ring::Idle => 0.0,
            Ring::Scan => {
                let behind = (head - fraction).rem_euclid(1.0);
                if behind < TAIL { 1.0 - behind / TAIL } else { 0.0 }
            }
            Ring::Steady => 0.8,
            Ring::Fault => {
                if angle < FAULT_GAP || angle > TAU - FAULT_GAP {
                    0.0
                } else {
                    0.7
                }
            }
        };
        let direction = Vec2::angled(angle - FRAC_PI_2);
        painter.line_segment(
            [
                center + direction * (outer - length),
                center + direction * outer,
            ],
            Stroke::new(1.5_f32, mix(TRACK, accent, intensity)),
        );
    }

    let (fill, text) = if !enabled {
        (QUIET, MUTED)
    } else if engaged {
        (QUIET, INK)
    } else {
        (EMBER, Color32::WHITE)
    };
    painter.circle_filled(center, knob, fill);
    if engaged {
        painter.circle_stroke(center, knob, Stroke::new(1.0_f32, TRACK));
    }
    if hovered {
        painter.circle_stroke(center, knob + 4.0, Stroke::new(2.0_f32, EMBER));
    }
    let icon_center = center - Vec2::new(0.0, 11.0);
    let stroke = Stroke::new(2.4_f32, text);
    if busy {
        // 处理中时图标换成转圈。
        let time = ui.input(|input| input.time) as f32;
        painter.add(Shape::line(
            arc(icon_center, 10.0, time * 5.0, TAU * 0.72),
            stroke,
        ));
    } else {
        // 电源图标：上方留口的圆弧加一条竖线。
        painter.add(Shape::line(
            arc(icon_center, 10.0, -FRAC_PI_2 + 0.65, 4.98),
            stroke,
        ));
        painter.line_segment(
            [
                icon_center - Vec2::new(0.0, 13.0),
                icon_center - Vec2::new(0.0, 2.0),
            ],
            stroke,
        );
    }
    painter.text(
        center + Vec2::new(0.0, 17.0),
        Align2::CENTER_CENTER,
        action,
        FontId::new(15.0, bold()),
        text,
    );
    if busy || ring == Ring::Scan {
        ui.ctx().request_repaint();
    }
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

/// 首页状态下面的出口行。
struct ExitLine {
    code: Option<String>,
    text: String,
    detail: Option<String>,
}

/// 显示规则对应原版 home_exit_location.dart。
fn exit_line(state: &State, choice: Option<&Choice>, pending: bool) -> ExitLine {
    let region = state.snapshot.region.as_ref();
    let searching = region.filter(|region| region.searching);
    let phase = state.snapshot.phase();
    let building = pending
        || searching.is_some()
        || matches!(
            phase,
            ConnectionPhase::Preparing
                | ConnectionPhase::ConnectingHttp3
                | ConnectionPhase::ConnectingHttp2
                | ConnectionPhase::Reconnecting
        );
    let connected = matches!(phase, ConnectionPhase::Connected | ConnectionPhase::Degraded);
    let mut line = ExitLine {
        code: None,
        text: choice_text(choice),
        detail: None,
    };
    match choice {
        Some(Choice::Region(saved)) => {
            let target = searching
                .map(|region| region.target_country.as_str())
                .filter(|code| !code.is_empty())
                .unwrap_or(saved);
            if building {
                line.code = Some(target.to_owned());
                line.text = format!("正在寻找{}出口", label(target));
                line.detail = searching.and_then(|region| {
                    progress(region.attempts, region.max_attempts, region.deadline_unix_ms)
                });
            } else {
                let code = region
                    .map(|region| region.verified_country.as_str())
                    .filter(|code| connected && !code.is_empty())
                    .unwrap_or(saved);
                line.code = Some(code.to_owned());
                line.text = format!("WARP · {}", label(code));
            }
        }
        Some(Choice::ChainCountry(code)) => line.code = Some(code.clone()),
        Some(Choice::ChainNode { id, .. }) => {
            line.code = state
                .servers
                .iter()
                .find(|server| server.id == *id)
                .map(|server| server.country_code.clone());
        }
        None | Some(Choice::Default) => {
            // 默认出口连上后，显示实测到的国家。
            let measured = state
                .snapshot
                .exit
                .as_ref()
                .and_then(|exit| exit.ipv4_location.as_ref().or(exit.ipv6_location.as_ref()))
                .map(|location| location.country_code.as_str())
                .filter(|code| connected && !code.is_empty());
            if let Some(code) = measured {
                line.code = Some(code.to_owned());
                line.text = format!("WARP · {}", label(code));
            }
        }
    }
    line
}

/// “第 2/5 个节点 · 剩余 1:57”
fn progress(attempts: u32, max: u32, deadline_unix_ms: u64) -> Option<String> {
    let mut parts = Vec::new();
    if max > 0 {
        parts.push(format!("第 {}/{max} 个节点", attempts.clamp(1, max)));
    }
    if deadline_unix_ms > 0 {
        let deadline = UNIX_EPOCH + Duration::from_millis(deadline_unix_ms);
        let left = deadline
            .duration_since(SystemTime::now())
            .map_or(0, |left| left.as_secs());
        parts.push(format!("剩余 {}:{:02}", left / 60, left % 60));
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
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
        ui.scope(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            widgets.inactive.bg_stroke = Stroke::new(1.0_f32, TRACK);
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("搜索国家/地区")
                    .margin(Margin::symmetric(12, 10))
                    .desired_width(f32::INFINITY),
            );
        });
    }

    fn matches(&self, code: &str) -> bool {
        let query = self.search.trim().to_lowercase();
        query.is_empty()
            || code.to_lowercase().contains(&query)
            || label(code).to_lowercase().contains(&query)
    }

    fn refresh_button(&mut self, ui: &mut egui::Ui, state: &State) {
        let working = !matches!(state.refresh_stage.as_str(), "" | "idle" | "complete")
            && !state.refresh_stage.eq_ignore_ascii_case("failed");
        if working {
            ui.spinner();
            ui.label(muted("正在更新节点"));
        } else if ui.button("刷新节点").clicked() {
            self.backend.refresh_directory();
        }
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
        let counts = self.ranked(state, |c| c.verified_count);
        let selected = |code: &str| matches!(saved, Some(Choice::Region(c)) if c == code);
        let mut list = |ui: &mut egui::Ui, items: &[(String, u32)]| {
            grid(ui, items, |ui, width, (code, n)| {
                let detail = format!("{n} 个 IP");
                if tile(ui, width, enabled, Some(code.as_str()), &label(code), &detail, selected(code)) {
                    picked = Some(Choice::Region(code.clone()));
                }
            });
        };
        let mut default_picked = false;
        if self.search.is_empty() {
            let width = ui.available_width();
            default_picked = tile(
                ui,
                width,
                enabled,
                None,
                "默认",
                "WARP 按你的网络位置分配出口，不使用辅助节点。",
                saved == Some(&Choice::Default),
            );
            let recent: Vec<(String, u32)> = self
                .recent
                .iter()
                .filter_map(|code| counts.iter().find(|(c, _)| c == code).cloned())
                .collect();
            if !recent.is_empty() {
                section(ui, "最近使用");
                list(ui, &recent);
            }
        }
        if !counts.is_empty() {
            section(ui, "国家和地区");
            list(ui, &counts);
        } else {
            ui.label(muted("暂无可用节点。节点要先通过隧道测试才会计数。"));
        }
        if default_picked {
            picked = Some(Choice::Default);
        }
        self.failures(ui, state);
        ui.add_space(6.0);
        if ui.button(if self.explain { "收起说明" } else { "工作原理" }).clicked() {
            self.explain = !self.explain;
        }
        if self.explain {
            ui.label(muted("1. 经辅助节点建立 WARP 连接，Cloudflare 分配该国出口。\n2. 同一条连接迁回你的网络，直连官方端点。\n3. 断开辅助节点，核对出口国家，不符则换节点重连。"));
        }
        picked
    }

    fn chain_rows(&mut self, ui: &mut egui::Ui, state: &State, saved: Option<&Choice>) -> Option<Choice> {
        let enabled = state.busy.is_none() && state.profile.is_some();
        let mut picked = None;
        if ui.button(if self.manage { "按国家选择" } else { "指定节点" }).clicked() {
            self.manage = !self.manage;
        }
        if self.manage {
            let query = self.search.trim();
            let servers: Vec<_> = state
                .servers
                .iter()
                .filter(|s| s.unsupported_reason.is_empty())
                .filter(|s| self.matches(&s.country_code) || s.ip.contains(query))
                .collect();
            section(ui, "节点");
            grid(ui, &servers, |ui, width, server| {
                let selected = matches!(saved, Some(Choice::ChainNode { id, .. }) if *id == server.id);
                let detail = match server.ping_ms {
                    Some(ms) => format!("{} · {ms} ms", server.ip),
                    None => server.ip.clone(),
                };
                let code = server.country_code.as_str();
                if tile(ui, width, enabled, Some(code), &label(code), &detail, selected) {
                    picked = Some(Choice::ChainNode {
                        id: server.id.clone(),
                        sha256: server.config_sha256.clone(),
                    });
                }
            });
        } else {
            let counts = self.ranked(state, |c| c.server_count);
            section(ui, "国家和地区");
            grid(ui, &counts, |ui, width, (code, n)| {
                let selected = matches!(saved, Some(Choice::ChainCountry(c)) if c == code);
                let detail = format!("{n} 个 IP");
                if tile(ui, width, enabled, Some(code.as_str()), &label(code), &detail, selected) {
                    picked = Some(Choice::ChainCountry(code.clone()));
                }
            });
        }
        if state.countries.is_empty() {
            ui.label(muted("还没有节点列表，点“刷新节点”。"));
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
            egui::Image::from_bytes("bytes://wd-icon.png", APP_ICON).paint_at(ui, rect);
            ui.add_space(8.0);
            ui.label(heading("WD", 18.0));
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
        // 文案、颜色和圆环对应原版 connection_presentation.dart。
        let (mut status, mut color, mut ring) = match phase {
            ConnectionPhase::Unspecified | ConnectionPhase::Disconnected => {
                ("未连接", TRACK, Ring::Idle)
            }
            ConnectionPhase::Preparing => ("正在准备安全隧道…", EMBER, Ring::Scan),
            ConnectionPhase::ConnectingHttp3 | ConnectionPhase::ConnectingHttp2 => {
                ("正在连接…", EMBER, Ring::Scan)
            }
            ConnectionPhase::Connected => ("已连接", SUCCESS, Ring::Steady),
            ConnectionPhase::Degraded => ("已连接，部分网络受限", CAUTION, Ring::Steady),
            ConnectionPhase::Reconnecting => ("正在重新连接…", CAUTION, Ring::Scan),
            ConnectionPhase::Disconnecting => ("正在断开…", MUTED, Ring::Scan),
            ConnectionPhase::Error => ("连接错误", DANGER, Ring::Fault),
        };
        // 刚点了连接、内核还没报告进度时，也按连接中显示。
        let pending = state.busy == Some("正在连接")
            && matches!(ring, Ring::Idle | Ring::Fault);
        if pending {
            (status, color, ring) = ("正在连接…", EMBER, Ring::Scan);
        } else if state.busy.is_some() && ring == Ring::Idle {
            ring = Ring::Scan;
        }
        let registering = state.profile.is_some() && !state.identity_ready;
        let disconnecting = !registering && (is_active(state) || pending);
        let (action, enabled) = if state.profile.is_none() {
            ("读取中", false)
        } else if registering {
            ("注册", self.accepted && state.busy.is_none())
        } else if phase == ConnectionPhase::Disconnecting {
            ("正在断开…", false)
        } else if pending || (ring == Ring::Scan && disconnecting) {
            ("取消", true)
        } else if disconnecting {
            ("断开", true)
        } else if phase == ConnectionPhase::Error {
            ("重试", state.busy.is_none())
        } else {
            ("连接", state.busy.is_none())
        };
        let choice = state.profile.as_ref().map(current_choice);
        // 忙碌但还没有阶段时灯是灰色的，扫描圆环改用主题色。
        let ring_color = if ring == Ring::Scan && color == TRACK {
            EMBER
        } else {
            color
        };

        ui.horizontal(|ui| {
            ui.set_min_height(264.0);
            let busy = state.busy.is_some();
            if connection_ring(ui, 248.0, ring, ring_color, action, enabled, busy) {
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
                ui.add_space(32.0);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                    ui.painter()
                        .circle_filled(rect.center(), 8.0, color.gamma_multiply(0.18));
                    ui.painter().circle_filled(rect.center(), 5.0, color);
                    ui.label(heading(status, 24.0));
                });
                ui.add_space(4.0);
                let line = exit_line(state, choice.as_ref(), pending);
                let clicked = ui
                    .horizontal(|ui| {
                        if let Some((code, bytes)) =
                            line.code.as_deref().and_then(|c| Some((c, flag(c)?)))
                        {
                            let (area, _) =
                                ui.allocate_exact_size(Vec2::new(24.0, 16.0), Sense::hover());
                            egui::Image::from_bytes(format!("bytes://flag-{code}.png"), bytes)
                                .paint_at(ui, area);
                        }
                        let text = RichText::new(format!("{}  ›", line.text)).size(14.0);
                        ui.add(egui::Button::new(text).frame(false)).clicked()
                    })
                    .inner;
                if clicked {
                    self.page = Page::Exit;
                }
                if let Some(detail) = line.detail {
                    ui.label(muted(detail));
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
                    .filter(|_| {
                        matches!(
                            phase,
                            ConnectionPhase::Connected
                                | ConnectionPhase::Degraded
                                | ConnectionPhase::Reconnecting
                        )
                    })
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
                // 连接本身由上面的状态表示，这里只提示其他操作。
                if let Some(busy) = state.busy.filter(|busy| *busy != "正在连接") {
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
        // 两组读数画在固定位置，避免文字互相重叠。
        let (header, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
        let painter = ui.painter();
        painter.text(
            Pos2::new(header.left(), header.center().y),
            Align2::LEFT_CENTER,
            "实时流量",
            FontId::new(16.0, bold()),
            INK,
        );
        for (offset, title, color, value) in [
            (240.0, "↓ 下载", INBOUND, latest.map(|l| l.0)),
            (116.0, "↑ 上传", OUTBOUND, latest.map(|l| l.1)),
        ] {
            let left = header.right() - offset;
            painter.text(
                Pos2::new(left, header.top() + 9.0),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(13.0),
                color,
            );
            painter.text(
                Pos2::new(left, header.top() + 32.0),
                Align2::LEFT_CENTER,
                value.map_or("—".to_owned(), rate),
                FontId::new(16.0, bold()),
                INK,
            );
        }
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
        let size = Vec2::new(ui.available_width(), ui.available_height());
        let choice = state.profile.as_ref().map(current_choice);
        card(ui, size, |ui| {
            ui.set_max_height(size.y - 42.0);
            ui.horizontal(|ui| {
                ui.label(heading("出口", 20.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    self.refresh_button(ui, state);
                });
            });
            ui.add_space(8.0);
            let saved_chain = matches!(
                choice,
                Some(Choice::ChainCountry(_) | Choice::ChainNode { .. })
            );
            let chain = self.chain.unwrap_or(saved_chain);
            let connected = is_active(state);
            ui.horizontal(|ui| {
                for (value, text) in [(false, "WARP"), (true, "链式代理")] {
                    let button = egui::Button::new(
                        heading(text, 14.0).color(if chain == value { EMBER } else { MUTED }),
                    )
                    .fill(if chain == value { SOFT_STRONG } else { Color32::WHITE })
                    .stroke(Stroke::new(1.0_f32, HAIRLINE))
                    .corner_radius(CornerRadius::same(10));
                    if ui.add_sized(Vec2::new(140.0, 38.0), button).clicked() {
                        self.chain = Some(value);
                        self.search.clear();
                    }
                }
                ui.add_space(8.0);
                ui.label(muted(if connected {
                    "选择后立即重新连接。"
                } else {
                    "选择后立即保存，连接时使用。"
                }));
            });
            ui.label(muted(if chain {
                "经 WARP 连接志愿者节点作为最终出口。节点运营者能看到你访问的地址和未加密内容。"
            } else {
                "直连 Cloudflare WARP，出口位于所选国家。辅助节点仅用于建立连接，随后断开，不转发你的流量。"
            }));
            self.search_box(ui);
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
