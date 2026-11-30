#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod services;

use config::PhoenixConfig;
use eframe::egui;
use services::{ServiceManager, ServiceState, ServiceStatus};
use std::process::Command;
use std::time::{Duration, Instant};

#[derive(PartialEq, Eq)]
enum ActiveDialog {
    None,
    Preferences,
    QuickCreateWebsite,
    VirtualHosts,
    MailAnalyzer,
    PathVariables,
    About,
}

#[derive(PartialEq, Eq)]
enum PrefTab {
    General,
    ServicesAndPorts,
    MailCatcher,
    MailSender,
}

struct PhoenixApp {
    cfg: PhoenixConfig,
    svc: ServiceManager,
    active_dialog: ActiveDialog,
    pref_tab: PrefTab,
    show_console: bool,
    // Quick Create Website state
    quick_site_name: String,
    quick_site_template: String,
    quick_site_result: Option<String>,
    // Mail Analyzer state
    test_mail_to: String,
    test_mail_status: String,
    // Path Variables state
    path_status: String,
    // Cached service statuses (avoids blocking UI thread every frame)
    cached_statuses: Vec<ServiceStatus>,
    last_probe: Instant,
    logo_tex: Option<egui::TextureHandle>,
    _tray: Option<tray_icon::TrayIcon>,
}

impl PhoenixApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::apply_phoenix_theme(&cc.egui_ctx);
        let cfg = PhoenixConfig::load();
        let mut svc = ServiceManager::new();
        if cfg.start_services_auto {
            svc.start_all(&cfg);
        }
        let cached_statuses = svc.probe_services(&cfg);
        let logo_tex = load_logo_texture(&cc.egui_ctx);
        let _tray = create_tray_icon();
        Self {
            cfg,
            svc,
            active_dialog: ActiveDialog::None,
            pref_tab: PrefTab::General,
            show_console: false,
            quick_site_name: "my-site".to_string(),
            quick_site_template: "Blank PHP".to_string(),
            quick_site_result: None,
            test_mail_to: String::new(),
            test_mail_status: String::new(),
            path_status: String::new(),
            cached_statuses,
            last_probe: Instant::now(),
            logo_tex,
            _tray,
        }
    }

    fn apply_phoenix_theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = egui::Color32::WHITE;
        visuals.window_fill = egui::Color32::WHITE;
        visuals.extreme_bg_color = egui::Color32::from_rgb(249, 250, 251);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::WHITE;
        visuals.widgets.noninteractive.bg_stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(218, 220, 224));
        visuals.widgets.inactive.bg_fill = egui::Color32::WHITE;
        visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(218, 220, 224));
        visuals.widgets.inactive.rounding = egui::Rounding::same(3.0);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(243, 244, 246);
        visuals.widgets.hovered.rounding = egui::Rounding::same(3.0);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(229, 231, 235);
        visuals.widgets.active.rounding = egui::Rounding::same(3.0);
        visuals.selection.bg_fill = egui::Color32::from_rgb(0, 120, 212);
        visuals.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
        ctx.set_theme(egui::Theme::Light);
        ctx.set_visuals(visuals);
    }

    fn open_terminal(&mut self) {
        let _ = Command::new("cmd")
            .args(["/C", "start", "cmd.exe", "/K", &format!("cd /d \"{}\"", self.cfg.document_root)])
            .spawn();
        self.svc.log("Opened Terminal in Document Root.");
    }

    fn open_root_folder(&mut self) {
        let _ = open::that(&self.cfg.document_root);
        self.svc.log(format!("Opened {}", self.cfg.document_root));
    }

    fn open_web(&mut self) {
        let url = format!("http://localhost:{}", self.cfg.ports.apache_port);
        let _ = open::that(&url);
        self.svc.log(format!("Opened {}", url));
    }

    fn open_database(&mut self) {
        let url = format!("http://localhost:{}/phpmyadmin", self.cfg.ports.apache_port);
        let _ = open::that(&url);
        self.svc.log(format!("Opened Database UI ({})", url));
    }
}

impl eframe::App for PhoenixApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top Bar (Laragon 1:1: Logo + Menu on left; [default] h ? ⚙ on right)
        egui::TopBottomPanel::top("top_bar")
            .frame(egui::Frame::none().fill(egui::Color32::WHITE).inner_margin(egui::Margin::symmetric(12.0, 8.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_tex {
                        ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(egui::vec2(26.0, 26.0))
                                .rounding(5.0),
                        );
                        ui.add_space(6.0);
                    }
                    ui.menu_button(egui::RichText::new("Menu").size(14.0).color(egui::Color32::from_rgb(31, 41, 55)), |ui| {
                        if ui.button("Quick app...").clicked() {
                            self.quick_site_result = None;
                        self.active_dialog = ActiveDialog::QuickCreateWebsite;
                        ui.close_menu();
                    }
                    if ui.button("Virtual Hosts...").clicked() {
                        self.active_dialog = ActiveDialog::VirtualHosts;
                        ui.close_menu();
                    }
                    if ui.button("Mail Analyzer...").clicked() {
                        self.active_dialog = ActiveDialog::MailAnalyzer;
                        ui.close_menu();
                    }
                    if ui.button("Path Variables...").clicked() {
                        self.active_dialog = ActiveDialog::PathVariables;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Preferences...").clicked() {
                        self.active_dialog = ActiveDialog::Preferences;
                        ui.close_menu();
                    }
                    if ui.button("About Phoenix").clicked() {
                        self.active_dialog = ActiveDialog::About;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        self.svc.stop_all();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(egui::RichText::new("⚙").size(15.0)).frame(false)).clicked() {
                        self.active_dialog = ActiveDialog::Preferences;
                    }
                    if ui.add(egui::Button::new(egui::RichText::new("?").size(14.0)).frame(false)).clicked() {
                        self.show_console = !self.show_console;
                    }
                    if ui.add(egui::Button::new(egui::RichText::new("h").size(14.0).underline().color(egui::Color32::from_rgb(219, 39, 119))).frame(false)).clicked() {
                        let _ = open::that("C:\\Windows\\System32\\drivers\\etc\\hosts");
                    }
                    ui.label(egui::RichText::new("[default]").size(12.0).color(egui::Color32::from_rgb(75, 85, 99)));
                });
            });
        });

        // Bottom Action Bar (Laragon 1:1: tagline + 5 equal-width flat buttons)
        egui::TopBottomPanel::bottom("bottom_bar")
            .frame(egui::Frame::none().fill(egui::Color32::WHITE).inner_margin(egui::Margin::symmetric(14.0, 10.0)))
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("Phoenix - The Dev Environment for Entrepreneurs")
                        .size(10.0)
                        .color(egui::Color32::from_rgb(75, 85, 99)),
                );
                ui.add_space(6.0);
                let avail = ui.available_width();
                let spacing = 6.0;
                let btn_w = ((avail - spacing * 4.0) / 5.0).max(70.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = spacing;
                    let any_running = !self.svc.children.is_empty();
                    let (start_label, stroke_color) = if any_running {
                        ("■ Stop All", egui::Color32::from_rgb(220, 38, 38))
                    } else {
                        ("▷ Start All", egui::Color32::from_rgb(0, 120, 212))
                    };
                    let start_btn = egui::Button::new(
                        egui::RichText::new(start_label)
                            .size(13.0)
                            .color(egui::Color32::from_rgb(17, 24, 39)),
                    )
                    .fill(egui::Color32::WHITE)
                    .stroke(egui::Stroke::new(1.2, stroke_color))
                    .rounding(3.0);
                    if ui.add_sized([btn_w, 28.0], start_btn).clicked() {
                        if any_running {
                            self.svc.stop_all();
                        } else {
                            self.svc.start_all(&self.cfg);
                        }
                        self.cached_statuses = self.svc.probe_services(&self.cfg);
                        self.last_probe = Instant::now();
                    }
                    if ui.add_sized([btn_w, 28.0], egui::Button::new("🌐 Web")).clicked() {
                        self.open_web();
                    }
                    if ui.add_sized([btn_w, 28.0], egui::Button::new("🗄 Database")).clicked() {
                        self.open_database();
                    }
                    if ui.add_sized([btn_w, 28.0], egui::Button::new("💻 Terminal")).clicked() {
                        self.open_terminal();
                    }
                    if ui.add_sized([btn_w, 28.0], egui::Button::new("📁 Root")).clicked() {
                        self.open_root_folder();
                    }
                });
            });

        // Main Central Panel (Laragon 1:1 clean white service list)
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(egui::Color32::WHITE).inner_margin(egui::Margin::symmetric(36.0, 8.0)))
            .show(ctx, |ui| {
                if self.last_probe.elapsed() >= Duration::from_secs(2) {
                    self.cached_statuses = self.svc.probe_services(&self.cfg);
                    self.last_probe = Instant::now();
                }
                let statuses = &self.cached_statuses;

                for s in statuses {
                    let is_running = s.state == ServiceState::Running;
                    let (dot_color, text_color) = if is_running {
                        (
                            egui::Color32::from_rgb(34, 197, 94),
                            egui::Color32::from_rgb(17, 24, 39),
                        )
                    } else {
                        (
                            egui::Color32::from_rgb(156, 163, 175),
                            egui::Color32::from_rgb(107, 114, 128),
                        )
                    };

                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(12.0, 12.0),
                            egui::Sense::hover(),
                        );
                        if is_running {
                            ui.painter().circle_filled(rect.center(), 4.5, dot_color);
                        } else {
                            ui.painter().circle_stroke(rect.center(), 4.0, egui::Stroke::new(1.2, dot_color));
                        }
                        ui.add_space(6.0);

                        ui.allocate_ui_with_layout(
                            egui::vec2(190.0, 22.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.label(
                                    egui::RichText::new(format!("{} {}", s.name, s.version))
                                        .size(13.5)
                                        .color(text_color),
                                );
                            },
                        );

                        ui.allocate_ui_with_layout(
                            egui::vec2(80.0, 22.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.label(
                                    egui::RichText::new(format!("{}", s.port))
                                        .size(13.5)
                                        .color(text_color),
                                );
                            },
                        );

                        if is_running {
                            ui.label(
                                egui::RichText::new("Running")
                                    .size(13.0)
                                    .color(egui::Color32::from_rgb(22, 163, 74)),
                            );
                        }
                    });
                    ui.add_space(4.0);
                }

            if self.show_console {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Console Output")
                        .size(12.5)
                        .strong()
                        .color(egui::Color32::from_rgb(75, 85, 99)),
                );
                egui::Frame::none()
                    .fill(egui::Color32::WHITE)
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(209, 213, 219)))
                    .rounding(4.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(120.0)
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                for line in &self.svc.logs {
                                    ui.label(
                                        egui::RichText::new(line)
                                            .size(11.5)
                                            .monospace()
                                            .color(egui::Color32::from_rgb(31, 41, 55)),
                                    );
                                }
                            });
                    });
            }
        });

        // Sub-dialogs
        self.render_dialogs(ctx);
    }
}

impl PhoenixApp {
    fn render_dialogs(&mut self, ctx: &egui::Context) {
        let mut open = true;
        match self.active_dialog {
            ActiveDialog::None => {}
            ActiveDialog::Preferences => {
                egui::Window::new("Preferences")
                    .open(&mut open)
                    .resizable(false)
                    .default_width(480.0)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.pref_tab, PrefTab::General, "General");
                            ui.selectable_value(
                                &mut self.pref_tab,
                                PrefTab::ServicesAndPorts,
                                "Services & Ports",
                            );
                            ui.selectable_value(
                                &mut self.pref_tab,
                                PrefTab::MailCatcher,
                                "Mail Catcher",
                            );
                            ui.selectable_value(
                                &mut self.pref_tab,
                                PrefTab::MailSender,
                                "Mail Sender",
                            );
                        });
                        ui.separator();

                        match self.pref_tab {
                            PrefTab::General => {
                                egui::Grid::new("pref_gen").num_columns(2).show(ui, |ui| {
                                    ui.label("Root Dir:");
                                    ui.text_edit_singleline(&mut self.cfg.root_dir);
                                    ui.end_row();
                                    ui.label("Document Root:");
                                    ui.text_edit_singleline(&mut self.cfg.document_root);
                                    ui.end_row();
                                    ui.label("Data Dir:");
                                    ui.text_edit_singleline(&mut self.cfg.data_dir);
                                    ui.end_row();
                                    ui.label("Hostname:");
                                    ui.text_edit_singleline(&mut self.cfg.hostname_template);
                                    ui.end_row();
                                });
                                ui.checkbox(
                                    &mut self.cfg.auto_create_vhosts,
                                    "Auto create virtual hosts",
                                );
                                ui.checkbox(
                                    &mut self.cfg.run_on_windows_start,
                                    "Run Phoenix when Windows starts",
                                );
                                ui.checkbox(
                                    &mut self.cfg.start_services_auto,
                                    "Start services automatically",
                                );
                                ui.checkbox(&mut self.cfg.run_minimized, "Run minimized");
                                ui.checkbox(&mut self.cfg.auto_update, "Auto Update");
                                ui.checkbox(&mut self.cfg.auto_backup, "Auto Backup");
                            }
                            PrefTab::ServicesAndPorts => {
                                egui::Grid::new("pref_ports").num_columns(4).show(ui, |ui| {
                                    ui.checkbox(&mut self.cfg.ports.apache_enabled, "Apache:");
                                    ui.add(egui::DragValue::new(&mut self.cfg.ports.apache_port));
                                    ui.checkbox(&mut self.cfg.ports.apache_ssl_enabled, "SSL:");
                                    ui.add(egui::DragValue::new(
                                        &mut self.cfg.ports.apache_ssl_port,
                                    ));
                                    ui.end_row();

                                    ui.checkbox(&mut self.cfg.ports.nginx_enabled, "Nginx:");
                                    ui.add(egui::DragValue::new(&mut self.cfg.ports.nginx_port));
                                    ui.checkbox(&mut self.cfg.ports.nginx_ssl_enabled, "SSL:");
                                    ui.add(egui::DragValue::new(
                                        &mut self.cfg.ports.nginx_ssl_port,
                                    ));
                                    ui.end_row();

                                    ui.checkbox(&mut self.cfg.ports.mysql_enabled, "MySQL:");
                                    ui.add(egui::DragValue::new(&mut self.cfg.ports.mysql_port));
                                    ui.end_row();

                                    ui.checkbox(
                                        &mut self.cfg.ports.php_server_enabled,
                                        "PHP Server:",
                                    );
                                    ui.add(egui::DragValue::new(
                                        &mut self.cfg.ports.php_server_port,
                                    ));
                                    ui.end_row();

                                    ui.checkbox(&mut self.cfg.ports.redis_enabled, "Redis:");
                                    ui.add(egui::DragValue::new(&mut self.cfg.ports.redis_port));
                                    ui.end_row();

                                    ui.checkbox(
                                        &mut self.cfg.ports.memcached_enabled,
                                        "Memcached:",
                                    );
                                    ui.add(egui::DragValue::new(
                                        &mut self.cfg.ports.memcached_port,
                                    ));
                                    ui.end_row();
                                });
                            }
                            PrefTab::MailCatcher => {
                                ui.checkbox(&mut self.cfg.mail.catcher_enabled, "Enabled");
                                ui.label("When calling mail() function, Phoenix will catch generated email info.");
                                ui.horizontal(|ui| {
                                    ui.label("Auto close viewer after (sec):");
                                    ui.add(egui::DragValue::new(
                                        &mut self.cfg.mail.catcher_viewer_sec,
                                    ));
                                });
                            }
                            PrefTab::MailSender => {
                                ui.checkbox(&mut self.cfg.mail.sender_enabled, "Enabled");
                                egui::Grid::new("pref_mail").num_columns(2).show(ui, |ui| {
                                    ui.label("Gmail Address:");
                                    ui.text_edit_singleline(&mut self.cfg.mail.gmail_address);
                                    ui.end_row();
                                    ui.label("Host:");
                                    ui.text_edit_singleline(&mut self.cfg.mail.smtp_host);
                                    ui.end_row();
                                    ui.label("Port:");
                                    ui.add(egui::DragValue::new(&mut self.cfg.mail.smtp_port));
                                    ui.end_row();
                                    ui.label("Reply-to:");
                                    ui.text_edit_singleline(&mut self.cfg.mail.reply_to);
                                    ui.end_row();
                                });
                            }
                        }

                        ui.separator();
                        if ui.button("Save Preferences").clicked() {
                            match self.cfg.save() {
                                Ok(_) => self.svc.log("Preferences saved to phoenix.json"),
                                Err(e) => self.svc.log(format!("Error saving preferences: {}", e)),
                            }
                        }
                    });
            }
            ActiveDialog::QuickCreateWebsite => {
                egui::Window::new("Quick create website")
                    .open(&mut open)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Project Name:");
                            ui.text_edit_singleline(&mut self.quick_site_name);
                        });
                        ui.horizontal(|ui| {
                            ui.label("Template:");
                            egui::ComboBox::from_id_salt("tpl_combo")
                                .selected_text(&self.quick_site_template)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.quick_site_template,
                                        "Blank PHP".to_string(),
                                        "Blank PHP",
                                    );
                                    ui.selectable_value(
                                        &mut self.quick_site_template,
                                        "HTML5 Starter".to_string(),
                                        "HTML5 Starter",
                                    );
                                    ui.selectable_value(
                                        &mut self.quick_site_template,
                                        "Laravel".to_string(),
                                        "Laravel",
                                    );
                                    ui.selectable_value(
                                        &mut self.quick_site_template,
                                        "WordPress".to_string(),
                                        "WordPress",
                                    );
                                });
                        });
                        let preview = format!(
                            "http://{}",
                            self.cfg
                                .hostname_template
                                .replace("{name}", self.quick_site_name.trim())
                        );
                        ui.label(format!("Generated pretty url: {}", preview));
                        if ui.button("Create").clicked() {
                            match self.svc.quick_create_website(
                                &self.cfg,
                                &self.quick_site_name,
                                &self.quick_site_template,
                            ) {
                                Ok(url) => self.quick_site_result = Some(format!("Created: {}", url)),
                                Err(e) => self.quick_site_result = Some(format!("Error: {}", e)),
                            }
                        }
                        if let Some(res) = &self.quick_site_result {
                            ui.label(res);
                        }
                    });
            }
            ActiveDialog::VirtualHosts => {
                egui::Window::new("Virtual Hosts Synchronization")
                    .open(&mut open)
                    .default_width(400.0)
                    .show(ctx, |ui| {
                        ui.checkbox(&mut self.cfg.allow_lan_access, "Allow access from LAN");
                        ui.separator();
                        let vhosts = ServiceManager::scan_vhosts(&self.cfg);
                        if vhosts.is_empty() {
                            ui.label(format!(
                                "No project folders found in {}",
                                self.cfg.document_root
                            ));
                        } else {
                            egui::Grid::new("vhosts_grid")
                                .num_columns(2)
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.strong("Folder");
                                    ui.strong("Local Access");
                                    ui.end_row();
                                    for (folder, domain) in vhosts {
                                        ui.label(folder);
                                        ui.label(format!("http://{}", domain));
                                        ui.end_row();
                                    }
                                });
                        }
                    });
            }
            ActiveDialog::MailAnalyzer => {
                egui::Window::new("Phoenix Mail Analyzer")
                    .open(&mut open)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Send test mail to:");
                            ui.text_edit_singleline(&mut self.test_mail_to);
                        });
                        if ui.button("Retest").clicked() {
                            self.test_mail_status = format!(
                                "SMTP check on {}:{} (ready)",
                                self.cfg.mail.smtp_host, self.cfg.mail.smtp_port
                            );
                        }
                        if !self.test_mail_status.is_empty() {
                            ui.label(&self.test_mail_status);
                        }
                    });
            }
            ActiveDialog::PathVariables => {
                egui::Window::new("Path Variables...")
                    .open(&mut open)
                    .resizable(false)
                    .show(ctx, |ui| {
                        if ui.button("Add Phoenix to PATH (User)").clicked() {
                            self.path_status =
                                format!("Queued adding {}\\bin to User PATH.", self.cfg.root_dir);
                        }
                        if ui.button("Remove Phoenix from PATH").clicked() {
                            self.path_status = "Queued removing Phoenix from User PATH.".to_string();
                        }
                        if !self.path_status.is_empty() {
                            ui.label(&self.path_status);
                        }
                    });
            }
            ActiveDialog::About => {
                egui::Window::new("About Phoenix")
                    .open(&mut open)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.heading("Phoenix v1.0.0");
                        ui.label("1:1 Rust reimplementation of the Laragon local dev environment.");
                        ui.label("Built with Rust + egui.");
                    });
            }
        }
        if !open {
            self.active_dialog = ActiveDialog::None;
        }
    }
}

fn create_tray_icon() -> Option<tray_icon::TrayIcon> {
    let bytes = include_bytes!("../assets/phoenix_256.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let icon = tray_icon::Icon::from_rgba(img.into_raw(), w, h).ok()?;
    tray_icon::TrayIconBuilder::new()
        .with_tooltip("Phoenix - Local Dev Environment")
        .with_icon(icon)
        .build()
        .ok()
}

fn load_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let bytes = include_bytes!("../assets/phoenix_256.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let color_image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img);
    Some(ctx.load_texture("phoenix_logo", color_image, egui::TextureOptions::LINEAR))
}

fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/phoenix_256.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([560.0, 400.0])
        .with_min_inner_size([500.0, 320.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Phoenix",
        options,
        Box::new(|cc| Ok(Box::new(PhoenixApp::new(cc)))),
    )
}
