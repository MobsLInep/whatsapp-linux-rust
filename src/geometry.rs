//! Remembers where the main window was, across restarts.
use crate::config;
use std::{fs, io};

const DEFAULT_WIDTH: i32 = 1200;
const DEFAULT_HEIGHT: i32 = 800;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// `area` is the size the window goes back to when it is no longer maximized.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub area: Area,
    pub maximized: bool,
}

pub fn load() -> Option<Placement> {
    parse(&fs::read_to_string(config::window_file()).ok()?)
}

pub fn save(p: Placement) -> io::Result<()> {
    let file = config::window_file();
    fs::create_dir_all(file.parent().expect("has parent"))?;
    // Replace in one step, so a crash cannot leave half a file.
    let tmp = file.with_extension("tmp");
    let Area { x, y, width, height } = p.area;
    fs::write(&tmp, format!("{x} {y} {width} {height} {}\n", p.maximized))?;
    fs::rename(tmp, file)
}

fn parse(s: &str) -> Option<Placement> {
    let mut words = s.split_whitespace();
    let mut number = || words.next()?.parse().ok();
    let area = Area {
        x: number()?,
        y: number()?,
        width: number()?,
        height: number()?,
    };
    let maximized = words.next()?.parse().ok()?;
    (area.width > 0 && area.height > 0).then_some(Placement { area, maximized })
}

/// Centered on the screen, for the first start.
pub fn centered(screen: Area) -> Area {
    let width = DEFAULT_WIDTH.min(screen.width);
    let height = DEFAULT_HEIGHT.min(screen.height);
    Area {
        x: screen.x + (screen.width - width) / 2,
        y: screen.y + (screen.height - height) / 2,
        width,
        height,
    }
}

/// The saved area as is, unless its screen is gone or smaller now: then the nearest
/// area where the title bar can still be reached.
pub fn reachable(a: Area, screen: Area) -> Area {
    const GRIP: i32 = 100;
    let width = a.width.min(screen.width);
    let height = a.height.min(screen.height);
    Area {
        x: a.x.clamp(screen.x + GRIP - width, screen.x + screen.width - GRIP),
        y: a.y.clamp(screen.y, screen.y + screen.height - GRIP),
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Area = Area {
        x: 0,
        y: 0,
        width: 1920,
        height: 1040,
    };

    fn area(x: i32, y: i32, width: i32, height: i32) -> Area {
        Area { x, y, width, height }
    }

    #[test]
    fn reads_only_complete_files() {
        let p = parse("-5 40 900 700 true\n").unwrap();
        assert_eq!(
            p,
            Placement {
                area: area(-5, 40, 900, 700),
                maximized: true
            }
        );
        for bad in ["", "1 2 3", "1 2 900 700", "1 2 0 700 true", "a b c d true"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn keeps_a_visible_window_where_it_was() {
        for a in [
            area(700, 200, 900, 700),
            area(-300, 0, 900, 700),
            area(1500, 600, 900, 700),
        ] {
            assert_eq!(reachable(a, SCREEN), a);
        }
    }

    #[test]
    fn brings_back_a_window_from_a_missing_screen() {
        assert_eq!(
            reachable(area(3000, 2000, 900, 700), SCREEN),
            area(1820, 940, 900, 700)
        );
        assert_eq!(reachable(area(0, 0, 3000, 2000), SCREEN), area(0, 0, 1920, 1040));
    }

    #[test]
    fn first_start_is_centered() {
        assert_eq!(centered(SCREEN), area(360, 120, 1200, 800));
        assert_eq!(centered(area(0, 0, 1000, 700)), area(0, 0, 1000, 700));
    }
}
