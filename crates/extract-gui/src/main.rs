//! Window of the extractor (docs/tech/extract.md): the game folder (found by itself, or typed / picked by the user and
//! remembered), the public packs next to the program (or added by hand), one button. The work, and the texts in the
//! sim's languages, are `xivsim_extract`'s.

// a window only: no console opens next to it on Windows (the command line program is `xivsim-extract`)
#![windows_subsystem = "windows"]

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use eframe::egui::{self, Color32, RichText};
use xivsim_extract::i18n::{self, t, ta};
use xivsim_extract::{default_packs, default_threads, extract_pack, is_public_pack, locate, pack_layers, Game, LayerReport, Progress};

const OK: Color32 = Color32::from_rgb(110, 200, 110);
const WARN: Color32 = Color32::from_rgb(230, 180, 80);
const BAD: Color32 = Color32::from_rgb(235, 100, 100);

/// The Japanese face of the sim (OFL 1.1, `crates/app/assets/fonts/OFL-notosansjp.txt`), used for the characters the
/// default faces of egui do not have.
const FONT_JP: &[u8] = include_bytes!("../assets/NotoSansJP-VF.ttf");

struct Pack {
    path: PathBuf,
    selected: bool,
    /// why this file cannot be extracted
    problem: Option<String>,
}

impl Pack {
    fn new(path: PathBuf) -> Pack {
        let problem = pack_layers(&path).err();
        Pack { path, selected: problem.is_none(), problem }
    }
}

type Outcome = Vec<(PathBuf, Result<Vec<LayerReport>, String>)>;

struct Running {
    progress: Arc<Progress>,
    done: Receiver<Outcome>,
}

struct App {
    game_text: String,
    /// the folder in `game_text` opened: (folder, version), `None` when it is not the game
    game: Option<(PathBuf, String)>,
    packs: Vec<Pack>,
    running: Option<Running>,
    outcome: Option<Outcome>,
}

/// A path with the separators of the system (the locations are built with `/`).
fn shown(p: &Path) -> String {
    let s = p.display().to_string();
    if cfg!(windows) {
        s.replace('/', "\\")
    } else {
        s
    }
}

fn check_game(text: &str) -> Option<(PathBuf, String)> {
    let t = text.trim().trim_matches('"').trim();
    if t.is_empty() {
        return None;
    }
    Game::open(Some(Path::new(t))).ok().map(|g| (g.root, g.version))
}

impl App {
    fn new(args: Vec<PathBuf>) -> App {
        let game_text = locate::find_game().map(|p| shown(&p)).unwrap_or_default();
        let game = check_game(&game_text);
        let mut packs: Vec<Pack> = args.into_iter().map(Pack::new).collect();
        if packs.is_empty() {
            // private packs found next to the program need nothing: only the ones to complete are listed
            packs = default_packs().into_iter().map(Pack::new).filter(|p| p.problem.is_none() || is_public_pack(&p.path)).collect();
        }
        App { game_text, game, packs, running: None, outcome: None }
    }

    fn switch_lang(&mut self, ctx: &egui::Context, lang: &str) {
        i18n::choose_lang(lang);
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(t("window-title")));
        for p in &mut self.packs {
            p.problem = pack_layers(&p.path).err();
        }
    }

    fn add_pack(&mut self, path: PathBuf) {
        match self.packs.iter_mut().find(|p| p.path == path) {
            Some(p) => *p = Pack::new(path),
            None => self.packs.push(Pack::new(path)),
        }
        self.outcome = None;
    }

    fn start(&mut self, ctx: &egui::Context) {
        let Some((root, _)) = &self.game else { return };
        let root = root.clone();
        let packs: Vec<PathBuf> = self.packs.iter().filter(|p| p.selected && p.problem.is_none()).map(|p| p.path.clone()).collect();
        locate::save_game(&root);
        let progress = Arc::new(Progress::default());
        let (tx, rx) = std::sync::mpsc::channel();
        let (p, ctx) = (progress.clone(), ctx.clone());
        std::thread::spawn(move || {
            let out: Outcome = match Game::open(Some(&root)) {
                Ok(game) => packs.into_iter().map(|path| (path.clone(), extract_pack(&game, &path, None, default_threads(), &p))).collect(),
                Err(e) => vec![(root, Err(e))],
            };
            let _ = tx.send(out);
            ctx.request_repaint();
        });
        self.running = Some(Running { progress, done: rx });
        self.outcome = None;
    }

    fn game_section(&mut self, ui: &mut egui::Ui) {
        ui.heading(t("step-game"));
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(t("browse")).clicked() {
                    if let Some(d) = rfd::FileDialog::new().pick_folder() {
                        self.game_text = d.display().to_string();
                        self.game = check_game(&self.game_text);
                    }
                }
                let edit = egui::TextEdit::singleline(&mut self.game_text).hint_text(t("game-hint")).desired_width(f32::INFINITY);
                if ui.add(edit).changed() {
                    self.game = check_game(&self.game_text);
                }
            });
        });
        match &self.game {
            Some((root, version)) => ui.colored_label(OK, ta("game-found", &[("path", shown(root)), ("version", version.clone())])),
            None if self.game_text.trim().is_empty() => ui.colored_label(WARN, t("game-not-found")),
            None => ui.colored_label(BAD, t("game-wrong")),
        };
    }

    fn pack_section(&mut self, ui: &mut egui::Ui) {
        ui.heading(t("step-packs"));
        if self.packs.is_empty() {
            ui.label(t("no-pack"));
        }
        for p in &mut self.packs {
            ui.add_enabled(p.problem.is_none(), egui::Checkbox::new(&mut p.selected, p.path.display().to_string()));
            if let Some(e) = &p.problem {
                ui.colored_label(BAD, e);
            }
        }
        if ui.button(t("add-pack")).clicked() {
            if let Some(f) = rfd::FileDialog::new().add_filter("xivsim pack", &["xpk"]).pick_file() {
                self.add_pack(f);
            }
        }
    }

    fn result_section(ui: &mut egui::Ui, outcome: &Outcome) {
        for (pack, r) in outcome {
            ui.separator();
            ui.label(RichText::new(pack.display().to_string()).strong());
            let reports = match r {
                Ok(r) => r,
                Err(e) => {
                    ui.colored_label(BAD, e);
                    continue;
                }
            };
            for r in reports {
                let args = [
                    ("id", r.id.clone()),
                    ("files", (r.written + r.kept).to_string()),
                    ("mib", format!("{:.0}", r.bytes as f64 / 1048576.0)),
                    ("dir", shown(&r.dir)),
                ];
                ui.colored_label(OK, ta("layer-done", &args));
                for (files, key) in [(&r.changed, "changed"), (&r.missing, "missing")] {
                    if !files.is_empty() {
                        ui.colored_label(WARN, ta(key, &[("count", files.len().to_string())]));
                    }
                }
                if !r.changed.is_empty() || !r.missing.is_empty() {
                    egui::CollapsingHeader::new(ta("details", &[("id", r.id.clone())])).id_salt(&r.dir).show(ui, |ui| {
                        for p in r.missing.iter().chain(&r.changed) {
                            ui.monospace(p);
                        }
                    });
                }
            }
        }
        if outcome.iter().all(|(_, r)| r.is_ok()) {
            ui.separator();
            ui.label(RichText::new(t("all-done")).strong());
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        for f in ctx.input(|i| i.raw.dropped_files.clone()) {
            let p = f.path().to_path_buf();
            if p.is_dir() && locate::game_dir(&p).is_some() {
                self.game_text = p.display().to_string();
                self.game = check_game(&self.game_text);
            } else {
                self.add_pack(p);
            }
        }
        if let Some(r) = &self.running {
            match r.done.try_recv() {
                Ok(o) => {
                    self.outcome = Some(o);
                    self.running = None;
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => {
                    self.outcome = Some(vec![(PathBuf::new(), Err(t("stopped")))]);
                    self.running = None;
                }
            }
        }
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let idle = self.running.is_none();
                ui.add_enabled_ui(idle, |ui| {
                    ui.horizontal(|ui| {
                        for l in i18n::LANGS {
                            if ui.selectable_label(i18n::lang() == l, i18n::lang_name(l)).clicked() {
                                self.switch_lang(&ctx, l);
                            }
                        }
                    });
                    ui.label(t("intro"));
                    ui.add_space(8.0);
                    self.game_section(ui);
                    ui.add_space(8.0);
                    self.pack_section(ui);
                });
                ui.add_space(12.0);
                let ready = idle && self.game.is_some() && self.packs.iter().any(|p| p.selected && p.problem.is_none());
                let go = egui::Button::new(RichText::new(t("extract")).size(18.0)).min_size(egui::vec2(160.0, 34.0));
                if ui.add_enabled(ready, go).clicked() {
                    self.start(&ctx);
                }
                if let Some(r) = &self.running {
                    let (done, total) = (r.progress.done.load(Ordering::Relaxed), r.progress.total.load(Ordering::Relaxed));
                    ui.add(egui::ProgressBar::new(done as f32 / total.max(1) as f32).text(format!("{done} / {total}")));
                }
                if let Some(o) = &self.outcome {
                    App::result_section(ui, o);
                }
            });
        });
    }
}

fn fonts() -> egui::FontDefinitions {
    let mut f = egui::FontDefinitions::default();
    let mut jp = egui::FontData::from_static(FONT_JP);
    jp.tweak.coords.push(b"wght", 400.0);
    f.font_data.insert("jp".into(), Arc::new(jp));
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        f.families.entry(family).or_default().push("jp".into());
    }
    f
}

fn main() -> eframe::Result {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([720.0, 480.0]).with_min_inner_size([480.0, 320.0]),
        ..Default::default()
    };
    eframe::run_native(
        &t("window-title"),
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_fonts(fonts());
            Ok(Box::new(App::new(args)))
        }),
    )
}
