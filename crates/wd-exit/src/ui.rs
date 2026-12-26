//! 界面布局按原版 exit_picker.dart：WARP | 链式代理、默认卡片、
//! 国家列表、搜索、最近使用、更多选项。

use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Layout, Margin,
    RichText, Sense, Stroke, StrokeKind, Vec2,
};

use crate::{
    backend::{Backend, Choice, State, current_choice},
    countries::label,
};
use wd_ipc::v1::ConnectionPhase;

include!(concat!(env!("OUT_DIR"), "/flags.rs"));

const EMBER: Color32 = Color32::from_rgb(0xC2, 0x50, 0x0C);
const INK: Color32 = Color32::from_rgb(0x1C, 0x1B, 0x18);
const MUTED: Color32 = Color32::from_rgb(0x5E, 0x5B, 0x54);
const HAIRLINE: Color32 = Color32::from_rgb(0xE4, 0xE1, 0xDA);
const SOFT: Color32 = Color32::from_rgb(0xFC, 0xF3, 0xEE);
const SOFT_STRONG: Color32 = Color32::from_rgb(0xF6, 0xE9, 0xDF);

pub fn run(backend: Backend) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([540.0, 760.0])
            .with_min_inner_size([420.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "出口",
        options,
        Box::new(|cc| {
            setup(&cc.egui_ctx);
            Ok(Box::new(App {
                backend,
                chain: None,
                search: String::new(),
                explain: false,
                manage: false,
                recent: Vec::new(),
                accepted: false,
            }))
        }),
    )
}

/// egui 自带字体没有汉字，借用系统字体。
fn setup(ctx: &egui::Context) {
    egui_extras::install_image_loaders(ctx);
    let candidates = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\simhei.ttf",
        "/System/Library/Fonts/PingFang.ttc",
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "/System/Library/Fonts/STHeiti Light.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    ];
    if let Some(bytes) = candidates.iter().find_map(|path| std::fs::read(path).ok()) {
        let mut fonts = FontDefinitions::default();
        fonts
            .font_data
            .insert("cjk".into(), FontData::from_owned(bytes).into());
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push("cjk".into());
        }
        ctx.set_fonts(fonts);
    }
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = Color32::WHITE;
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
    /// None 表示跟随已保存的选择。
    chain: Option<bool>,
    search: String,
    explain: bool,
    manage: bool,
    recent: Vec<String>,
    accepted: bool,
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
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
        let state = self.backend.state();
        let choice = state.profile.as_ref().map(current_choice);
        let panel = egui::Frame::new()
            .fill(Color32::WHITE)
            .inner_margin(Margin::same(20));
        egui::TopBottomPanel::bottom("connection")
            .frame(panel)
            .show(ctx, |ui| self.connection(ui, &state));
        egui::CentralPanel::default().frame(panel).show(ctx, |ui| {
            ui.label(RichText::new("出口").size(20.0).strong());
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
                    let button = egui::Button::new(RichText::new(text).strong().color(EMBER))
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
            let connected = is_active(&state);
            ui.label(muted(if connected {
                "选择后立即重新连接。"
            } else {
                "选择后立即保存，连接时使用。"
            }));
            egui::ScrollArea::vertical()
                .id_salt(chain)
                .auto_shrink(false)
                .show(ui, |ui| {
                    let picked = if chain {
                        self.chain_rows(ui, &state, choice.as_ref())
                    } else {
                        self.warp_rows(ui, &state, choice.as_ref())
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

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.backend.shutdown();
    }
}

fn is_active(state: &State) -> bool {
    !matches!(
        state.snapshot.phase(),
        ConnectionPhase::Unspecified | ConnectionPhase::Disconnected | ConnectionPhase::Error
    )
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
        for failure in state.refresh_failures.iter().take(3) {
            ui.label(muted(failure.clone()));
        }
    }

    fn connection(&mut self, ui: &mut egui::Ui, state: &State) {
        let phase = state.snapshot.phase();
        let text = match phase {
            ConnectionPhase::Unspecified | ConnectionPhase::Disconnected => "未连接",
            ConnectionPhase::Preparing => "准备中",
            ConnectionPhase::ConnectingHttp3 | ConnectionPhase::ConnectingHttp2 => "连接中",
            ConnectionPhase::Connected => "已连接",
            ConnectionPhase::Degraded => "已连接（不稳定）",
            ConnectionPhase::Reconnecting => "重连中",
            ConnectionPhase::Disconnecting => "断开中",
            ConnectionPhase::Error => "连接失败",
        };
        ui.label(RichText::new(text).strong());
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
        if let Some(exit) = &state.snapshot.exit
            && !exit.ipv4.is_empty()
        {
            ui.label(muted(format!("出口 IP：{}", exit.ipv4)));
        }
        if !state.snapshot.active_listeners.is_empty() {
            ui.label(muted(format!(
                "本地代理：{}",
                state.snapshot.active_listeners.join("  ")
            )));
        }
        if let Some(busy) = state.busy {
            ui.label(muted(busy));
        }
        let error = state
            .error
            .clone()
            .or_else(|| state.snapshot.error.as_ref().map(|e| format!("{}（{}）", e.message, e.code)));
        if let Some(error) = error {
            ui.label(RichText::new(error).size(13.0).color(Color32::from_rgb(0xB3, 0x26, 0x1E)));
        }
        let button = |text: &str| {
            egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
                .fill(EMBER)
                .corner_radius(CornerRadius::same(10))
        };
        if state.profile.is_none() {
            ui.spinner();
        } else if !state.identity_ready {
            ui.checkbox(&mut self.accepted, "我同意 Cloudflare WARP 服务条款");
            ui.hyperlink_to("查看条款", "https://www.cloudflare.com/application/terms/");
            if primary(ui, self.accepted && state.busy.is_none(), button("注册 WARP 账号")) {
                self.backend.register();
            }
        } else if is_active(state) || state.busy == Some("正在连接") {
            if primary(ui, true, button("断开")) {
                self.backend.disconnect();
            }
        } else if primary(ui, state.busy.is_none(), button("连接")) {
            self.backend.connect();
        }
    }
}

fn primary(ui: &mut egui::Ui, enabled: bool, button: egui::Button<'_>) -> bool {
    let size = Vec2::new(ui.available_width(), 42.0);
    ui.add_enabled_ui(enabled, |ui| ui.add_sized(size, button))
        .inner
        .clicked()
}
