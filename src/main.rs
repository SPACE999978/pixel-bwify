use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use image::{imageops::FilterType, DynamicImage, GrayImage, ImageBuffer, Luma, RgbaImage};
use rfd::FileDialog;
use std::path::{Path, PathBuf};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 760.0])
            .with_min_inner_size([980.0, 640.0])
            .with_title("Pixel BWify"),
        ..Default::default()
    };

    eframe::run_native(
        "Pixel BWify",
        options,
        Box::new(|cc| Ok(Box::new(PixelApp::new(cc)))),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DitherMode {
    None,
    Bayer4,
    FloydSteinberg,
}

impl DitherMode {
    fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Bayer4 => "Bayer 4x4",
            Self::FloydSteinberg => "Floyd-Steinberg",
        }
    }
}

struct PixelSettings {
    pixel_width: u32,
    threshold: u8,
    invert: bool,
    dither: DitherMode,
    preview_scale: u32,
}

impl Default for PixelSettings {
    fn default() -> Self {
        Self {
            pixel_width: 64,
            threshold: 128,
            invert: false,
            dither: DitherMode::Bayer4,
            preview_scale: 8,
        }
    }
}

struct PixelApp {
    settings: PixelSettings,
    source_path: Option<PathBuf>,
    source_image: Option<DynamicImage>,
    processed_image: Option<RgbaImage>,
    source_texture: Option<TextureHandle>,
    output_texture: Option<TextureHandle>,
    last_error: Option<String>,
    status: String,
}

impl PixelApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            settings: PixelSettings::default(),
            source_path: None,
            source_image: None,
            processed_image: None,
            source_texture: None,
            output_texture: None,
            last_error: None,
            status: "Drop in a black-and-white image or open one.".to_string(),
        }
    }

    fn load_image(&mut self, ctx: &egui::Context, path: &Path) {
        match image::open(path) {
            Ok(img) => {
                self.source_path = Some(path.to_path_buf());
                self.status = format!("Loaded {}", path.display());
                self.last_error = None;
                self.source_image = Some(img.clone());
                self.source_texture = Some(load_texture(ctx, "source", &img));
                self.reprocess(ctx);
            }
            Err(err) => {
                self.last_error = Some(format!("Failed to load image: {err}"));
            }
        }
    }

    fn reprocess(&mut self, ctx: &egui::Context) {
        let Some(source) = self.source_image.as_ref() else { return };
        let out = pixelate_bw(source, &self.settings);
        self.output_texture = Some(load_texture_rgba(ctx, "output", &out));
        self.processed_image = Some(out);
    }

    fn save_output(&mut self) {
        let Some(img) = self.processed_image.as_ref() else {
            self.last_error = Some("Nothing to save yet.".to_string());
            return;
        };

        let suggested = self
            .source_path
            .as_ref()
            .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_string()))
            .map(|name| format!("{name}-pixel-bw.png"))
            .unwrap_or_else(|| "pixel-bw-output.png".to_string());

        if let Some(path) = FileDialog::new().set_file_name(&suggested).save_file() {
            match img.save(&path) {
                Ok(_) => {
                    self.status = format!("Saved {}", path.display());
                    self.last_error = None;
                }
                Err(err) => {
                    self.last_error = Some(format!("Failed to save image: {err}"));
                }
            }
        }
    }

    fn handle_drop(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(file) = dropped.into_iter().find_map(|f| f.path) {
            self.load_image(ctx, &file);
        }
    }
}

impl eframe::App for PixelApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_drop(ctx);

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open image").clicked() {
                    if let Some(path) = FileDialog::new()
                        .add_filter("images", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                    {
                        self.load_image(ctx, &path);
                    }
                }

                if ui
                    .add_enabled(self.processed_image.is_some(), egui::Button::new("Save output"))
                    .clicked()
                {
                    self.save_output();
                }

                ui.separator();
                ui.label(&self.status);
            });
        });

        egui::SidePanel::left("controls")
            .resizable(false)
            .default_width(300.0)
            .show(ctx, |ui| {
                ui.heading("Controls");
                ui.label("Turn fuzzy fake pixel art into real crisp 1-bit output.");
                ui.add_space(8.0);

                let mut changed = false;
                changed |= ui
                    .add(egui::Slider::new(&mut self.settings.pixel_width, 8..=256).text("Pixel width"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.settings.threshold, 0..=255).text("Threshold"))
                    .changed();
                changed |= ui.checkbox(&mut self.settings.invert, "Invert black/white").changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.settings.preview_scale, 1..=24).text("Preview scale"))
                    .changed();

                ui.add_space(8.0);
                ui.label("Dither mode");
                for mode in [DitherMode::None, DitherMode::Bayer4, DitherMode::FloydSteinberg] {
                    changed |= ui.radio_value(&mut self.settings.dither, mode, mode.label()).changed();
                }

                ui.add_space(12.0);
                if ui.button("Reprocess").clicked() {
                    changed = true;
                }

                if changed {
                    self.reprocess(ctx);
                }

                ui.separator();
                ui.label("Tips");
                ui.small("• Lower pixel width = chunkier sprite look");
                ui.small("• Bayer gives nice retro structure");
                ui.small("• Floyd-Steinberg is rougher and more organic");
                ui.small("• Drag-and-drop an image anywhere into the window");

                if let Some(path) = &self.source_path {
                    ui.separator();
                    ui.label("Source");
                    ui.small(path.display().to_string());
                }

                if let Some(err) = &self.last_error {
                    ui.separator();
                    ui.colored_label(egui::Color32::from_rgb(220, 80, 80), err);
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.columns(2, |columns| {
                columns[0].heading("Original");
                columns[1].heading("Pixel output");

                if let Some(tex) = &self.source_texture {
                    let size = fit_size(tex.size_vec2(), columns[0].available_size());
                    columns[0].image((tex.id(), size));
                } else {
                    columns[0].label("No image loaded.");
                }

                if let Some(tex) = &self.output_texture {
                    let size = tex.size_vec2();
                    let scaled = egui::vec2(size.x * self.settings.preview_scale as f32, size.y * self.settings.preview_scale as f32);
                    let fitted = fit_size(scaled, columns[1].available_size());
                    columns[1].image((tex.id(), fitted));
                } else {
                    columns[1].label("Output will appear here.");
                }
            });
        });
    }
}

fn fit_size(size: egui::Vec2, available: egui::Vec2) -> egui::Vec2 {
    if size.x <= 0.0 || size.y <= 0.0 {
        return egui::vec2(0.0, 0.0);
    }
    let scale = (available.x / size.x).min(available.y / size.y).min(1.0);
    egui::vec2(size.x * scale, size.y * scale)
}

fn load_texture(ctx: &egui::Context, name: &str, img: &DynamicImage) -> TextureHandle {
    let rgba = img.to_rgba8();
    load_texture_rgba(ctx, name, &rgba)
}

fn load_texture_rgba(ctx: &egui::Context, name: &str, rgba: &RgbaImage) -> TextureHandle {
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    ctx.load_texture(name.to_owned(), color_image, TextureOptions::NEAREST)
}

fn pixelate_bw(source: &DynamicImage, settings: &PixelSettings) -> RgbaImage {
    let gray = source.to_luma8();
    let (w, h) = gray.dimensions();
    let target_w = settings.pixel_width.max(1).min(w.max(1));
    let aspect = h as f32 / w.max(1) as f32;
    let target_h = ((target_w as f32 * aspect).round() as u32).max(1);

    let small = image::imageops::resize(&gray, target_w, target_h, FilterType::Triangle);
    let processed = match settings.dither {
        DitherMode::None => threshold_image(&small, settings.threshold, settings.invert),
        DitherMode::Bayer4 => bayer_dither(&small, settings.threshold, settings.invert),
        DitherMode::FloydSteinberg => floyd_steinberg(&small, settings.threshold, settings.invert),
    };

    let mut rgba_small = RgbaImage::new(processed.width(), processed.height());
    for (x, y, p) in processed.enumerate_pixels() {
        let v = p[0];
        rgba_small.put_pixel(x, y, image::Rgba([v, v, v, 255]));
    }
    rgba_small
}

fn threshold_image(img: &GrayImage, threshold: u8, invert: bool) -> GrayImage {
    ImageBuffer::from_fn(img.width(), img.height(), |x, y| {
        let mut v = if img.get_pixel(x, y)[0] >= threshold { 255 } else { 0 };
        if invert {
            v = 255 - v;
        }
        Luma([v])
    })
}

fn bayer_dither(img: &GrayImage, threshold: u8, invert: bool) -> GrayImage {
    const BAYER_4: [[u8; 4]; 4] = [
        [0, 8, 2, 10],
        [12, 4, 14, 6],
        [3, 11, 1, 9],
        [15, 7, 13, 5],
    ];

    ImageBuffer::from_fn(img.width(), img.height(), |x, y| {
        let base = img.get_pixel(x, y)[0] as i16;
        let offset = (BAYER_4[(y % 4) as usize][(x % 4) as usize] as i16 * 16) - 120;
        let adjusted = (base + offset).clamp(0, 255) as u8;
        let mut v = if adjusted >= threshold { 255 } else { 0 };
        if invert {
            v = 255 - v;
        }
        Luma([v])
    })
}

fn floyd_steinberg(img: &GrayImage, threshold: u8, invert: bool) -> GrayImage {
    let (w, h) = img.dimensions();
    let mut data: Vec<f32> = img.pixels().map(|p| p[0] as f32).collect();

    for y in 0..h as usize {
        for x in 0..w as usize {
            let idx = y * w as usize + x;
            let old = data[idx];
            let new = if old >= threshold as f32 { 255.0 } else { 0.0 };
            let err = old - new;
            data[idx] = new;

            spread_error(&mut data, w as usize, h as usize, x + 1, y, err * 7.0 / 16.0);
            if x > 0 {
                spread_error(&mut data, w as usize, h as usize, x - 1, y + 1, err * 3.0 / 16.0);
            }
            spread_error(&mut data, w as usize, h as usize, x, y + 1, err * 5.0 / 16.0);
            spread_error(&mut data, w as usize, h as usize, x + 1, y + 1, err * 1.0 / 16.0);
        }
    }

    ImageBuffer::from_fn(w, h, |x, y| {
        let idx = y as usize * w as usize + x as usize;
        let mut v = data[idx].clamp(0.0, 255.0) as u8;
        if invert {
            v = 255 - v;
        }
        Luma([v])
    })
}

fn spread_error(data: &mut [f32], w: usize, h: usize, x: usize, y: usize, value: f32) {
    if x >= w || y >= h {
        return;
    }
    let idx = y * w + x;
    data[idx] += value;
}
