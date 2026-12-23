//! Bake the lettering once for all floors. Geometry only holds material handles,
//! including during a stair transition when two floors are visible.
use crate::model::building::{Building, Level, Room, hex_to_srgb};
use crate::model::traversal::Mouth;
use crate::world::monitor::glyph;
use bevy::prelude::*;

type Ink = [u8; 3];
const WHITE: Ink = [247, 244, 224];
const GRAPHITE: Ink = [12, 21, 32];

/// Each floor has its own trim colour and companion caption. The department
/// name and code always come from the same floor table as the HUD.
fn identity(code: &str) -> (Ink, &'static str) {
    match code {
        "S2" => ([250, 190, 92], "EXECUTIVE COUNCIL"),
        "S1" => ([146, 196, 255], "ARCHITECTURE BOARD"),
        "T2" => ([248, 146, 119], "PORTFOLIO OFFICES"),
        "T1" => ([197, 165, 255], "KATA MANAGEMENT"),
        "O2" => ([88, 215, 191], "SERVICE DELIVERY"),
        "O1" => ([251, 98, 144], "TEAM WORKSPACES"),
        "B1" => ([89, 209, 250], "APPLICATION RUNTIME"),
        "B2" => ([144, 233, 138], "CLUSTER OPERATIONS"),
        "B3" => ([255, 146, 75], "PHYSICAL RESOURCES"),
        _ => (WHITE, "CONVEYOR"),
    }
}

struct Panel {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Panel {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: [GRAPHITE[0], GRAPHITE[1], GRAPHITE[2], 255].repeat(width * height),
        }
    }
    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, colour: Ink) {
        for row in y..(y + h).min(self.height) {
            for col in x..(x + w).min(self.width) {
                let i = (row * self.width + col) * 4;
                self.pixels[i..i + 3].copy_from_slice(&colour);
            }
        }
    }
    fn text(&mut self, x: usize, y: usize, size: usize, line: &str, colour: Ink) {
        for (i, c) in line.bytes().enumerate() {
            for (dx, bits) in glyph(c.to_ascii_uppercase()).into_iter().enumerate() {
                for dy in 0..7 {
                    if bits & (1 << dy) != 0 {
                        self.rect(x + (6 * i + dx) * size, y + dy * size, size, size, colour);
                    }
                }
            }
        }
    }
    fn department(level: &Level, accent: Ink, caption: &str) -> Self {
        let mut panel = Self::new(384, 128);
        panel.rect(0, 0, 384, 4, accent);
        panel.rect(10, 14, 106, 100, accent);
        panel.text(19, 36, 8, &level.code, GRAPHITE);
        panel.text(132, 18, 2, caption, accent);
        let (first, second) = level
            .name
            .split_once(" & ")
            .or_else(|| level.name.rsplit_once(' '))
            .unwrap_or((&level.name, ""));
        panel.text(132, 49, 3, first, WHITE);
        panel.text(132, 82, 3, second, WHITE);
        panel
    }
    fn header(line: &str, accent: Ink) -> Self {
        let mut panel = Self::new(256, 40);
        let scale = if line.len() <= 13 { 3 } else { 2 };
        let left = 256usize.saturating_sub((line.len() * 6).saturating_sub(1) * scale) / 2;
        panel.rect(0, 0, 6, 40, accent);
        panel.rect(250, 0, 6, 40, accent);
        panel.text(left, (40 - scale * 7) / 2, scale, line, WHITE);
        panel
    }
    fn bake(
        self,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        let texture = images.add(super::image(
            self.width as u32,
            self.height as u32,
            self.pixels,
            true,
            false,
        ));
        materials.add(StandardMaterial {
            base_color_texture: Some(texture),
            unlit: true,
            ..default()
        })
    }
}

pub(in crate::building) struct FloorSigns {
    pub department: Handle<StandardMaterial>,
    pub lift: Handle<StandardMaterial>,
    pub up: Option<Handle<StandardMaterial>>,
    pub down: Option<Handle<StandardMaterial>>,
    pub trim: Handle<StandardMaterial>,
}

impl FloorSigns {
    pub(super) fn build(
        building: &Building,
        level: &Level,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let (accent, caption) = identity(&level.code);
        let colour = Color::srgb_u8(accent[0], accent[1], accent[2]);
        let trim = materials.add(StandardMaterial {
            base_color: colour,
            emissive: colour.to_linear() * 1.25,
            ..default()
        });
        let department = Panel::department(level, accent, caption).bake(images, materials);
        let lift = Panel::header(&format!("{}   LIFT", level.code), accent).bake(images, materials);
        let mut stair = |mouth, direction: &str| {
            let flight = building.stairs.flight(level.index, mouth)?;
            let other = building.level(flight.other(level.index))?;
            Some(
                Panel::header(&format!("STAIRS {direction} {}", other.code), accent)
                    .bake(images, materials),
            )
        };
        Self {
            trim,
            department,
            lift,
            up: stair(Mouth::Lower, "UP"),
            down: stair(Mouth::Upper, "DOWN"),
        }
    }

    pub(super) fn image_count(&self) -> usize {
        2 + usize::from(self.up.is_some()) + usize::from(self.down.is_some())
    }
}

pub(super) fn zone(
    label: &str,
    colour: &str,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let accent = hex_to_srgb(colour)
        .unwrap_or([1.; 3])
        .map(|v| (v * 255.) as u8);
    Panel::header(label, accent).bake(images, materials)
}

/// A printed field notebook. The cover and owner come from the physical
/// station, with unfilled observation lines so no tenant activity is implied.
pub(super) fn notebook(
    room: &Room,
    building: &Building,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let mut page = Panel::new(128, 176);
    let accent = building
        .zone(&room.zone)
        .and_then(|zone| hex_to_srgb(&zone.colour))
        .unwrap_or([1.; 3])
        .map(|v| (v * 255.) as u8);
    page.rect(0, 0, 128, 176, WHITE);
    page.rect(0, 0, 128, 28, GRAPHITE);
    page.rect(0, 0, 6, 28, accent);
    page.text(12, 7, 2, "GEMBA", WHITE);
    page.text(80, 10, 1, "NOTES", accent);
    page.text(10, 36, 1, &room.agent, GRAPHITE);
    page.rect(9, 49, 109, 3, accent);
    for row in 0..7 {
        let y = 63 + row * 14;
        page.rect(9, y, 6, 6, [92, 104, 119]);
        page.rect(10, y + 1, 4, 4, WHITE);
        page.rect(21, y + 5, 96, 1, [155, 165, 170]);
    }
    page.rect(9, 167, 108, 2, GRAPHITE);
    let texture = images.add(super::image(128, 176, page.pixels, true, false));
    materials.add(StandardMaterial {
        base_color_texture: Some(texture),
        perceptual_roughness: 0.9,
        ..default()
    })
}

/// Room briefs use the authored directory only. Live activity belongs in
/// the authenticated workstation, never in the shared material library.
pub(super) fn brief(
    room: &Room,
    building: &Building,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let code = building
        .level(room.level)
        .map_or("", |level| level.code.as_str());
    let accent = identity(code).0;
    let mut panel = Panel::new(340, 300);
    panel.rect(0, 0, 340, 5, accent);
    panel.rect(16, 16, 36, 24, accent);
    panel.text(23, 21, 2, code, GRAPHITE);
    panel.text(64, 21, 2, "STATION BRIEF", accent);
    // Word wrap the title and assignment into their own blocks.
    let mut block = |start, size, line: &str, ink| {
        let mut x = 16;
        let mut y = start;
        for word in line.split_whitespace() {
            if x + word.len() * 6 * size > 326 {
                y += 9 * size;
                x = 16;
            }
            panel.text(x, y, size, word, ink);
            x += (word.len() + 1) * 6 * size;
        }
    };
    block(54, 3, &room.label.replace('·', "-"), WHITE);
    block(150, 2, &room.task.replace([',', '.'], ""), [186, 205, 221]);
    panel.rect(0, 248, 340, 52, [32, 45, 59]);
    panel.rect(16, 260, 5, 28, accent);
    panel.text(34, 264, 3, &room.agent, WHITE);
    panel.bake(images, materials)
}

/// A directory in the moving car, shared by every lift. Its stops and colours
/// agree with the landing signs even while the cabin passes between floors.
pub(super) fn cabin_directory(
    building: &Building,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let mut panel = Panel::new(340, 310);
    panel.text(14, 14, 3, "CONVEYOR", WHITE);
    panel.text(196, 20, 2, "DIRECTORY", WHITE);
    for (i, floor) in building.levels.iter().enumerate() {
        let y = 48 + i * 28;
        let (accent, title) = identity(&floor.code);
        panel.rect(14, y, 40, 22, accent);
        panel.text(23, y + 4, 2, &floor.code, GRAPHITE);
        panel.text(70, y + 4, 2, title, WHITE);
    }
    panel.bake(images, materials)
}

/// A pair of letterpress city panoramas flanking the main sign. Layered
/// silhouettes, lit windows and railway viaducts are printed into the same
/// mipmapped surface so the windows stay stable when seen across the lobby.
pub(super) fn skyline(
    edition: usize,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let (horizon, city, sun) = [
        ([253, 124, 94], [126, 49, 85], [255, 227, 144]),
        ([64, 202, 199], [39, 87, 127], [249, 213, 168]),
        ([184, 113, 193], [78, 50, 123], [255, 167, 122]),
    ][edition];
    let mut panel = Panel::new(512, 192);
    let mix = |a: Ink, b: Ink, f: f32| {
        std::array::from_fn(|i| (a[i] as f32 * (1. - f) + b[i] as f32 * f) as u8)
    };
    let centre = [130, 365, 288][edition];
    for y in 0..192 {
        let colour = mix(GRAPHITE, horizon, (y as f32 / 116.).min(1.));
        panel.rect(0, y, 512, 1, colour);
        let half = (42_f32.powi(2) - (y as f32 - 69.).powi(2)).max(0.).sqrt() as usize;
        if half > 0 && (y < 76 || y % 6 > 0) {
            panel.rect(centre - half, y, 2 * half, 1, sun);
        }
    }
    let mut seed = edition as u32 + 100;
    let mut roll = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 14) as usize % n
    };
    for (layer, ink) in [mix(city, horizon, 0.36), city, GRAPHITE]
        .into_iter()
        .enumerate()
    {
        let mut x = 0;
        while x < 512 {
            let w = 9 + layer * 5 + roll(19);
            let roof = 52 + layer * 23 + roll(65);
            panel.rect(x, roof, w, 192 - roof, ink);
            panel.rect(x, roof, w / 4, 192 - roof, mix(ink, horizon, 0.21));
            if roll(4) == 0 {
                panel.rect(x + w / 2, roof - 16, 1, 16, ink);
                panel.rect(x + w / 4, roof - 4, w / 2, 4, ink);
            }
            if layer > 0 {
                for col in (x + w / 4 + 2..x + w - 2).step_by(5) {
                    for row in (roof + 5..176).step_by(7) {
                        if roll(4) == 0 {
                            panel.rect(col, row, 3, 2, sun);
                        }
                    }
                }
            }
            x += w + roll(4);
        }
    }
    for x in 0..512 {
        let y = (161. + 11. * (x as f32 * 0.012 + edition as f32).sin()) as usize;
        panel.rect(x, y, 1, 9, GRAPHITE);
        panel.rect(x, y + 1, 1, 2, horizon);
        if x % 42 == 0 {
            panel.rect(x, y + 8, 4, 32, GRAPHITE);
        }
    }
    panel.bake(images, materials)
}
