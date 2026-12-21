use std::{sync::mpsc::RecvTimeoutError, time::Duration};
use violet::{device, fields, mix, sys, Canvas, Fonts, Rect, Screen};

const INK: u32 = 0xff102d33;
const SUB: u32 = 0xff486465;
const PAPER: u32 = 0xfff4f6ec;
const MINT: u32 = 0xff97f7cc;
const GRAY: u32 = 0xffa5c8bf;
const LIM: u32 = 100_000_000;
#[derive(Default, Clone, PartialEq)]
struct Model {
    allowed: bool,
    ready: bool,
    used: u32,
    on: bool,
    full: bool,
    failed: bool,
    sim: String,
    online: bool,
    synced: bool,
}
impl Model {
    fn read(line: &str, cell: &str) -> Self {
        let m = fields(line);
        let s = fields(cell);
        let flag = |k: &str| m.get(k).is_some_and(|v| v == "1");
        let used = m
            .get("used")
            .and_then(|n| n.parse::<u32>().ok())
            .filter(|n| *n <= LIM);
        let valid = used.is_some()
            && m.get("limit").is_some_and(|n| n == "100000000")
            && ["allowed", "ready", "enabled", "full", "failed"]
                .iter()
                .all(|k| matches!(m.get(*k).map(String::as_str), Some("0" | "1")));
        Self {
            allowed: flag("allowed"),
            ready: valid && flag("ready"),
            used: used.unwrap_or(0),
            on: flag("enabled"),
            full: flag("full"),
            failed: !valid || flag("failed"),
            sim: s.get("sim").cloned().unwrap_or_default(),
            online: s.get("state").is_some_and(|v| v == "online"),
            synced: flag("synced"),
        }
    }
    fn live() -> Self {
        Self::read(&sys("meter"), &sys("cellular"))
    }
    fn control(&self) -> Option<&'static str> {
        if self.failed || !self.allowed || !self.ready || self.full {
            return None;
        }
        Some(if self.on { "meter off" } else { "meter on" })
    }
    fn left(&self) -> u32 {
        if self.full {
            0
        } else {
            LIM - self.used
        }
    }
}
fn boxy(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: f32, col: u32) {
    c.round_rect(Rect::new(x, y, x + w, y + h), r, col);
}
fn center(c: &mut Canvas, f: &Fonts, size: f32, y: i32, text: &str, col: u32) {
    f.medium(size).centered(c, text, 0, 720, y, col);
}
fn label(c: &mut Canvas, f: &Fonts, x: i32, y: i32, size: f32, text: &str, col: u32) {
    f.medium(size).draw(c, text, x, y, col);
}
fn heading(c: &mut Canvas, f: &Fonts) {
    for (i, h) in [21, 42, 56, 33].into_iter().enumerate() {
        boxy(c, 50 + 13 * i as i32, 114 - h, 8, h, 4., MINT);
    }
    label(c, f, 118, 111, 55., "Meter", PAPER);
}
fn dashboard(c: &mut Canvas, f: &Fonts, m: &Model, info: bool, pressed: bool, error: bool) {
    c.fill(c.bounds(), PAPER);
    boxy(c, 0, -70, 720, 952, 62., INK);
    for y in 0..810 {
        let t = y as f32 / 810.;
        c.fill(Rect::new(0, y, 720, y + 1), mix(0xff0b242d, INK, t));
    }
    heading(c, f);
    let badge = if m.full {
        "Limit reached"
    } else if m.failed {
        "Unavailable"
    } else if !m.allowed {
        "Setup"
    } else if !m.ready {
        "Syncing"
    } else if !m.on {
        "Data off"
    } else if m.online {
        "LTE"
    } else if m.sim == "ready" {
        "SIM ready"
    } else {
        "Check SIM"
    };
    let w = f.medium(25.).width(badge) + 70;
    boxy(c, 670 - w, 58, w, 60, 30., 0xff214349);
    c.circle(
        (697 - w) as f32,
        88.,
        7.,
        if m.online && m.on { MINT } else { 0xffffc285 },
    );
    label(c, f, 718 - w, 97, 25., badge, PAPER);
    let live = m.allowed && !m.failed;
    let remaining = m.left() as f32 / LIM as f32;
    for i in 0..101 {
        let p = i as f32 / 100.;
        let a = (142. + p * 256.).to_radians();
        let (sy, sx) = a.sin_cos();
        let inner = if i % 10 == 0 { 249. } else { 266. };
        let color = if live && remaining >= p && remaining > 0. {
            mix(0xff52c3bf, 0xffdbffa6, p)
        } else {
            0xff345359
        };
        c.line(
            360. + sx * inner,
            494. + sy * inner,
            360. + sx * 300.,
            494. + sy * 300.,
            if i % 10 == 0 { 6. } else { 4. },
            color,
        );
    }
    if live {
        let (sy, sx) = (142. + remaining * 256.).to_radians().sin_cos();
        let (x, y) = (360. + sx * 282., 494. + sy * 282.);
        c.circle(x, y, 17., INK);
        c.circle(x, y, 12., PAPER);
    }
    center(c, f, 26., 377, "DAILY BALANCE", GRAY);
    let number = if live {
        format!("{:.1}", (m.left() / 100_000) as f32 / 10.)
    } else {
        "—".into()
    };
    center(
        c,
        f,
        if number.len() > 4 { 142. } else { 162. },
        545,
        &number,
        PAPER,
    );
    center(c, f, 34., 610, "MB left", MINT);
    center(
        c,
        f,
        30.,
        759,
        if live {
            if m.full {
                "Mobile data paused"
            } else if m.synced {
                "Resets at midnight"
            } else {
                "Waiting for network time"
            }
        } else {
            "100 MB per day"
        },
        PAPER,
    );
    center(
        c,
        f,
        25.,
        810,
        if live {
            "Uploads + downloads"
        } else {
            "Mobile data only"
        },
        GRAY,
    );
    if info {
        label(c, f, 52, 982, 47., "How it works", INK);
        for (i, line) in [
            "All apps share one daily allowance,",
            "even when Meter is closed. Wi-Fi is free",
            "of the limit. A restart can reserve up to",
            "0.63 MB extra to protect your balance.",
            "Mint’s own count may differ.",
            "",
            "Change access in Settings › Mobile data.",
        ]
        .iter()
        .enumerate()
        {
            label(c, f, 52, 1058 + i as i32 * 48, 30., line, SUB);
        }
        boxy(c, 45, 1432, 630, 105, 52., INK);
        center(c, f, 34., 1496, "Done", PAPER);
    } else if !live {
        label(
            c,
            f,
            52,
            997,
            49.,
            if m.failed {
                "Meter unavailable"
            } else {
                "Give Meter access"
            },
            INK,
        );
        let lines = if m.failed {
            [
                "Check that this build supports Meter",
                "and that phone storage is available.",
                "The limit can’t be confirmed.",
            ]
        } else {
            [
                "Open Settings › Mobile data and turn",
                "on “Allow Meter to control data”.",
                "You can revoke access there anytime.",
            ]
        };
        for (i, line) in lines.iter().enumerate() {
            label(c, f, 52, 1085 + i as i32 * 55, 31., line, SUB);
        }
        boxy(c, 48, 1268, 624, 106, 36., 0xffe1ebe0);
        center(c, f, 28., 1331, "The limit applies to all apps.", INK);
    } else {
        label(c, f, 50, 987, 30., "Used today", SUB);
        let used = format!("{:.2} MB", m.used as f64 / 1e6);
        let width = f.medium(39.).width(&used);
        label(c, f, 667 - width, 989, 39., &used, INK);
        c.fill(Rect::new(50, 1043, 670, 1045), 0xffccdad2);
        label(c, f, 50, 1130, 30., "Daily limit", SUB);
        label(
            c,
            f,
            667 - f.medium(39.).width("100 MB"),
            1132,
            39.,
            "100 MB",
            INK,
        );
        boxy(
            c,
            38,
            1202,
            644,
            183,
            44.,
            if pressed { 0xffb1e5d0 } else { 0xffdcebe1 },
        );
        label(c, f, 75, 1280, 41., "Mobile data", INK);
        let sub = if error {
            "Couldn’t switch. Try again."
        } else if m.full {
            "Paused for today"
        } else if !m.ready {
            "Updating limit…"
        } else if m.on {
            "On for all apps"
        } else {
            "Off until you turn it on"
        };
        label(c, f, 75, 1332, 27., sub, SUB);
        let on = m.on && !m.full;
        boxy(
            c,
            515,
            1254,
            131,
            78,
            39.,
            if on { 0xff12745e } else { 0xff819b93 },
        );
        c.circle(if on { 607. } else { 554. }, 1293., 30., PAPER);
    }
    if !info {
        center(c, f, 29., 1495, "How it works   ›", SUB);
    }
}

#[cfg(not(target_os = "linux"))]
fn preview() {
    use std::io::Write;
    let f = Fonts::faceplate();
    for (name, allow, used, info) in [
        ("meter", 1, 26300000, false),
        ("setup", 0, 0, false),
        ("limit", 1, LIM, false),
        ("details", 1, 0, true),
        ("fresh", 1, 0, false),
    ] {
        let mut c = Canvas::new(720, 1600);
        let model=Model::read(&format!("allowed={allow} ready=1 used={used} limit={LIM} full={} enabled=1 failed=0 synced=1",(used==LIM) as u8),"state=online sim=ready");
        dashboard(&mut c, &f, &model, info, false, false);
        let mut file = std::fs::File::create(format!("{name}.ppm")).unwrap();
        file.write_all(b"P6\n720 1600\n255\n").unwrap();
        file.write_all(
            &c.px
                .iter()
                .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                .collect::<Vec<_>>(),
        )
        .unwrap();
    }
}
fn main() {
    #[cfg(not(target_os = "linux"))]
    if std::env::args().any(|a| a == "--preview") {
        preview();
        return;
    }
    let mut screen = Screen::open().expect("screen");
    let events = violet::events().expect("touch");
    let mut c = screen.canvas();
    let f = Fonts::faceplate();
    let mut model = Model::live();
    let (mut info, mut held, mut front, mut error) = (false, None, true, false);
    loop {
        if front {
            dashboard(&mut c, &f, &model, info, held == Some(1), error);
            screen.show_all(&c);
        }
        loop {
            let e = match events.recv_timeout(Duration::from_millis(if front {
                1200
            } else {
                60000
            })) {
                Ok(e) => e,
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {
                    if front {
                        let next = Model::live();
                        if next != model {
                            model = next;
                            break;
                        }
                    }
                    continue;
                }
            };
            if e.focus_gained() {
                front = true;
                model = Model::live();
                held = None;
                break;
            }
            if e.kind == device::LIFECYCLE && e.value == device::FOCUS_LOST {
                front = false;
                held = None;
                continue;
            }
            if !front {
                continue;
            }
            let hit = if (40..680).contains(&e.x) && (1420..1550).contains(&e.y) {
                Some(2)
            } else if !info
                && model.control().is_some()
                && (38..682).contains(&e.x)
                && (1202..1385).contains(&e.y)
            {
                Some(1)
            } else {
                None
            };
            if e.kind == device::TOUCH_DOWN {
                held = hit;
                break;
            }
            if e.kind == device::TOUCH_MOVE && held.is_some() && held != hit {
                held = None;
                break;
            }
            if e.kind == device::TOUCH_UP {
                if held.take() == hit && hit.is_some() {
                    if hit == Some(2) {
                        info = !info
                    } else if let Some(cmd) = model.control() {
                        error = sys(cmd) != "ok";
                        model = Model::live();
                    }
                }
                break;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_approved_live_status_enables_switch() {
        let valid = "allowed=1 ready=1 used=12 limit=100000000 full=0 enabled=1 failed=0";
        assert_eq!(Model::read(valid, "").control(), Some("meter off"));
        assert_eq!(
            Model::read(&valid.replace("enabled=1", "enabled=0"), "").control(),
            Some("meter on")
        );
        for bad in [
            "".into(),
            "error denied".into(),
            valid.replace("allowed=1", "allowed=0"),
            valid.replace("full=0", "full=1"),
            valid.replace("used=12", "used=100000001"),
        ] {
            assert_eq!(Model::read(&bad, "").control(), None);
        }
    }
}
