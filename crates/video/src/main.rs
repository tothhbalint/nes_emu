use emulator_core::nes::Nes;
use emulator_core::ppu::FrameBuffer;
use std::time::{Duration, Instant};

fn write_rgba(nes: &Nes, out: &mut [u8]) {
    let fb = nes.frame();

    let mut i = 0;
    for row in fb.iter() {
        for &index in row.iter() {
            let [r, g, b] = debug_color(index);
            out[i] = r;
            out[i + 1] = g;
            out[i + 2] = b;
            out[i + 3] = 0xFF;
            i += 4;
        }
    }
}

pub const NES_PALETTE: [[u8; 3]; 64] = [
    // $00-$0F
    [0x57, 0x57, 0x57],
    [0x00, 0x0C, 0x8E],
    [0x08, 0x00, 0xA6],
    [0x34, 0x00, 0x96],
    [0x55, 0x00, 0x61],
    [0x63, 0x00, 0x15],
    [0x5A, 0x00, 0x00],
    [0x3C, 0x0E, 0x00],
    [0x11, 0x28, 0x00],
    [0x00, 0x3B, 0x00],
    [0x00, 0x42, 0x00],
    [0x00, 0x3A, 0x05],
    [0x00, 0x26, 0x52],
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00],
    // $10-$1F
    [0xA5, 0xA5, 0xA5],
    [0x00, 0x41, 0xD9],
    [0x2F, 0x1E, 0xFF],
    [0x67, 0x04, 0xF2],
    [0x94, 0x00, 0xB4],
    [0xAA, 0x00, 0x57],
    [0xA3, 0x18, 0x00],
    [0x80, 0x39, 0x00],
    [0x4B, 0x5B, 0x00],
    [0x13, 0x76, 0x00],
    [0x00, 0x81, 0x00],
    [0x00, 0x79, 0x23],
    [0x00, 0x62, 0x88],
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00],
    // $20-$2F
    [0xFF, 0xFF, 0xFF],
    [0x4A, 0x9F, 0xFF],
    [0x79, 0x7E, 0xFF],
    [0xAF, 0x63, 0xFF],
    [0xDD, 0x55, 0xFF],
    [0xF7, 0x57, 0xC2],
    [0xF7, 0x6A, 0x63],
    [0xDC, 0x88, 0x10],
    [0xAE, 0xA9, 0x00],
    [0x78, 0xC4, 0x00],
    [0x4A, 0xD2, 0x11],
    [0x2F, 0xCF, 0x64],
    [0x2F, 0xBD, 0xC4],
    [0x41, 0x41, 0x41],
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00],
    // $30-$3F
    [0xFF, 0xFF, 0xFF],
    [0xB9, 0xDD, 0xFF],
    [0xCA, 0xD1, 0xFF],
    [0xDE, 0xC6, 0xFF],
    [0xF0, 0xC0, 0xFF],
    [0xFC, 0xC0, 0xEE],
    [0xFD, 0xC6, 0xCA],
    [0xF5, 0xD0, 0xAA],
    [0xE4, 0xDD, 0x95],
    [0xD0, 0xE8, 0x92],
    [0xBD, 0xEE, 0xA2],
    [0xB2, 0xEE, 0xC0],
    [0xB0, 0xE8, 0xE3],
    [0xB3, 0xB3, 0xB3],
    [0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00],
];

const WIDTH: usize = 256;
const HEIGHT: usize = 240;
const SCALE: usize = 3;

const GRAY: [u8; WIDTH * HEIGHT] = [0x55; WIDTH * HEIGHT];

/// Placeholder until the real 64-entry 2C02 palette goes in.
fn debug_color(index: u8) -> [u8; 3] {
    NES_PALETTE[(index & 0x3F) as usize]
}

pub struct GameView {
    texture: Option<egui::TextureHandle>,
    rgba: Vec<u8>,
}

impl GameView {
    pub fn new() -> Self {
        Self {
            texture: None,
            rgba: vec![0; WIDTH * HEIGHT * 4],
        }
    }

    pub fn update(&mut self, ctx: &egui::Context, nes: &Nes) {
        write_rgba(nes, &mut self.rgba);

        let image = egui::ColorImage::from_rgba_unmultiplied([WIDTH, HEIGHT], &self.rgba);

        match &mut self.texture {
            Some(texture) => {
                texture.set(image, egui::TextureOptions::NEAREST);
            }
            None => {
                self.texture =
                    Some(ctx.load_texture("nes-frame", image, egui::TextureOptions::NEAREST));
            }
        }
    }

    pub fn show(&self, ui: &mut egui::Ui) {
        let Some(texture) = &self.texture else {
            return;
        };

        let available = ui.available_size();
        let source = egui::vec2(WIDTH as f32, HEIGHT as f32);
        let scale = (available.x / source.x).min(available.y / source.y);
        let size = source * scale;

        let rect = egui::Rect::from_center_size(ui.max_rect().center(), size);
        ui.put(
            rect,
            egui::Image::new((texture.id(), size)).fit_to_exact_size(size),
        );
    }
}

struct EguiApp {
    nes: Nes,
    view: GameView,
    running: bool,
    accumulator: f64,
    last_time: Instant,
    dirty: bool,
}

impl EguiApp {
    fn new(cc: &eframe::CreationContext<'_>, nes: Nes) -> Self {
        Self {
            nes,
            view: GameView::new(),
            running: true,
            accumulator: 0.0,
            last_time: Instant::now(),
            dirty: true,
        }
    }
}

impl eframe::App for EguiApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now - self.last_time;
        self.last_time = now;

        if !self.running {
            return;
        }

        const FRAME_TIME: f64 = 1.0 / 60.0988; // NTSC
        self.accumulator = (self.accumulator + dt.as_secs_f64()).min(FRAME_TIME * 4.0);

        let mut ran = 0;
        while self.accumulator >= FRAME_TIME && ran < 4 {
            self.nes.run_frame();
            self.accumulator -= FRAME_TIME;
            ran += 1;
            self.dirty = true;
        }

        ctx.request_repaint_after(Duration::from_secs_f64(FRAME_TIME));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.dirty {
            self.view.update(ui.ctx(), &self.nes);
            self.dirty = false;
        }

        self.view.show(ui);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: emulator <rom.nes>")?;

    let mut nes = Nes::new();
    nes.load_cart(path)?;

    let native_options = eframe::NativeOptions {
        viewport: (egui::ViewportBuilder::default()
            .with_title("NES")
            .with_inner_size([(WIDTH * SCALE) as f32, (HEIGHT * SCALE) as f32])
            .with_min_inner_size([WIDTH as f32, HEIGHT as f32])
            .with_resizable(true)),
        centered: (true),
        ..Default::default()
    };

    eframe::run_native(
        "Nes",
        native_options,
        Box::new(|cc| Ok(Box::new(EguiApp::new(cc, nes)))),
    )?;

    Ok(())
}
