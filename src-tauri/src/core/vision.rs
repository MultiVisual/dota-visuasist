//! Recognizes hero portraits in the pick bar at the top of a screenshot.
use image::{imageops, RgbImage};
use serde::{Deserialize, Serialize};

const WIDTH: u32 = 32;
const HEIGHT: u32 = 18;
/// Minimum correlation to accept a hero, and its lead over the runner-up.
const MIN_SCORE: f32 = 0.62;
const MIN_LEAD: f32 = 0.07;
/// Empty top bar slots are almost colorless.
const EMPTY_SATURATION: f32 = 22.0;
/// Picks in the Captain's Mode panel are in color, bans are grayed out.
const PICK_SATURATION: f32 = 20.0;
/// Empty panel boxes are nearly black.
const DARK: f32 = 30.0;
/// The bottom of a top bar portrait is covered by the rank and player name.
const TOP_PART: f32 = 0.6;
/// The outer quarter of a panel box carries the ban icon.
const ICON_PART: f32 = 0.25;

/// Five slots of one team. All values are fractions of the screen height; `x` is the
/// left edge of the first slot measured from the horizontal center of the screen.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Row {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub step: f32,
}

/// The two columns of the Captain's Mode panel; `x` values are column centers.
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
pub struct Panel {
    pub radiant_x: f32,
    pub dire_x: f32,
    pub top: f32,
    pub bottom: f32,
    pub ban: (f32, f32),
    pub pick: (f32, f32),
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(default)]
pub struct Layout {
    pub radiant: Row,
    pub dire: Row,
    pub panel: Panel,
}

impl Default for Layout {
    /// Measured on 16:9 screenshots of the hero selection screen.
    fn default() -> Self {
        let row = |x| Row {
            x,
            y: 0.003,
            width: 0.108,
            height: 0.060,
            step: 0.114,
        };
        Self {
            radiant: row(-0.702),
            dire: row(0.122),
            panel: Panel {
                radiant_x: 0.457,
                dire_x: 0.601,
                top: 0.21,
                bottom: 0.79,
                ban: (0.062, 0.028),
                pick: (0.068, 0.038),
            },
        }
    }
}

#[derive(Clone, Copy)]
enum Look {
    /// Top bar portrait, in color.
    Bar,
    /// Grayscale without the left or right quarter.
    LeftColumn,
    RightColumn,
}

pub struct Template {
    pub id: u32,
    features: [Vec<f32>; 3],
}

/// The compared part of a portrait, scaled down, normalized to zero mean and unit
/// length so brightness and contrast do not matter. `None` for a flat picture.
fn feature(picture: &RgbImage, look: Look) -> Option<Vec<f32>> {
    let (w, h) = picture.dimensions();
    let share = |size: u32, part: f32| ((size as f32 * part) as u32).max(1);
    let (left, width, height) = match look {
        Look::Bar => (0, w, share(h, TOP_PART)),
        Look::LeftColumn => (share(w, ICON_PART), share(w, 1.0 - ICON_PART), h),
        Look::RightColumn => (0, share(w, 1.0 - ICON_PART), h),
    };
    let part = imageops::crop_imm(picture, left, 0, width, height).to_image();
    let small = imageops::resize(&part, WIDTH, HEIGHT, imageops::FilterType::Triangle);
    let channels = if matches!(look, Look::Bar) { 3 } else { 1 };
    let mut values: Vec<f32> = if channels == 3 {
        small.as_raw().iter().map(|&v| f32::from(v)).collect()
    } else {
        small.pixels().map(|p| gray(p.0)).collect()
    };
    for channel in 0..channels {
        let count = (WIDTH * HEIGHT) as f32;
        let mean = values.iter().skip(channel).step_by(channels).sum::<f32>() / count;
        values
            .iter_mut()
            .skip(channel)
            .step_by(channels)
            .for_each(|v| *v -= mean);
    }
    let length = values.iter().map(|v| v * v).sum::<f32>().sqrt();
    // Under about 6 grey levels of deviation there is nothing to recognize.
    if length < 6.0 * (values.len() as f32).sqrt() {
        return None;
    }
    values.iter_mut().for_each(|v| *v /= length);
    Some(values)
}

fn gray([r, g, b]: [u8; 3]) -> f32 {
    0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b)
}

/// Mean colorfulness and brightness.
fn tone(picture: &RgbImage) -> (f32, f32) {
    let (mut color, mut light) = (0.0, 0.0);
    for pixel in picture.pixels() {
        let [r, g, b] = pixel.0;
        color += f32::from(r.max(g).max(b) - r.min(g).min(b));
        light += gray(pixel.0);
    }
    let count = (picture.width() * picture.height()).max(1) as f32;
    (color / count, light / count)
}

impl Template {
    pub fn new(id: u32, portrait: &RgbImage) -> Option<Self> {
        Some(Self {
            id,
            features: [
                feature(portrait, Look::Bar)?,
                feature(portrait, Look::LeftColumn)?,
                feature(portrait, Look::RightColumn)?,
            ],
        })
    }
}

fn correlation(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Found {
    pub id: u32,
    pub score: f32,
}

fn crop(frame: &RgbImage, x: f32, y: f32, w: f32, h: f32) -> Option<RgbImage> {
    let (left, top) = (x.round(), y.round().max(0.0));
    if left < 0.0 || left + w > frame.width() as f32 || top + h > frame.height() as f32 {
        return None;
    }
    Some(imageops::crop_imm(frame, left as u32, top as u32, w as u32, h as u32).to_image())
}

/// The best hero for a box, trying small offsets to absorb layout error.
/// Returns the hero, its score and its lead over the runner-up.
fn best(
    frame: &RgbImage,
    (x, y, w, h): (f32, f32, f32, f32),
    shifts: (&[f32], &[f32]),
    look: Look,
    templates: &[Template],
) -> Option<(u32, f32, f32)> {
    let mut scores: Vec<f32> = vec![f32::MIN; templates.len()];
    for &dx in shifts.0 {
        for &dy in shifts.1 {
            let Some(seen) = crop(frame, x + dx * w, y + dy * h, w, h)
                .and_then(|picture| feature(&picture, look))
            else {
                continue;
            };
            for (score, t) in scores.iter_mut().zip(templates) {
                *score = score.max(correlation(&seen, &t.features[look as usize]));
            }
        }
    }
    let first = (0..scores.len()).max_by(|&a, &b| scores[a].total_cmp(&scores[b]))?;
    let second = (0..scores.len())
        .filter(|&i| i != first)
        .map(|i| scores[i])
        .fold(0.0, f32::max);
    Some((templates[first].id, scores[first], scores[first] - second))
}

fn row(frame: &RgbImage, row: Row, templates: &[Template]) -> Vec<Found> {
    let height = frame.height() as f32;
    let center = frame.width() as f32 / 2.0;
    let shifts: &[f32] = &[-0.1, -0.05, 0.0, 0.05, 0.1];
    // More room downwards: a window frame or border pushes the bar lower.
    let drops: &[f32] = &[-0.05, 0.0, 0.05, 0.1, 0.15, 0.2];
    (0..5)
        .filter_map(|i| {
            let slot = (
                center + (row.x + i as f32 * row.step) * height,
                row.y * height,
                row.width * height,
                row.height * height,
            );
            let picture = crop(frame, slot.0, slot.1, slot.2, slot.3)?;
            if tone(&picture).0 < EMPTY_SATURATION {
                return None;
            }
            // Portraits differ a little in size between resolutions and patches.
            [0.96, 1.0, 1.04]
                .into_iter()
                .filter_map(|scale| {
                    let sized = (slot.0, slot.1, slot.2 * scale, slot.3 * scale);
                    best(frame, sized, (shifts, drops), Look::Bar, templates)
                })
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .filter(|&(_, score, lead)| score >= MIN_SCORE && lead >= MIN_LEAD)
                .map(|(id, score, _)| Found { id, score })
        })
        .collect()
}

/// Searches one panel column from top to bottom: box positions depend on the draft
/// order, so they are not assumed. Returns `(hero, is a pick)` per box found.
fn column(
    frame: &RgbImage,
    panel: Panel,
    center_x: f32,
    look: Look,
    templates: &[Template],
) -> Vec<(Found, bool)> {
    let height = frame.height() as f32;
    let center = frame.width() as f32 / 2.0 + center_x * height;
    let step = (height * 0.004).max(1.0);
    let mut hits: Vec<(Found, f32, bool)> = Vec::new();
    for (w, h) in [panel.ban, panel.pick] {
        let (w, h) = (w * height, h * height);
        let mut y = panel.top * height;
        while y + h <= panel.bottom * height {
            let area = (center - w / 2.0, y, w, h);
            let lit = crop(frame, area.0, area.1, w, h)
                .map(|picture| tone(&picture))
                .filter(|&(_, light)| light >= DARK);
            if lit.is_some() {
                let found = best(frame, area, (&[-0.05, 0.0, 0.05], &[0.0]), look, templates);
                if let Some((id, score, lead)) = found {
                    if score >= MIN_SCORE && lead >= MIN_LEAD {
                        // The red ban icon sits on the outer side and must not count.
                        let inner = match look {
                            Look::LeftColumn => area.0 + w * ICON_PART,
                            _ => area.0,
                        };
                        let color = crop(frame, inner, area.1, w * (1.0 - ICON_PART), h)
                            .map_or(0.0, |picture| tone(&picture).0);
                        hits.push((Found { id, score }, y + h / 2.0, color > PICK_SATURATION));
                    }
                }
            }
            y += step;
        }
    }
    // The strongest hit wins its place; neighbours of it are the same box.
    hits.sort_by(|a, b| b.0.score.total_cmp(&a.0.score));
    let mut kept: Vec<(Found, f32, bool)> = Vec::new();
    for hit in hits {
        let apart = |k: &(Found, f32, bool)| {
            (k.1 - hit.1).abs() > panel.ban.1 * height * 0.8 && k.0.id != hit.0.id
        };
        if kept.iter().all(apart) {
            kept.push(hit);
        }
    }
    kept.sort_by(|a, b| a.1.total_cmp(&b.1));
    kept.into_iter().map(|(f, _, pick)| (f, pick)).collect()
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Scan {
    pub radiant: Vec<Found>,
    pub dire: Vec<Found>,
    pub bans: Vec<Found>,
}

/// All Pick: the portraits in the top bar.
pub fn scan(frame: &RgbImage, layout: &Layout, templates: &[Template]) -> Scan {
    Scan {
        radiant: row(frame, layout.radiant, templates),
        dire: row(frame, layout.dire, templates),
        bans: Vec::new(),
    }
}

/// Captain's Mode: the pick and ban panel at the side.
pub fn scan_captains(frame: &RgbImage, layout: &Layout, templates: &[Template]) -> Scan {
    let mut out = Scan::default();
    let columns = [
        (layout.panel.radiant_x, Look::LeftColumn),
        (layout.panel.dire_x, Look::RightColumn),
    ];
    for (side, (x, look)) in columns.into_iter().enumerate() {
        for (found, pick) in column(frame, layout.panel, x, look, templates) {
            match (pick, side) {
                (false, _) => out.bans.push(found),
                (true, 0) => out.radiant.push(found),
                (true, _) => out.dire.push(found),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A distinct blocky pattern per seed.
    fn portrait(seed: u32) -> RgbImage {
        RgbImage::from_fn(256, 144, |x, y| {
            let mut v =
                seed.wrapping_mul(2_654_435_761) ^ ((x / 32) * 73_856_093 + (y / 24) * 19_349_663);
            v ^= v >> 13;
            v = v.wrapping_mul(1_274_126_177);
            v ^= v >> 16;
            image::Rgb([v as u8, (v >> 8) as u8, (v >> 16) as u8])
        })
    }

    #[test]
    fn finds_drawn_heroes_and_ignores_empty_slots() {
        let templates: Vec<Template> = (1..=20)
            .filter_map(|id| Template::new(id, &portrait(id)))
            .collect();
        let layout = Layout::default();
        let mut frame = RgbImage::from_pixel(1280, 720, image::Rgb([20, 22, 28]));
        let mut draw = |row: Row, index: u32, id: u32| {
            let h = 720.0;
            let small = imageops::resize(
                &portrait(id),
                (row.width * h) as u32,
                (row.height * h) as u32,
                imageops::FilterType::Triangle,
            );
            let x = 640.0 + (row.x + index as f32 * row.step) * h;
            // One pixel off and darker, like a real HUD.
            let dim = RgbImage::from_fn(small.width(), small.height(), |i, j| {
                image::Rgb(small.get_pixel(i, j).0.map(|c| (f32::from(c) * 0.8) as u8))
            });
            imageops::overlay(&mut frame, &dim, x as i64 + 1, (row.y * h) as i64);
        };
        draw(layout.radiant, 0, 3);
        draw(layout.radiant, 1, 7);
        draw(layout.dire, 3, 11);
        let got = scan(&frame, &layout, &templates);
        let ids = |list: &[Found]| list.iter().map(|f| f.id).collect::<Vec<_>>();
        assert_eq!(ids(&got.radiant), [3, 7]);
        assert_eq!(ids(&got.dire), [11]);
    }

    #[test]
    fn panel_tells_picks_from_grayed_bans() {
        let templates: Vec<Template> = (1..=20)
            .filter_map(|id| Template::new(id, &portrait(id)))
            .collect();
        let layout = Layout::default();
        let mut frame = RgbImage::from_pixel(1280, 720, image::Rgb([20, 22, 28]));
        let mut draw = |x: f32, y: f32, size: (f32, f32), id: u32, grayed: bool| {
            let mut small = imageops::resize(
                &portrait(id),
                (size.0 * 720.0) as u32,
                (size.1 * 720.0) as u32,
                imageops::FilterType::Triangle,
            );
            if grayed {
                for p in small.pixels_mut() {
                    let v = gray(p.0) as u8;
                    p.0 = [v, v, v];
                }
            }
            let left = 640.0 + x * 720.0 - small.width() as f32 / 2.0;
            imageops::overlay(&mut frame, &small, left as i64, (y * 720.0) as i64);
        };
        let p = layout.panel;
        draw(p.radiant_x, 0.30, p.ban, 2, true);
        draw(p.dire_x, 0.35, p.ban, 5, true);
        draw(p.radiant_x, 0.45, p.pick, 9, false);
        draw(p.dire_x, 0.55, p.pick, 14, false);
        let got = scan_captains(&frame, &layout, &templates);
        let ids = |list: &[Found]| list.iter().map(|f| f.id).collect::<Vec<_>>();
        assert_eq!(ids(&got.radiant), [9]);
        assert_eq!(ids(&got.dire), [14]);
        assert_eq!(ids(&got.bans), [2, 5]);
    }

    #[test]
    fn flat_picture_is_not_a_hero() {
        assert!(Template::new(1, &RgbImage::new(64, 36)).is_none());
    }
}
