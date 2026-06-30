use eframe::egui;

use crate::{
    character::{CHARACTERS, Character},
    game::Game,
    journal::Journal,
    shop::{DayGains, Inventory},
};

const MAX_GROUP_COUNT: usize = 8;

/// Which main screen is currently displayed.
enum Screen {
    /// Initial choice: continue from a file or start a new game.
    Start,
    /// Entering the group names for a new game.
    NameEntry,
    /// The list of groups for the current day.
    Groups,
    /// Shopping for the group with the given index.
    Shop(usize),
    /// Final standings after the last day.
    Finished,
}

pub struct App {
    game: Option<Game>,
    filepath: Option<String>,
    screen: Screen,

    // New-game name entry.
    name_inputs: Vec<String>,
    name_error: Option<String>,

    // Start-of-day money entry.
    money_inputs: Vec<String>,
    money_error: bool,

    // End-of-day gains summary (Some while the dialog is open).
    gains: Option<Vec<DayGains>>,

    // Closing flow.
    show_close_warning: bool,
    show_filename_prompt: bool,
    filename_input: String,
    allow_close: bool,

    error: Option<String>,
}

impl App {
    pub fn new(filepath: Option<String>) -> Self {
        Self {
            game: None,
            filepath,
            screen: Screen::Start,
            name_inputs: vec![String::new(), String::new()],
            name_error: None,
            money_inputs: Vec::new(),
            money_error: false,
            gains: None,
            show_close_warning: false,
            show_filename_prompt: false,
            filename_input: String::new(),
            allow_close: false,
            error: None,
        }
    }

    /// Load a game from the configured file. Returns false if there is no
    /// usable saved game (missing file, empty, or no group names), in which
    /// case the caller should fall back to entering new group names.
    fn try_continue_from_file(&mut self) -> bool {
        let Some(path) = self.filepath.clone() else {
            return false;
        };
        let Ok(contents) = std::fs::read_to_string(&path) else {
            return false;
        };
        if contents.trim().is_empty() {
            return false;
        }
        let journal = Journal::decode(contents);
        if journal.group_names.is_empty() {
            return false;
        }
        let game = Game::from_journal(journal);
        self.screen = if game.is_finished() {
            Screen::Finished
        } else {
            Screen::Groups
        };
        self.game = Some(game);
        true
    }

    fn start_new_game(&mut self) {
        let names: Vec<String> = self
            .name_inputs
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        if names.is_empty() {
            self.name_error = Some("Zadejte alespoň jednu skupinku.".to_string());
            return;
        }
        if names.len() > MAX_GROUP_COUNT {
            self.name_error = Some(format!("Maximální počet skupinek je {MAX_GROUP_COUNT}."));
            return;
        }
        for i in 0..names.len() {
            if names[i + 1..].contains(&names[i]) {
                self.name_error = Some(format!("Jméno skupinky '{}' je zadané dvakrát.", names[i]));
                return;
            }
        }

        self.name_error = None;
        self.money_inputs.clear();
        self.game = Some(Game::new(names));
        self.screen = Screen::Groups;
    }

    // ----- closing -----

    fn request_close(&mut self) {
        match &self.game {
            None => self.allow_close = true,
            Some(game) => {
                // Today's shopping is only persisted once the day is finished,
                // so closing mid-day loses it. Closing at a day boundary (no
                // group has played yet) is safe.
                if game.any_played() {
                    self.show_close_warning = true;
                } else {
                    self.begin_save_and_close();
                }
            }
        }
    }

    fn begin_save_and_close(&mut self) {
        self.show_close_warning = false;
        if self.filepath.is_none() {
            self.filename_input.clear();
            self.show_filename_prompt = true;
            return;
        }
        self.do_save();
        self.allow_close = true;
    }

    fn do_save(&mut self) {
        if let (Some(game), Some(path)) = (&self.game, &self.filepath) {
            if let Err(e) = game.encode(path) {
                self.error = Some(format!("Uložení selhalo: {e}"));
            }
        }
    }
}

impl eframe::App for App {
    // eframe 0.35 hands the app a root `Ui` (panels are shown into it) rather
    // than a `Context`. We clone the context out for viewport commands/modals.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Drive the actual window close once everything is saved.
        if self.allow_close {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.request_close();
        }

        match self.screen {
            Screen::Start => self.ui_start(ui),
            Screen::NameEntry => self.ui_name_entry(ui),
            Screen::Groups => self.ui_groups(ui),
            Screen::Shop(i) => self.ui_shop(ui, i),
            Screen::Finished => self.ui_finished(ui),
        }

        self.ui_dialogs(&ctx);
    }
}

impl App {
    fn ui_start(&mut self, root: &mut egui::Ui) {
        egui::CentralPanel::default().show(root, |ui| {
            ui.add_space(60.0);
            ui.vertical_centered(|ui| {
                ui.heading(egui::RichText::new("Bodování").size(34.0));
                ui.add_space(8.0);
                if let Some(path) = &self.filepath {
                    ui.label(format!("Soubor: {path}"));
                } else {
                    ui.label("Žádný soubor nebyl zadán.");
                }
                ui.add_space(40.0);

                if ui
                    .add_sized([260.0, 50.0], egui::Button::new(egui::RichText::new("Pokračovat ze souboru").size(18.0)))
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Uložená hra", &["sav", "txt"])
                            .pick_file()
                    {
                        self.filepath = Some(path.to_string_lossy().to_string());
                        if !self.try_continue_from_file() {
                            // No usable save: collect group names instead.
                            self.name_inputs = vec![String::new(), String::new()];
                            self.name_error = None;
                            self.screen = Screen::NameEntry;
                        }
                    }
                }
                ui.add_space(14.0);
                if ui
                    .add_sized([260.0, 50.0], egui::Button::new(egui::RichText::new("Nová hra").size(18.0)))
                    .clicked()
                {
                    self.name_inputs = vec![String::new(), String::new()];
                    self.name_error = None;
                    self.screen = Screen::NameEntry;
                }
            });
        });
    }

    fn ui_name_entry(&mut self, root: &mut egui::Ui) {
        egui::CentralPanel::default().show(root, |ui| {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.heading("Jména skupinek");
                ui.add_space(16.0);
            });

            let mut remove: Option<usize> = None;
            for i in 0..self.name_inputs.len() {
                ui.horizontal(|ui| {
                    ui.label(format!("{}.", i + 1));
                    ui.text_edit_singleline(&mut self.name_inputs[i]);
                    if self.name_inputs.len() > 1 && ui.button("✕").clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                self.name_inputs.remove(i);
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if self.name_inputs.len() < MAX_GROUP_COUNT && ui.button("Přidat skupinku").clicked() {
                    self.name_inputs.push(String::new());
                }
            });

            if let Some(err) = &self.name_error {
                ui.add_space(6.0);
                ui.colored_label(egui::Color32::from_rgb(220, 80, 80), err);
            }

            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                if ui
                    .add_sized([200.0, 44.0], egui::Button::new(egui::RichText::new("Začít hru").size(18.0)))
                    .clicked()
                {
                    self.start_new_game();
                }
            });
        });
    }

    fn ui_groups(&mut self, root: &mut egui::Ui) {
        // Close (X) in the top-right corner.
        egui::Panel::top("groups_top").show(root, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(egui::Button::new(egui::RichText::new("✕").size(18.0)))
                    .on_hover_text("Zavřít hru")
                    .clicked()
                {
                    self.request_close();
                }
            });
        });

        let mut open_shop: Option<usize> = None;
        let mut end_day = false;

        egui::CentralPanel::default().show(root, |ui| {
            let Some(game) = &self.game else { return };
            let day = game.day();
            let all_played = game.all_played();

            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                if all_played {
                    // The day text doubles as the "finish the day" button.
                    if ui
                        .add(egui::Button::new(
                            egui::RichText::new(format!("Den {day} — ukončit den")).size(26.0),
                        ))
                        .clicked()
                    {
                        end_day = true;
                    }
                } else {
                    ui.heading(egui::RichText::new(format!("Den {day}")).size(28.0));
                }
                ui.add_space(30.0);

                for i in 0..game.group_count() {
                    let played = game.has_played(i);
                    let mut text = egui::RichText::new(game.group_name(i)).size(20.0);
                    if played {
                        // Disabled only visually; the button stays clickable.
                        text = text.weak();
                    }
                    if ui.add_sized([260.0, 46.0], egui::Button::new(text)).clicked() {
                        open_shop = Some(i);
                    }
                    ui.add_space(10.0);
                }
            });
        });

        if let Some(i) = open_shop {
            self.screen = Screen::Shop(i);
        }
        if end_day {
            if let Some(game) = &mut self.game {
                self.gains = Some(game.advance_day());
            }
        }
    }

    fn ui_shop(&mut self, root: &mut egui::Ui, group: usize) {
        let mut end_shopping = false;
        let mut to_buy: Option<Character> = None;

        egui::Panel::top("shop_top").show(root, |ui| {
            ui.horizontal(|ui| {
                if let Some(game) = &self.game {
                    let inv = game.group(group);
                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        ui.heading(inv.name());
                        ui.label(format!("{} $", inv.money()));
                        ui.add_space(4.0);
                    });
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::Button::new(egui::RichText::new("Ukončit nákup").size(16.0)))
                        .clicked()
                    {
                        end_shopping = true;
                    }
                });
            });
        });

        egui::CentralPanel::default().show(root, |ui| {
            let Some(game) = &self.game else { return };
            let inv = game.group(group);
            ui.add_space(16.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
                for &c in CHARACTERS.iter() {
                    if character_card(ui, inv, c) {
                        to_buy = Some(c);
                    }
                }
            });
        });

        if let Some(c) = to_buy {
            if let Some(game) = &mut self.game {
                game.group_mut(group).buy(c);
            }
        }
        if end_shopping {
            if let Some(game) = &mut self.game {
                game.mark_played(group);
            }
            self.screen = Screen::Groups;
        }
    }

    fn ui_finished(&mut self, root: &mut egui::Ui) {
        egui::Panel::top("finished_top").show(root, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(egui::Button::new(egui::RichText::new("✕").size(18.0)))
                    .on_hover_text("Zavřít hru")
                    .clicked()
                {
                    self.request_close();
                }
            });
        });

        egui::CentralPanel::default().show(root, |ui| {
            let Some(game) = &self.game else { return };
            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                ui.heading("Konečné pořadí");
                ui.add_space(16.0);
            });
            egui::Grid::new("standings")
                .striped(true)
                .num_columns(3)
                .spacing([24.0, 8.0])
                .show(ui, |ui| {
                    ui.strong("#");
                    ui.strong("Skupinka");
                    ui.strong("Body");
                    ui.end_row();
                    for (rank, (name, points)) in game.final_standings().iter().enumerate() {
                        ui.label(format!("{}.", rank + 1));
                        ui.label(name);
                        ui.label(points.to_string());
                        ui.end_row();
                    }
                });
        });
    }

    /// Render whichever modal dialog (if any) should currently be shown.
    /// Higher-priority dialogs (closing) take precedence over the money dialog.
    fn ui_dialogs(&mut self, ctx: &egui::Context) {
        if self.show_close_warning {
            self.ui_close_warning(ctx);
            return;
        }
        if self.show_filename_prompt {
            self.ui_filename_prompt(ctx);
            return;
        }
        if self.gains.is_some() {
            self.ui_gains(ctx);
            return;
        }
        self.ui_money_dialog(ctx);
    }

    fn ui_close_warning(&mut self, ctx: &egui::Context) {
        egui::Modal::new(egui::Id::new("close_warning")).show(ctx, |ui| {
            ui.set_max_width(380.0);
            ui.heading("Opravdu zavřít?");
            ui.add_space(8.0);
            ui.label(
                "Ne všechny skupinky dohrály dnešní nákup. Pokud hru zavřete teď, \
                 dnešní postup se neuloží správně.",
            );
            ui.add_space(4.0);
            ui.label("Před zavřením by měly hrát všechny skupinky a den ukončit.");
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if ui.button("Přesto zavřít").clicked() {
                    self.begin_save_and_close();
                }
                if ui.button("Zrušit").clicked() {
                    self.show_close_warning = false;
                }
            });
        });
    }

    fn ui_filename_prompt(&mut self, ctx: &egui::Context) {
        egui::Modal::new(egui::Id::new("filename_prompt")).show(ctx, |ui| {
            ui.set_max_width(360.0);
            ui.heading("Uložit hru");
            ui.add_space(8.0);
            ui.label("Zadejte název souboru pro uložení:");
            ui.text_edit_singleline(&mut self.filename_input);
            if let Some(err) = &self.error {
                ui.colored_label(egui::Color32::from_rgb(220, 80, 80), err);
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let name = self.filename_input.trim().to_string();
                if ui.add_enabled(!name.is_empty(), egui::Button::new("Uložit")).clicked() {
                    self.filepath = Some(name);
                    self.show_filename_prompt = false;
                    self.begin_save_and_close();
                }
                if ui.button("Zrušit").clicked() {
                    self.show_filename_prompt = false;
                }
                if ui.button("Zavřít bez uložení").clicked() {
                    self.allow_close = true;
                }
            });
        });
    }

    fn ui_gains(&mut self, ctx: &egui::Context) {
        let mut close = false;
        egui::Modal::new(egui::Id::new("gains")).show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.heading("Co skupinky získaly");
            ui.add_space(10.0);
            if let (Some(game), Some(gains)) = (&self.game, &self.gains) {
                egui::Grid::new("gains_grid")
                    .striped(true)
                    .num_columns(4)
                    .spacing([20.0, 8.0])
                    .show(ui, |ui| {
                        ui.strong("Skupinka");
                        ui.strong("Body");
                        ui.strong("Peníze");
                        ui.strong("Vojáčci");
                        ui.end_row();
                        for (i, g) in gains.iter().enumerate() {
                            // game.day() has already advanced; group names are stable.
                            ui.label(game.group_name(i));
                            ui.label(g.points.to_string());
                            ui.label(g.money.to_string());
                            ui.label(if g.vojacky_created > 0 {
                                g.vojacky_created.to_string()
                            } else {
                                "—".to_string()
                            });
                            ui.end_row();
                        }
                    });
            }
            ui.add_space(14.0);
            ui.horizontal_centered(|ui| {
                if ui.button("Pokračovat").clicked() {
                    close = true;
                }
                if ui.button("Uložit a zavřít").clicked() {
                    self.request_close();
                }
            });
        });
        if close {
            self.gains = None;
            if let Some(game) = &self.game {
                if game.is_finished() {
                    self.screen = Screen::Finished;
                }
            }
        }
    }

    fn ui_money_dialog(&mut self, ctx: &egui::Context) {
        let needed = match &self.game {
            Some(game) => !game.is_finished() && !game.money_entered(),
            None => false,
        };
        if !needed {
            return;
        }
        let (count, day) = {
            let game = self.game.as_ref().unwrap();
            (game.group_count(), game.day())
        };
        if self.money_inputs.len() != count {
            self.money_inputs = vec![String::new(); count];
        }

        let mut confirm = false;
        egui::Modal::new(egui::Id::new("money")).show(ctx, |ui| {
            ui.set_max_width(360.0);
            ui.heading(format!("Den {day}"));
            ui.add_space(4.0);
            ui.label("Zadejte peníze vydělané za hry:");
            ui.add_space(8.0);
            if let Some(game) = &self.game {
                egui::Grid::new("money_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    for i in 0..count {
                        ui.label(game.group_name(i));
                        ui.add(egui::TextEdit::singleline(&mut self.money_inputs[i]).desired_width(120.0));
                        ui.end_row();
                    }
                });
            }
            if self.money_error {
                ui.add_space(4.0);
                ui.colored_label(
                    egui::Color32::from_rgb(220, 80, 80),
                    "Zadejte prosím platná celá čísla.",
                );
            }
            ui.add_space(12.0);
            ui.vertical_centered(|ui| {
                if ui.button("Potvrdit").clicked() {
                    confirm = true;
                }
            });
        });

        if confirm {
            let mut amounts = Vec::with_capacity(count);
            let mut ok = true;
            for s in &self.money_inputs {
                let t = s.trim();
                if t.is_empty() {
                    amounts.push(0);
                } else if let Ok(n) = t.parse::<u32>() {
                    amounts.push(n);
                } else {
                    ok = false;
                    break;
                }
            }
            if ok {
                self.money_error = false;
                if let Some(game) = &mut self.game {
                    game.set_today_money(amounts);
                }
                self.money_inputs.clear();
            } else {
                self.money_error = true;
            }
        }
    }
}

/// Draw a single clickable character card. Returns true when it was clicked
/// and the group is allowed to buy it.
fn character_card(ui: &mut egui::Ui, inv: &Inventory, c: Character) -> bool {
    let price = inv.price_of(c);
    let count = inv.count_of(c);
    let limit = c.limit();
    let enabled = inv.can_buy(c);

    let size = egui::vec2(150.0, 96.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());

    let (fill, text_color) = if !enabled {
        (egui::Color32::from_gray(48), egui::Color32::from_gray(140))
    } else if resp.hovered() {
        (egui::Color32::from_gray(82), egui::Color32::WHITE)
    } else {
        (egui::Color32::from_gray(64), egui::Color32::from_gray(230))
    };

    let painter = ui.painter();
    painter.rect_filled(rect, 8.0, fill);
    painter.rect_stroke(
        rect,
        8.0,
        egui::Stroke::new(1.0, egui::Color32::from_gray(110)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        c.name(),
        egui::FontId::proportional(18.0),
        text_color,
    );
    painter.text(
        rect.left_bottom() + egui::vec2(8.0, -6.0),
        egui::Align2::LEFT_BOTTOM,
        format!("{price} $"),
        egui::FontId::proportional(13.0),
        text_color,
    );
    painter.text(
        rect.right_bottom() + egui::vec2(-8.0, -6.0),
        egui::Align2::RIGHT_BOTTOM,
        format!("{count}/{limit}"),
        egui::FontId::proportional(13.0),
        text_color,
    );

    enabled && resp.clicked()
}
