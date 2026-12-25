#![windows_subsystem = "windows"]

mod registry;
mod software;
mod system;

use eframe::egui;
use std::env;
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Clone)]
struct SetupConfig {
    apply_registry: bool,
    apply_power_wallpaper: bool,
    install_choco_apps: bool,
    install_office: bool,
    run_windows_update: bool,
}

struct SharedState {
    logs: Vec<String>,
    progress: f32,
    running: bool,
    finished: bool,
}

struct SetupApp {
    config: SetupConfig,
    state: Arc<Mutex<SharedState>>,
    auto_started: bool,
    is_update_loop: bool,
}

impl SetupApp {
    fn new(is_update_loop: bool) -> Self {
        let state = Arc::new(Mutex::new(SharedState {
            logs: vec!["Pronto per configurare Windows 11.".into()],
            progress: 0.0,
            running: false,
            finished: false,
        }));

        Self {
            config: SetupConfig {
                apply_registry: true,
                apply_power_wallpaper: true,
                install_choco_apps: true,
                install_office: true,
                run_windows_update: true,
            },
            state,
            auto_started: false,
            is_update_loop,
        }
    }

    fn start_worker(&self, ctx: egui::Context) {
        let state = Arc::clone(&self.state);
        let config = self.config.clone();
        let is_update_loop = self.is_update_loop;

        {
            let mut st = state.lock().unwrap();
            st.running = true;
            st.logs.clear();
        }

        thread::spawn(move || {
            let log = |msg: String| {
                let mut st = state.lock().unwrap();
                st.logs.push(msg);
                ctx.request_repaint();
            };

            let set_progress = |val: f32| {
                let mut st = state.lock().unwrap();
                st.progress = val;
                ctx.request_repaint();
            };

            if !is_update_loop {
                log("=== AVVIO CONFIGURAZIONE INIZIALE ===".into());

                if config.apply_registry {
                    log("[1/5] Applicazione modifiche al Registro di Sistema...".into());
                    match registry::apply_all_tweaks() {
                        Ok(_) => log("[OK] Registro aggiornato.".into()),
                        Err(e) => log(format!("[ERRORE] Registro: {}", e)),
                    }
                }
                set_progress(0.15);

                if config.apply_power_wallpaper {
                    log("[2/5] Configurazione risparmio energetico, boot e sfondi...".into());
                    let _ = system::configure_power_and_boot();
                    match system::set_wallpaper_and_lockscreen() {
                        Ok(_) => log("[OK] Sfondo e alimentazione configurati.".into()),
                        Err(e) => log(format!("[ERRORE] Sistema: {}", e)),
                    }
                }
                set_progress(0.30);

                if config.install_choco_apps {
                    log("[3/5] Installazione Chocolatey e programmi...".into());
                    if let Err(e) = software::install_chocolatey(&log) {
                        log(format!("[ERRORE] Chocolatey: {}", e));
                    } else {
                        log("[OK] Tutti i pacchetti installati.".into());
                    }
                }
                set_progress(0.65);

                if config.install_office {
                    log("[4/5] Installazione Office 2024...".into());
                    if let Err(e) = software::install_office_2024(&log) {
                        log(format!("[ERRORE] Office 2024: {}", e));
                    } else {
                        log("[OK] Office 2024 completato.".into());
                    }
                }
                set_progress(0.85);
            } else {
                log("=== RIPRESA AUTOMATICA DOPO RIAVVIO ===".into());
                set_progress(0.85);
            }

            if config.run_windows_update || is_update_loop {
                log("[5/5] Esecuzione ciclo Windows Update...".into());
                let _ = system::manage_startup_task(true);

                match software::run_windows_update_cycle(&log) {
                    Ok(true) => {
                        log("[!] Aggiornamenti installati! Riavvio tra 10 secondi...".into());
                        let _ = system::schedule_reboot();
                        return;
                    }
                    Ok(false) => {
                        log("[OK] Nessun aggiornamento rimanente.".into());
                        let _ = system::manage_startup_task(false);
                    }
                    Err(e) => {
                        log(format!("[ERRORE] Windows Update: {}", e));
                        let _ = system::manage_startup_task(false);
                    }
                }
            }

            set_progress(1.0);
            log("=== CONFIGURAZIONE COMPLETATA CON SUCCESSO! ===".into());
            let mut st = state.lock().unwrap();
            st.running = false;
            st.finished = true;
            ctx.request_repaint();
        });
    }
}

impl eframe::App for SetupApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.is_update_loop && !self.auto_started {
            self.auto_started = true;
            self.start_worker(ctx.clone());
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Windows 11 Auto Setup");
            ui.add_space(6.0);

            let (running, finished, progress, logs) = {
                let st = self.state.lock().unwrap();
                (st.running, st.finished, st.progress, st.logs.clone())
            };

            ui.group(|ui| {
                ui.label(egui::RichText::new("Opzioni di configurazione:").strong());
                ui.add_enabled_ui(!running && !self.is_update_loop, |ui| {
                    ui.checkbox(
                        &mut self.config.apply_registry,
                        "Modifiche Registro (Dark Mode, Menu Classico, No UAC, No Bing, CopyTo/MoveTo)",
                    );
                    ui.checkbox(
                        &mut self.config.apply_power_wallpaper,
                        "Sfondo Desktop & Lockscreen + Risparmio Energetico & Boot 3s",
                    );
                    ui.checkbox(
                        &mut self.config.install_choco_apps,
                        "Chocolatey + App (Chrome, Firefox, VLC, K-Lite, 7-Zip, Everything, TeraCopy, Adobe, HWiNFO, Java)",
                    );
                    ui.checkbox(
                        &mut self.config.install_office,
                        "Scarica e installa Office 2024 (Italiano x64)",
                    );
                    ui.checkbox(
                        &mut self.config.run_windows_update,
                        "Ciclo Windows Update con riavvio automatico fino a completamento",
                    );
                });
            });

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                let btn_text = if running {
                    "Configurazione in corso..."
                } else if finished {
                    "Completato!"
                } else {
                    "Avvia Configurazione"
                };

                if ui
                    .add_enabled(!running && !finished, egui::Button::new(btn_text).min_size(egui::vec2(180.0, 32.0)))
                    .clicked()
                {
                    self.start_worker(ctx.clone());
                }

                ui.add(
                    egui::ProgressBar::new(progress)
                        .show_percentage()
                        .animate(running),
                );
            });

            ui.add_space(10.0);
            ui.label(egui::RichText::new("Log di esecuzione:").strong());

            egui::Frame::dark_canvas(ui.style()).show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .max_height(220.0)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        for line in logs {
                            ui.monospace(line);
                        }
                    });
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = env::args().collect();
    let is_update_loop = args.iter().any(|a| a == "--update-loop");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 480.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "Windows 11 Auto Setup",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(SetupApp::new(is_update_loop)))
        }),
    )
}
