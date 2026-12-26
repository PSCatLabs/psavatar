//! The egui window. It holds no conversation state, so a PostScript view can replace it.
use crate::{
    controller::{Controller, Phase, cast},
    smoke::{Smoke, Step},
};
use anyhow::{Result, anyhow};
use eframe::egui::{self, Color32, Key, Modifiers, RichText};
use psavatar::{Actor, package::Descriptor};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 30);
const BACKGROUND: Color32 = Color32::from_rgb(17, 20, 31);
const TEXT: Color32 = Color32::from_rgb(222, 226, 236);
const TEAL: Color32 = Color32::from_rgb(112, 232, 207);
const CORAL: Color32 = Color32::from_rgb(255, 150, 130);

type Outcome = Arc<Mutex<Option<Result<String>>>>;

struct Studio {
    controller: Controller,
    search: String,
    message: String,
    focus: bool,
    // Scripted keys for the smoke test, held until the message field has focus.
    keys: Vec<egui::Event>,
    picture: Option<egui::TextureHandle>,
    due: Instant,
    smoke: Option<Smoke>,
    shot: Arc<Mutex<Option<Result<()>>>>,
    shooting: bool,
    outcome: Outcome,
}

pub fn run(test: Option<bool>) -> Result<()> {
    let controller = Controller::new(test.is_some())?;
    let outcome = Outcome::default();
    let result = outcome.clone();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("psavatar")
            .with_inner_size([1080., 724.])
            .with_min_inner_size([760., 520.]),
        ..Default::default()
    };
    eframe::run_native(
        "PSAvatar",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            Ok(Box::new(Studio {
                controller,
                search: String::new(),
                message: String::new(),
                focus: true,
                keys: vec![],
                picture: None,
                due: Instant::now(),
                smoke: test.map(Smoke::new),
                shot: Arc::default(),
                shooting: false,
                outcome,
            }))
        }),
    )
    .map_err(|e| anyhow!("Unable to open a window: {e}"))?;
    match (test, result.lock().unwrap().take()) {
        (_, Some(done)) => println!("{}", done?),
        (Some(_), None) => return Err(anyhow!("The window closed before the test ended")),
        _ => {}
    }
    Ok(())
}

fn matches(d: &Descriptor, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    [&d.id, &d.name, &d.role]
        .into_iter()
        .chain(&d.tags)
        .chain(&d.styles)
        .any(|s| s.to_lowercase().contains(&query))
}

fn press(key: Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn save(image: &egui::ColorImage) -> Result<()> {
    let [w, h] = image.resolution();
    let pixels: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_array()).collect();
    let file = std::fs::File::create("target/smoke.png")?;
    let mut encoder = png::Encoder::new(file, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgba);
    Ok(encoder.write_header()?.write_image_data(&pixels)?)
}

impl Studio {
    fn test(&mut self, ctx: &egui::Context) {
        let Some(smoke) = &mut self.smoke else { return };
        if let Some(saved) = self.shot.lock().unwrap().take() {
            match saved {
                Ok(()) => smoke.captured = true,
                Err(e) => *self.outcome.lock().unwrap() = Some(Err(e)),
            }
        }
        match smoke.step(&mut self.controller) {
            Ok(Step::Wait) => {}
            Ok(Step::Capture) if !self.shooting => {
                self.shooting = true;
                let shot = self.shot.clone();
                let callback = egui::ScreenshotCallback::new(move |image| {
                    *shot.lock().unwrap() = Some(save(&image));
                });
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(callback));
            }
            Ok(Step::Capture) => {}
            Ok(Step::Type(text)) => {
                self.focus = true;
                self.keys = vec![egui::Event::Text(text.into()), press(Key::Enter)];
            }
            Ok(Step::Interrupt) => self.keys = vec![press(Key::Escape)],
            Ok(Step::Done) => *self.outcome.lock().unwrap() = Some(Ok(smoke.report())),
            Err(e) => *self.outcome.lock().unwrap() = Some(Err(e)),
        }
        if self.outcome.lock().unwrap().is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn draw(&mut self, ctx: &egui::Context) {
        let start = Instant::now();
        if start < self.due {
            return;
        }
        // Fixed deadlines keep 30 fps on average. Skip ahead after a long pause.
        self.due = (self.due + FRAME).max(start);
        match self.controller.frame() {
            Ok(pixels) => {
                let image = egui::ColorImage::from_rgba_premultiplied([1280, 720], pixels);
                match &mut self.picture {
                    Some(p) => p.set(image, egui::TextureOptions::LINEAR),
                    None => {
                        self.picture =
                            Some(ctx.load_texture("actor", image, egui::TextureOptions::LINEAR));
                    }
                }
                if let Some(smoke) = &mut self.smoke {
                    smoke.drew(start);
                }
            }
            Err(_) => {
                self.controller.failed = true;
                self.controller.transcript = "Render failed".into();
            }
        }
    }

    fn cast(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.);
        ui.label(RichText::new("PSAvatar").size(21.).strong());
        ui.add_space(6.);
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text("Search name, tag or style")
                .desired_width(f32::INFINITY),
        );
        ui.add_space(6.);
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                let mut found = false;
                let rows = egui::Layout::top_down_justified(egui::Align::LEFT);
                ui.with_layout(rows, |ui| {
                    for d in cast().map(|e| &e.descriptor) {
                        if !matches(d, &self.search) {
                            continue;
                        }
                        found = true;
                        let current = self.controller.actor.id() == d.id;
                        let label = RichText::new(format!("{}\n{}", d.name, d.role)).size(15.);
                        let row =
                            egui::Button::selectable(current, label).min_size(egui::vec2(0., 46.));
                        if ui.add(row).clicked()
                            && !current
                            && let Ok(actor) = Actor::parse(&d.id)
                        {
                            self.controller.select(actor);
                            self.focus = true;
                        }
                    }
                });
                if !found {
                    ui.label("No matches");
                }
            });
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let c = &mut self.controller;
        ui.add_space(8.);
        ui.horizontal(|ui| {
            let (text, color) = match c.phase {
                _ if c.failed => ("Error", CORAL),
                Phase::Ready => ("Ready", TEAL),
                Phase::Listening => ("Listening. Finish to reply", CORAL),
                Phase::Thinking => ("Thinking…", TEAL),
                Phase::Speaking => ("Speaking", TEAL),
            };
            ui.label(RichText::new(text).size(14.).strong().color(color));
            ui.label(RichText::new(Controller::route()).size(14.));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut c.turned, "Three-quarter");
            });
        });
        egui::ScrollArea::vertical()
            .max_height(66.)
            .min_scrolled_height(66.)
            .auto_shrink(false)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.label(RichText::new(&c.transcript).size(15.).color(TEXT));
            });
        ui.add_space(4.);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let size = [74., 34.];
            if ui.add_sized(size, egui::Button::new("Stop")).clicked() {
                c.cancel();
            }
            let listening = c.phase == Phase::Listening;
            ui.add_enabled_ui(listening || c.phase == Phase::Ready, |ui| {
                let talk = egui::Button::new(if listening { "Finish" } else { "Talk" })
                    .fill(Color32::from_rgb(20, 105, 110));
                if ui.add_sized(size, talk).clicked() {
                    if listening { c.finish() } else { c.talk() }
                }
            });
            let send = ui
                .add_enabled_ui(c.phase == Phase::Ready, |ui| {
                    ui.add_sized(size, egui::Button::new("Send")).clicked()
                })
                .inner;
            let field = ui.add_sized(
                [ui.available_width(), 34.],
                egui::TextEdit::singleline(&mut self.message)
                    .hint_text("Type a message, or click Talk and then Finish")
                    .font(egui::FontId::proportional(16.))
                    .align(egui::Align2::LEFT_CENTER),
            );
            let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if entered || std::mem::take(&mut self.focus) {
                field.request_focus();
            }
            if (send || entered) && c.submit(&self.message) {
                self.message.clear();
            }
        });
        ui.add_space(8.);
    }
}

impl eframe::App for Studio {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if !self.keys.is_empty() && ctx.memory(|m| m.focused().is_some()) {
            input.events.append(&mut self.keys);
        }
    }

    // Also runs while the window is hidden, so speech still ends on time.
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.controller.tick();
        self.test(ctx);
        ctx.request_repaint_after(FRAME);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Taken before any field sees it, so Escape always stops the turn.
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.controller.cancel();
            self.focus = true;
        }
        self.draw(&ctx);
        let panel = egui::Frame::new()
            .fill(BACKGROUND)
            .inner_margin(egui::Margin::symmetric(14, 0));
        egui::Panel::left("cast")
            .frame(panel)
            .resizable(false)
            .exact_size(210.)
            .show(ui, |ui| self.cast(ui));
        egui::Panel::bottom("controls")
            .frame(panel)
            .show(ui, |ui| self.controls(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BACKGROUND))
            .show(ui, |ui| {
                if let Some(picture) = &self.picture {
                    let alt = format!("{} on stage", self.controller.actor.entry().descriptor.name);
                    let image = egui::Image::new(picture)
                        .maintain_aspect_ratio(true)
                        .fit_to_exact_size(ui.available_size())
                        .alt_text(alt);
                    ui.centered_and_justified(|ui| ui.add(image));
                }
            });
        ctx.request_repaint_after(self.due.saturating_duration_since(Instant::now()));
    }
}
