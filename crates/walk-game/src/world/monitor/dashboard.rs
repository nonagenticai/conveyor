//! Low-resolution instrument faces. Artwork identifies a workspace, never
//! an invented measurement. The last line is reserved for the shared job read.
use crate::{
    building::{StationKind, workstations},
    model::building::Room,
};

type Ink = [u8; 3];
const WHITE: Ink = [245, 249, 246];
const SILVER: Ink = [173, 197, 216];
const NIGHT: Ink = [8, 15, 30];
const GOLD: Ink = [255, 195, 91];
const CORAL: Ink = [255, 101, 133];
const MINT: Ink = [78, 239, 191];
const LILAC: Ink = [187, 153, 255];
const SKY: Ink = [90, 197, 255];

fn mix(a: Ink, b: Ink, t: u16) -> Ink {
    std::array::from_fn(|i| ((u16::from(a[i]) * (100 - t) + u16::from(b[i]) * t) / 100) as u8)
}

pub(super) struct Art {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Art {
    fn new(width: u32, height: u32, accent: Ink) -> Self {
        let mut art = Self {
            width,
            height,
            pixels: [0, 0, 0, 255].repeat((width * height) as usize),
        };
        for y in 0..height {
            let colour = mix(NIGHT, accent, (17 * (height - y) / height) as u16);
            art.rect(0, y as i32, width as i32, 1, colour);
        }
        art
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, colour: Ink) {
        for row in y.max(0)..(y + h).min(self.height as i32) {
            for col in x.max(0)..(x + w).min(self.width as i32) {
                let i = (row as usize * self.width as usize + col as usize) * 4;
                self.pixels[i..i + 3].copy_from_slice(&colour);
            }
        }
    }

    fn circle(&mut self, x: i32, y: i32, radius: i32, colour: Ink) {
        for dy in -radius..=radius {
            let extent = ((radius * radius - dy * dy) as f32).sqrt() as i32;
            self.rect(x - extent, y + dy, extent * 2 + 1, 1, colour);
        }
    }

    fn stroke(&mut self, points: &[(i32, i32)], width: i32, colour: Ink) {
        for segment in points.windows(2) {
            let (x, y) = segment[0];
            let (dx, dy) = (segment[1].0 - x, segment[1].1 - y);
            let steps = dx.abs().max(dy.abs()).max(1);
            for i in 0..=steps {
                self.rect(
                    x + dx * i / steps - width / 2,
                    y + dy * i / steps - width / 2,
                    width,
                    width,
                    colour,
                );
            }
        }
    }

    fn text(&mut self, x: i32, y: i32, size: i32, line: &str, colour: Ink) {
        for (i, c) in line
            .chars()
            .take(((self.width as i32 - x) / (6 * size)) as usize)
            .enumerate()
        {
            let c = match c {
                '·' | '—' | '–' | '_' => b'-',
                c if c.is_ascii() => c.to_ascii_uppercase() as u8,
                _ => b' ',
            };
            for (dx, bits) in super::glyph(c).into_iter().enumerate() {
                for dy in 0..7 {
                    if bits & (1 << dy) != 0 {
                        self.rect(
                            x + (i as i32 * 6 + dx as i32) * size,
                            y + dy * size,
                            size,
                            size,
                            colour,
                        );
                    }
                }
            }
        }
    }

    /// Keep long programme and work-package titles inside their column.
    fn block(&mut self, x: i32, y: i32, size: i32, rows: i32, text: &str, colour: Ink) {
        let mut size = size;
        let width = loop {
            let width = ((self.width as i32 - x - 12) / (6 * size)) as usize;
            let (mut count, mut length) = (1, 0);
            for word in text.split_whitespace() {
                let n = word.chars().count();
                if n > width {
                    count = rows + 1;
                    break;
                }
                if length + n > width {
                    count += 1;
                    length = 0;
                }
                length += n + 1;
            }
            if count <= rows || size <= 2 {
                break width;
            }
            size -= 1;
        };
        let mut line = String::new();
        let mut row = 0;
        for word in text.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
                self.text(x, y + row * size * 10, size, &line, colour);
                row += 1;
                if row == rows {
                    return;
                }
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.extend(word.chars().take(width));
        }
        self.text(x, y + row * size * 10, size, &line, colour);
    }
}

#[derive(Clone, Copy)]
enum Symbol {
    People,
    Blueprint,
    Research,
    Shield,
    Camera,
    Terminal,
    Scales,
    Compass,
    Disk,
    Dispatch,
    Meeting,
    Process,
    Review,
    Circuit,
}

impl Symbol {
    fn for_room(room: &Room) -> (Self, Ink, &'static str) {
        use Symbol::*;
        match room.id.as_str() {
            id if id.starts_with("project:") => (Blueprint, SKY, "Project"),
            id if id.starts_with("programme:") => (Process, LILAC, "Programme"),
            id if id.starts_with("portfolio:") => (Compass, GOLD, "Portfolio"),
            id if id.starts_with("position:") => (People, MINT, "Position"),
            "disk" => (Disk, SKY, "Storage"),
            "host" | "node" | "pod" | "ns" => (Circuit, MINT, "Infrastructure"),
            "op3" | "it0" => (Shield, MINT, "Security"),
            "lead8" => (Scales, GOLD, "Legal"),
            "customer" => (People, CORAL, "Customer"),
            "team2" => (Terminal, SKY, "Engineering"),
            "op9" => (Blueprint, LILAC, "Design"),
            "lead2" | "staff2" | "team1" | "cellWP-103" => (Camera, CORAL, "Studio"),
            "op6" | "it3" => (Circuit, SKY, "Telemetry"),
            "op4" | "it1" => (Shield, CORAL, "Incidents"),
            "team0" | "research" | "project0" | "cellWP-101" => (Research, GOLD, "Research"),
            "board" => (Meeting, LILAC, "Architecture"),
            _ if room.kind == "council" => (Meeting, GOLD, "Council"),
            _ => match workstations::destination(&room.id) {
                Some("/measure/usage" | "/metering") => (Scales, GOLD, "Finance"),
                Some("/organisation/chart" | "/agents") => (People, MINT, "People"),
                Some("/design/models" | "/design/requirements" | "/architecture") => {
                    (Blueprint, LILAC, "Design")
                }
                Some("/operations" | "/platform") => (Terminal, MINT, "Platform"),
                Some("/jobs" | "/runs" | "/execution") => (Dispatch, GOLD, "Execution"),
                Some("/approvals" | "/procedures" | "/feedback") => (Review, MINT, "Review"),
                Some("/boards" | "/build/process-map") => (Process, SKY, "Flow"),
                Some("/evals" | "/evals/benchmarks") => (Research, LILAC, "Kata"),
                Some("/plan" | "/portfolio" | "/programme" | "/documents") => {
                    (Compass, CORAL, "Planning")
                }
                _ => (Compass, SKY, "Workspace"),
            },
        }
    }

    /// Draw each emblem in the same 80-pixel optical box. Open shapes and
    /// broad strokes stay recognisable when the camera is across the aisle.
    fn draw(self, art: &mut Art, x: i32, y: i32, ink: Ink) {
        use Symbol::*;
        let shade = mix(NIGHT, ink, 20);
        art.circle(x, y, 39, shade);
        art.circle(x, y, 36, NIGHT);
        match self {
            People => {
                for (dx, dy, c) in [(-18, 3, ink), (18, 3, ink), (0, -3, WHITE)] {
                    art.circle(x + dx, y + dy - 9, 7, c);
                    art.stroke(
                        &[
                            (x + dx - 9, y + dy + 13),
                            (x + dx - 7, y + dy + 5),
                            (x + dx, y + dy + 2),
                            (x + dx + 7, y + dy + 5),
                            (x + dx + 9, y + dy + 13),
                        ],
                        4,
                        c,
                    );
                }
            }
            Blueprint => {
                for dy in [-12, 0, 12] {
                    let c = if dy < 0 { WHITE } else { ink };
                    art.stroke(
                        &[(x - 24, y + dy), (x, y + dy + 12), (x + 24, y + dy)],
                        4,
                        c,
                    );
                }
                art.stroke(&[(x - 24, y - 12), (x, y - 24), (x + 24, y - 12)], 4, WHITE);
            }
            Research => {
                art.stroke(&[(x - 12, y - 22), (x + 12, y - 22)], 4, WHITE);
                art.stroke(
                    &[
                        (x - 7, y - 21),
                        (x - 7, y - 5),
                        (x - 21, y + 18),
                        (x + 21, y + 18),
                        (x + 7, y - 5),
                        (x + 7, y - 21),
                    ],
                    4,
                    ink,
                );
                art.stroke(&[(x - 13, y + 8), (x + 13, y + 8)], 5, ink);
                art.circle(x - 2, y - 2, 3, WHITE);
            }
            Shield | Review => {
                if matches!(self, Shield) {
                    art.stroke(
                        &[
                            (x, y - 25),
                            (x + 21, y - 17),
                            (x + 18, y + 8),
                            (x, y + 24),
                            (x - 18, y + 8),
                            (x - 21, y - 17),
                            (x, y - 25),
                        ],
                        4,
                        ink,
                    );
                } else {
                    art.circle(x, y, 25, ink);
                    art.circle(x, y, 21, NIGHT);
                }
                art.stroke(&[(x - 10, y), (x - 2, y + 7), (x + 10, y - 8)], 5, WHITE);
            }
            Camera => {
                art.rect(x - 24, y - 14, 48, 32, ink);
                art.rect(x - 13, y - 20, 20, 7, ink);
                art.circle(x, y + 2, 13, NIGHT);
                art.circle(x, y + 2, 8, WHITE);
                art.circle(x + 2, y, 5, ink);
            }
            Terminal => {
                art.stroke(&[(x - 20, y - 12), (x - 6, y), (x - 20, y + 12)], 6, WHITE);
                art.rect(x, y + 10, 23, 5, ink);
            }
            Scales => {
                art.stroke(&[(x, y - 22), (x, y + 21)], 4, WHITE);
                art.rect(x - 11, y + 20, 22, 4, WHITE);
                art.rect(x - 21, y - 15, 42, 4, ink);
                for dx in [-16, 16] {
                    art.stroke(
                        &[
                            (x + dx, y - 12),
                            (x + dx - 8, y + 7),
                            (x + dx + 8, y + 7),
                            (x + dx, y - 12),
                        ],
                        3,
                        ink,
                    );
                }
            }
            Compass => {
                art.circle(x, y, 27, ink);
                art.circle(x, y, 24, NIGHT);
                art.stroke(
                    &[
                        (x - 15, y + 15),
                        (x - 5, y - 5),
                        (x + 15, y - 15),
                        (x + 5, y + 5),
                        (x - 15, y + 15),
                    ],
                    4,
                    WHITE,
                );
                art.circle(x, y, 4, ink);
            }
            Disk => {
                for dy in [-16, 0, 16] {
                    art.rect(x - 20, y + dy - 6, 40, 12, ink);
                    art.circle(x - 12, y + dy, 3, NIGHT);
                    art.rect(x + 1, y + dy - 2, 13, 4, NIGHT);
                }
            }
            Dispatch => {
                for dx in [-10, 9] {
                    art.stroke(
                        &[(x + dx - 7, y - 16), (x + dx + 7, y), (x + dx - 7, y + 16)],
                        6,
                        if dx < 0 { ink } else { WHITE },
                    );
                }
            }
            Meeting => {
                art.circle(x, y, 14, ink);
                art.circle(x, y, 10, NIGHT);
                for (dx, dy) in [
                    (0, -24),
                    (20, -12),
                    (20, 12),
                    (0, 24),
                    (-20, 12),
                    (-20, -12),
                ] {
                    art.circle(x + dx, y + dy, 5, WHITE);
                }
            }
            Process => {
                art.stroke(
                    &[(x - 21, y + 13), (x, y + 13), (x, y - 13), (x + 21, y - 13)],
                    4,
                    ink,
                );
                for (dx, dy) in [(-21, 13), (21, -13)] {
                    art.circle(x + dx, y + dy, 7, WHITE);
                    art.circle(x + dx, y + dy, 3, NIGHT);
                }
            }
            Circuit => {
                for d in [-12, 0, 12] {
                    art.rect(x - 25, y + d - 2, 50, 4, ink);
                    art.rect(x + d - 2, y - 25, 4, 50, ink);
                }
                art.rect(x - 18, y - 18, 36, 36, ink);
                art.rect(x - 14, y - 14, 28, 28, NIGHT);
                art.rect(x - 8, y - 8, 16, 16, WHITE);
            }
        }
    }
}

pub(super) fn display(
    room: &Room,
    code: &str,
    kind: StationKind,
    status: &str,
    attempt: Option<i64>,
    seated: bool,
) -> Art {
    let (symbol, ink, section) = Symbol::for_room(room);
    let status_ink = match status {
        "failed" | "cancelled" => CORAL,
        "waiting_approval" | "queued" => GOLD,
        _ if attempt.is_some() => MINT,
        _ => SILVER,
    };
    let status = status.replace('_', " ");
    let readout = match attempt {
        Some(n) => format!("Job {status} / Try {n}"),
        None => status.clone(),
    };
    let readout = if matches!(
        room.id.split_once(':'),
        Some(("project" | "programme" | "portfolio", _))
    ) {
        room.task
            .split(" · Tenant")
            .next()
            .unwrap_or(&room.task)
            .to_owned()
    } else {
        readout
    };
    match kind {
        StationKind::Desk if seated => {
            // Reserve the denser briefing for the player facing this screen.
            // The description comes from the same room as the E action.
            let mut art = Art::new(512, 288, ink);
            art.rect(0, 0, 512, 5, ink);
            art.text(18, 19, 2, &format!("{code} / {section}"), ink);
            art.rect(346, 12, 150, 30, ink);
            art.text(356, 20, 2, "E Open desk", NIGHT);
            symbol.draw(&mut art, 57, 97, ink);
            art.block(116, 55, 3, 2, &room.label, WHITE);
            art.text(116, 119, 2, &room.agent, ink);
            art.rect(18, 146, 476, 2, mix(NIGHT, ink, 45));
            art.block(18, 162, 2, 3, &room.task, WHITE);
            art.rect(18, 233, 476, 39, mix(NIGHT, status_ink, 14));
            art.rect(18, 233, 6, 39, status_ink);
            let size = if readout.len() <= 25 { 3 } else { 2 };
            art.text(36, 252 - size * 7 / 2, size, &readout, status_ink);
            art
        }
        StationKind::Desk => {
            let mut art = Art::new(384, 216, ink);
            art.rect(0, 0, 384, 4, ink);
            art.rect(14, 14, 39, 26, ink);
            art.text(22, 20, 2, code, NIGHT);
            art.text(65, 20, 2, section, WHITE);
            art.text(272, 20, 2, "Conveyor", ink);
            art.rect(14, 54, 94, 100, mix(NIGHT, ink, 12));
            symbol.draw(&mut art, 61, 104, ink);
            art.block(122, 57, 3, 2, &room.label, WHITE);
            art.text(122, 128, 2, &room.agent, ink);
            art.rect(14, 170, 356, 32, mix(NIGHT, status_ink, 14));
            art.rect(14, 170, 5, 32, status_ink);
            art.text(28, 179, 2, &readout, status_ink);
            art
        }
        StationKind::Board => {
            // Carry forward all three parts of the original printed brief.
            let mut art = Art::new(448, 392, ink);
            art.rect(0, 0, 448, 6, ink);
            art.rect(18, 20, 58, 32, ink);
            art.text(30, 26, 3, code, NIGHT);
            art.text(92, 29, 2, "Station brief", ink);
            art.text(18, 70, 3, section, WHITE);
            symbol.draw(&mut art, 386, 59, ink);
            art.block(18, 119, 4, 3, &room.label.replace(" · ", " - "), WHITE);
            art.block(18, 240, 2, 4, &room.task, SILVER);
            art.rect(0, 320, 448, 72, mix(NIGHT, ink, 11));
            art.rect(18, 333, 5, 45, ink);
            art.text(37, 332, 3, &room.agent, WHITE);
            art.text(37, 365, 2, &readout, status_ink);
            art
        }
        StationKind::Council => {
            let mut art = Art::new(400, 120, ink);
            symbol.draw(&mut art, 49, 60, ink);
            art.text(
                104,
                10,
                2,
                if seated {
                    "E Open council"
                } else {
                    &room.agent
                },
                ink,
            );
            art.block(104, 35, 3, 2, &room.label, WHITE);
            art.rect(104, 92, 283, 2, ink);
            art.text(104, 100, 2, &status, status_ink);
            art
        }
        StationKind::Server => {
            let mut art = Art::new(448, 96, ink);
            art.rect(0, 0, 8, 96, ink);
            symbol.draw(&mut art, 57, 48, ink);
            art.text(110, 9, 2, &format!("{code} / {section}"), ink);
            let scale = if room.label.len() <= 18 { 3 } else { 2 };
            art.text(110, 35, scale, &room.label, WHITE);
            art.text(110, 72, 2, &readout, status_ink);
            art
        }
    }
}
