use egui::{Align2, ColorImage, TextureHandle};
use image::ImageFormat;
use crate::data::{ChartData, Discharge, DischargeDescriptors, FertilityEntry, Frequency};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce, Key
};
use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;
use rand::{Rng, thread_rng};

/// Represents the main application state.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct FertilityApp {
    // The currently displayed screen.
    current_screen: Screen,
    // The fertility chart data.
    chart_data: ChartData,
    // Whether to show the data entry popup.
    show_data_entry_popup: bool,
    // The fertility entry currently being edited.
    editing_entry: FertilityEntry,
    // The index of the day being edited.
    editing_day_index: Option<usize>,
    // Whether to show the read-only popup.
    show_read_only_popup: bool,
    // The fertility entry being displayed in the read-only popup.
    read_only_entry: Option<FertilityEntry>,
    // The index of the day being displayed in the read-only popup.
    read_only_day_index: Option<usize>,

    // The texture for a blank cell.
    #[serde(skip)]
    blank_texture: Option<TextureHandle>,
    // The texture for a green cell.
    #[serde(skip)]
    green_texture: Option<TextureHandle>,
}

/// Loads an image from memory and converts it to a `ColorImage`.
// PERF: This function is called for each image loaded. It might be more efficient to load all images at once.
fn load_image_from_memory(image_data: &[u8]) -> Result<ColorImage, image::ImageError> {
    log::debug!("Loading image from memory");
    let image = image::load_from_memory_with_format(image_data, ImageFormat::Png)?;
    let size = [image.width() as _, image.height() as _];
    let image_buffer = image.to_rgba8();
    let pixels = image_buffer.as_flat_samples();
    Ok(ColorImage::from_rgba_unmultiplied(
        size,
        pixels.as_slice(),
    ))
}

impl FertilityApp {
    /// Creates a new `FertilityApp`.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        log::info!("Creating new FertilityApp");
        Self::setup_styles(&cc.egui_ctx);
        // TODO: Replace with user input for the password.
        let password = "supersecretpassword";
        // TODO: Generate and store the salt securely.
        let salt = b"uniquesalt";

        let mut app: FertilityApp = if let Some(storage) = cc.storage {
            if let Some(encrypted_data) = eframe::get_value::<EncryptedData>(storage, eframe::APP_KEY) {
                log::debug!("Found encrypted data in storage");
                let cipher = ChaCha20Poly1305::new(&derive_key(password, salt));
                let nonce_bytes: [u8; 12] = encrypted_data.nonce.try_into().expect("Nonce length mismatch");
                let nonce = Nonce::from_slice(&nonce_bytes);

                match cipher.decrypt(nonce, encrypted_data.ciphertext.as_ref()) {
                    Ok(decrypted_bytes) => {
                        log::debug!("Decryption successful");
                        if let Ok(app_state_json) = String::from_utf8(decrypted_bytes) {
                            serde_json::from_str(&app_state_json).unwrap_or_else(|e| {
                                log::error!("Failed to deserialize app state: {:?}", e);
                                Default::default()
                            })
                        } else {
                            log::error!("Failed to convert decrypted bytes to string");
                            Default::default()
                        }
                    }
                    Err(e) => {
                        log::error!("Decryption error: {:?}", e);
                        Default::default()
                    }
                }
            } else {
                log::debug!("No encrypted data found in storage");
                Default::default()
            }
        } else {
            log::debug!("No storage available");
            Default::default()
        };

        log::debug!("Loading images");
        if let Ok(image) = load_image_from_memory(include_bytes!("../Samples/blank.png")) {
            app.blank_texture = Some(cc.egui_ctx.load_texture("blank-texture", image, Default::default()));
        }
        if let Ok(image) = load_image_from_memory(include_bytes!("../Samples/g.png")) {
            app.green_texture = Some(cc.egui_ctx.load_texture("green-texture", image, Default::default()));
        }

        app
    }

    fn setup_styles(ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.text_styles = [
            (egui::TextStyle::Heading, egui::FontId::new(24.0, egui::FontFamily::Proportional)),
            (egui::TextStyle::Body, egui::FontId::new(18.0, egui::FontFamily::Proportional)),
            (egui::TextStyle::Button, egui::FontId::new(18.0, egui::FontFamily::Proportional)),
            (egui::TextStyle::Small, egui::FontId::new(14.0, egui::FontFamily::Proportional)),
        ].into();
        ctx.set_style(style);
    }
}

impl Default for FertilityApp {
    fn default() -> Self {
        log::debug!("Creating default FertilityApp");
        Self {
            current_screen: Screen::Welcome,
            chart_data: ChartData::default(),
            show_data_entry_popup: false,
            editing_entry: FertilityEntry::default(),
            editing_day_index: None,
            show_read_only_popup: false,
            read_only_entry: None,
            read_only_day_index: None,
            blank_texture: None,
            green_texture: None,
        }
    }
}

/// Represents the different screens of the application.
#[derive(serde::Deserialize, serde::Serialize, PartialEq)]
enum Screen {
    Welcome,
    FertilityChart,
}

impl Default for Screen {
    fn default() -> Self {
        Screen::Welcome
    }
}

/// Represents encrypted data.
#[derive(serde::Deserialize, serde::Serialize)]
struct EncryptedData {
    ciphertext: Vec<u8>,
    nonce: Vec<u8>,
}

/// Derives a key from a password and salt using PBKDF2.
// PERF: The number of iterations for PBKDF2 is set to 100,000. This is a reasonable value,
// but it could be increased for better security at the cost of slower key derivation.
fn derive_key(password: &str, salt: &[u8]) -> Key {
    log::debug!("Deriving key from password and salt");
    let mut key_bytes = [0u8; 32]; // 256-bit key
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, 100_000, &mut key_bytes);
    Key::from(key_bytes)
}

impl eframe::App for FertilityApp {
    /// Saves the application state to storage.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        log::info!("Saving application state");
        // TODO: Replace with user input for the password.
        let password = "supersecretpassword";
        // TODO: Generate and store the salt securely.
        let salt = b"uniquesalt";

        let app_state_json = serde_json::to_string(self).expect("Failed to serialize app state");
        let cipher = ChaCha20Poly1305::new(&derive_key(password, salt));
        let mut rng = thread_rng();
        let nonce_bytes: [u8; 12] = rng.gen();
        let nonce = Nonce::from_slice(&nonce_bytes);

        match cipher.encrypt(nonce, app_state_json.as_bytes()) {
            Ok(ciphertext) => {
                log::debug!("Encryption successful");
                let encrypted_data = EncryptedData {
                    ciphertext,
                    nonce: nonce.to_vec(),
                };
                eframe::set_value(storage, eframe::APP_KEY, &encrypted_data);
            }
            Err(e) => {
                log::error!("Encryption error: {:?}", e);
            }
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("Options", |ui| {
                    egui::widgets::global_dark_light_mode_buttons(ui);
                    #[cfg(not(target_arch = "wasm32"))]
                    if ui.button("Exit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("View", |ui| {
                    if ui.button("Return to Welcome").clicked() {
                        self.current_screen = Screen::Welcome;
                    }
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            match self.current_screen {
                Screen::Welcome => {
                    ui.vertical_centered(|ui|{
                        ui.heading("Welcome to the Creighton Model Fertility Tracker!");
                        if ui.button("Enter Fertility").clicked() {
                            self.current_screen = Screen::FertilityChart;
                        }
                    });
                }
                Screen::FertilityChart => {
                    const COLUMNS_PER_ROW: usize = 35;
                    let available_width = ui.available_width();
                    let cell_size = available_width / COLUMNS_PER_ROW as f32;

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        egui::Grid::new("fertility_chart_grid")
                            .spacing(egui::Vec2::new(1.0, 1.0))
                            .min_col_width(cell_size)
                            .show(ui, |ui| {
                                for i in 1..=COLUMNS_PER_ROW {
                                    ui.label(i.to_string());
                                }
                                ui.end_row();

                                let max_day_index = self.chart_data.entries.iter().rposition(|e| e.is_some()).unwrap_or(0);
                                let mut num_rows = (max_day_index / COLUMNS_PER_ROW) + 2;
                                if num_rows == 0 {
                                    num_rows = 1;
                                }

                                if (max_day_index + 1) > num_rows * COLUMNS_PER_ROW {
                                     num_rows += 1;
                                }

                                for row_index in 0..num_rows {
                                    for col_index in 0..COLUMNS_PER_ROW {
                                        let absolute_day_index = row_index * COLUMNS_PER_ROW + col_index;

                                        let texture = if absolute_day_index < self.chart_data.entries.len() && self.chart_data.entries[absolute_day_index].is_some() {
                                            self.green_texture.as_ref()
                                        } else {
                                            self.blank_texture.as_ref()
                                        };

                                        if let Some(texture) = texture {
                                            if ui.add(egui::ImageButton::new((texture.id(), egui::vec2(cell_size, cell_size)))).clicked() {
                                                if absolute_day_index < self.chart_data.entries.len() && self.chart_data.entries[absolute_day_index].is_some() {
                                                    self.show_read_only_popup = true;
                                                    self.read_only_entry = self.chart_data.entries[absolute_day_index].clone();
                                                    self.read_only_day_index = Some(absolute_day_index);
                                                } else {
                                                    self.show_data_entry_popup = true;
                                                    self.editing_day_index = Some(absolute_day_index);

                                                    if absolute_day_index < self.chart_data.entries.len() {
                                                        if let Some(entry) = &self.chart_data.entries[absolute_day_index] {
                                                            self.editing_entry = entry.clone();
                                                        } else {
                                                            self.editing_entry = FertilityEntry {
                                                                date: format!("Day {}", absolute_day_index + 1),
                                                                ..Default::default()
                                                            };
                                                        }
                                                    } else {
                                                        self.editing_entry = FertilityEntry {
                                                            date: format!("Day {}", absolute_day_index + 1),
                                                            ..Default::default()
                                                        };
                                                    }
                                                }
                                            }
                                        } else {
                                            if ui.add(egui::Button::new(" ").min_size(egui::vec2(cell_size, cell_size))).clicked() {
                                                // Same click logic as above, in case textures are missing
                                            }
                                        }


                                        if (col_index + 1) % 7 == 0 && (col_index + 1) != COLUMNS_PER_ROW {
                                            let painter = ui.painter();
                                            let rect = ui.min_rect();
                                            let stroke = egui::Stroke::new(2.0, egui::Color32::BLACK);
                                            let start = egui::pos2(rect.right() + 2.0, rect.top());
                                            let end = egui::pos2(rect.right() + 2.0, rect.bottom());
                                            painter.line_segment([start, end], stroke);
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                }
            }
        });

        if self.show_data_entry_popup {
            log::debug!("Showing data entry popup");
            egui::Window::new("Enter Fertility Data")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .default_size([400.0, 500.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Date:");
                        ui.text_edit_singleline(&mut self.editing_entry.date);
                    });

                    ui.horizontal(|ui| {
                        ui.label("Discharge:");
                        egui::ComboBox::from_id_source("discharge_combo")
                            .selected_text(match self.editing_entry.discharge {
                                Discharge::Zero => "0",
                                Discharge::Two => "2",
                                Discharge::Four => "4",
                                Discharge::Six => "6",
                                Discharge::Eight => "8",
                                Discharge::Ten => "10",
                                _ => "Other"
                            })
                            .show_ui(ui, |ui| {
                                for discharge_type in &[
                                    Discharge::H, Discharge::M, Discharge::L, Discharge::VL,
                                    Discharge::B, Discharge::Zero, Discharge::Two, Discharge::Four,
                                    Discharge::Six, Discharge::Eight, Discharge::Ten,
                                ] {
                                    let label = match discharge_type {
                                        Discharge::Zero => "0".to_string(),
                                        Discharge::Two => "2".to_string(),
                                        Discharge::Four => "4".to_string(),
                                        Discharge::Six => "6".to_string(),
                                        Discharge::Eight => "8".to_string(),
                                        Discharge::Ten => "10".to_string(),
                                        _ => format!("{:?}", discharge_type)
                                    };
                                    if ui.selectable_value(&mut self.editing_entry.discharge, *discharge_type, label).clicked() {
                                        match self.editing_entry.discharge {
                                            Discharge::H | Discharge::M | Discharge::L | Discharge::VL | Discharge::B => {
                                                self.editing_entry.frequency = None;
                                            },
                                            _ => {}
                                        }
                                    }
                                }
                            });
                    });

                    ui.horizontal(|ui| {
                        ui.label("Descriptors:");
                        let mut c_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::C);
                        if ui.checkbox(&mut c_checked, "C").changed() {
                            if c_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::C); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::C); }
                        }
                        let mut k_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::K);
                        if ui.checkbox(&mut k_checked, "K").changed() {
                            if k_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::K); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::K); }
                        }
                        let mut l_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::L);
                        if ui.checkbox(&mut l_checked, "L").changed() {
                            if l_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::L); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::L); }
                        }
                        let mut w_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::W);
                        if ui.checkbox(&mut w_checked, "W").changed() {
                            if w_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::W); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::W); }
                        }
                        let mut b_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::B_DESC);
                        if ui.checkbox(&mut b_checked, "B").changed() {
                            if b_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::B_DESC); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::B_DESC); }
                        }
                        let mut g_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::G);
                        if ui.checkbox(&mut g_checked, "G").changed() {
                            if g_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::G); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::G); }
                        }
                        let mut p_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::P);
                        if ui.checkbox(&mut p_checked, "P").changed() {
                            if p_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::P); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::P); }
                        }
                        let mut r_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::R);
                        if ui.checkbox(&mut r_checked, "R").changed() {
                            if r_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::R); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::R); }
                        }
                        let mut y_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::Y);
                        if ui.checkbox(&mut y_checked, "Y").changed() {
                            if y_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::Y); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::Y); }
                        }
                        let mut dl_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::DL);
                        if ui.checkbox(&mut dl_checked, "DL").changed() {
                            if dl_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::DL); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::DL); }
                        }
                        let mut sl_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::SL);
                        if ui.checkbox(&mut sl_checked, "SL").changed() {
                            if sl_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::SL); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::SL); }
                        }
                        let mut wl_checked = self.editing_entry.descriptors.contains(DischargeDescriptors::WL);
                        if ui.checkbox(&mut wl_checked, "WL").changed() {
                            if wl_checked { self.editing_entry.descriptors.insert(DischargeDescriptors::WL); }
                            else { self.editing_entry.descriptors.remove(DischargeDescriptors::WL); }
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("Frequency:");
                        egui::ComboBox::from_id_source("frequency_combo")
                            .selected_text(match self.editing_entry.frequency {
                                Some(Frequency::OneX) => "1x",
                                Some(Frequency::TwoX) => "2x",
                                Some(Frequency::ThreeX) => "3x",
                                Some(Frequency::AD) => "AD",
                                None => "N/A"
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.editing_entry.frequency, Some(Frequency::OneX), "1x");
                                ui.selectable_value(&mut self.editing_entry.frequency, Some(Frequency::TwoX), "2x");
                                ui.selectable_value(&mut self.editing_entry.frequency, Some(Frequency::ThreeX), "3x");
                                ui.selectable_value(&mut self.editing_entry.frequency, Some(Frequency::AD), "AD");
                                ui.selectable_value(&mut self.editing_entry.frequency, None, "None");
                            });
                    });

                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.editing_entry.intercourse, "Intercourse");
                    });

                    ui.vertical(|ui| {
                        ui.label("Notes:");
                        ui.text_edit_multiline(&mut self.editing_entry.notes);
                    });

                    ui.separator();

                    ui.horizontal(|ui| {
                        if ui.button("Ok").clicked() {
                            log::debug!("Ok button clicked on data entry popup");
                            if let Some(idx) = self.editing_day_index {
                                if idx >= self.chart_data.entries.len() {
                                    self.chart_data.entries.resize(idx + 1, None);
                                }
                                self.chart_data.entries[idx] = Some(self.editing_entry.clone());
                            }
                            self.show_data_entry_popup = false;
                            self.editing_day_index = None;
                        }
                        if ui.button("Cancel").clicked() {
                            log::debug!("Cancel button clicked on data entry popup");
                            self.show_data_entry_popup = false;
                            self.editing_day_index = None;
                        }
                    });
                });
        }

        if self.show_read_only_popup {
            log::debug!("Showing read-only popup");
            egui::Window::new("Fertility Data")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .default_size([400.0, 500.0])
                .show(ctx, |ui| {
                    if let Some(entry) = &self.read_only_entry {
                        ui.label(format!("Date: {}", entry.date));
                        ui.label(format!("Discharge: {:?}", entry.discharge));
                        ui.label(format!("Descriptors: {:?}", entry.descriptors));
                        ui.label(format!("Frequency: {:?}", entry.frequency.map_or("N/A".to_string(), |f| format!("{:?}", f))));
                        ui.label(format!("Intercourse: {}", entry.intercourse));
                        ui.label(format!("Notes: {}", entry.notes));
                    } else {
                        ui.label("No data available.");
                    }

                    ui.separator();

                    ui.horizontal(|ui| {
                        if ui.button("Edit").clicked() {
                            log::debug!("Edit button clicked");
                            self.show_read_only_popup = false;
                            self.show_data_entry_popup = true;
                            self.editing_entry = self.read_only_entry.clone().unwrap();
                            self.editing_day_index = self.read_only_day_index;
                        }
                        if ui.button("Close").clicked() {
                            log::debug!("Close button clicked on read-only popup");
                            self.show_read_only_popup = false;
                            self.read_only_entry = None;
                            self.read_only_day_index = None;
                        }
                    });
                });
                }
            }
        }
