//! Offline render of a skill's preview to one PNG contact sheet, to check its look by eye.
//!
//! HS_RENDER_SKILL=breath_of_ice HS_RENDER_RANKS="frosted_throat=3" HS_RENDER_OUT=<dir> \
//!   cargo test -p hsplanner-planner render_preview -- --ignored --nocapture
//! Optional: HS_RENDER_FRAMES="0,4,8" (else every HS_RENDER_EVERY frames, 4 by default, at most
//! 24 cells), HS_RENDER_USE (which replayed use, 0 by default), HS_RENDER_VIEW="x0,y0,x1,y1" in game
//! px. Sprites are drawn as the preview places them, hitboxes edged on top (yellow while they can
//! hit), the player as a green square and the dummy as a ring that turns red for a hit.
use super::{DUMMY_RADIUS, HIT_FLASH, layer_frames, placed};
use crate::hitbox;
use crate::skill_mods::Mods;
use crate::skill_sim::{self, Shape, Timeline};
use crate::skill_sprites;
use gpui_kit::RenderImage;
use image::{Rgba, RgbaImage};
use std::collections::HashMap;

/// Output px per game px.
const SCALE: f32 = 0.5;
const COLUMNS: usize = 4;
const MAX_CELLS: usize = 24;
const EVERY: usize = 4;
const VIEW: [f32; 4] = [-320., -240., 640., 240.];
/// Game px kept past the dummy when the default view is widened to reach it.
const PAST_DUMMY: f32 = 200.;
const GRID_STEP: f32 = 64.;
const BORDER: u32 = 2;
const MASK_ALPHA: f32 = 0.3;
const BACKGROUND: Rgba<u8> = Rgba([36, 40, 44, 255]);
const GRID: Rgba<u8> = Rgba([50, 55, 60, 255]);
const PLAYER: Rgba<u8> = Rgba([120, 210, 120, 255]);
const DUMMY: Rgba<u8> = Rgba([210, 210, 210, 255]);
const DUMMY_HIT: Rgba<u8> = Rgba([255, 70, 50, 255]);
const ACTIVE: Rgba<u8> = Rgba([255, 220, 0, 255]);
const IDLE: Rgba<u8> = Rgba([110, 130, 150, 255]);
const EDGE: Rgba<u8> = Rgba([0, 0, 0, 255]);

/// The game-px rectangle a cell shows.
struct View {
    x0: f32,
    y0: f32,
    w: u32,
    h: u32,
}

impl View {
    fn px(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [(x - self.x0) * SCALE, (y - self.y0) * SCALE]
    }
}

#[test]
#[ignore = "renders a PNG for a look by eye; run with --ignored"]
fn render_preview() {
    let skill = std::env::var("HS_RENDER_SKILL").expect("HS_RENDER_SKILL");
    let out = std::env::var("HS_RENDER_OUT").expect("HS_RENDER_OUT");
    let ranks = ranks(
        &skill,
        &std::env::var("HS_RENDER_RANKS").unwrap_or_default(),
    );
    let mods = Mods::of(&skill, &ranks);
    let uses = skill_sim::uses(&skill, &mods).expect("a simulated skill");
    let which = number("HS_RENDER_USE", 0).min(uses.len() - 1);
    let timeline = &uses[which];
    report(&uses, which);
    let view = view(timeline);
    let frames = frames(timeline);
    let cells: Vec<RgbaImage> = (frames.iter())
        .map(|&frame| cell(&skill, timeline, frame, &view))
        .collect();
    std::fs::create_dir_all(&out).expect("an output folder");
    let path = format!("{out}/{skill}.png");
    sheet(&cells, &view).save(&path).expect("a written sheet");
    println!("frames {frames:?} -> {path}");
}

fn ranks(skill: &str, text: &str) -> HashMap<String, u32> {
    let pair = |item: &str| {
        let (node, rank) = item.trim().split_once('=')?;
        Some((
            format!("{skill}:{}", node.trim()),
            rank.trim().parse().ok()?,
        ))
    };
    text.split(',').filter_map(pair).collect()
}

fn number(key: &str, default: usize) -> usize {
    let value = std::env::var(key).ok();
    value.and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

fn report(uses: &[Timeline], which: usize) {
    for (n, use_) in uses.iter().enumerate() {
        let weighted: f32 = use_.effects.damage.iter().map(|d| d.share).sum();
        let shown = if n == which { " (drawn)" } else { "" };
        println!(
            "use {n}{shown}: {} frames, hits at {:?}, damage-weighted {weighted:.4}",
            use_.frames.len(),
            use_.hits
        );
    }
}

fn view(timeline: &Timeline) -> View {
    let given = std::env::var("HS_RENDER_VIEW").ok().and_then(|text| {
        let values: Vec<f32> = text
            .split(',')
            .filter_map(|v| v.trim().parse().ok())
            .collect();
        <[f32; 4]>::try_from(values).ok()
    });
    let [x0, y0, x1, y1] = given.unwrap_or([
        VIEW[0],
        VIEW[1],
        VIEW[2].max(timeline.dummy[0] + PAST_DUMMY),
        VIEW[3],
    ]);
    View {
        x0,
        y0,
        w: ((x1 - x0) * SCALE).max(1.) as u32,
        h: ((y1 - y0) * SCALE).max(1.) as u32,
    }
}

fn frames(timeline: &Timeline) -> Vec<usize> {
    if let Ok(text) = std::env::var("HS_RENDER_FRAMES") {
        return text
            .split(',')
            .filter_map(|v| v.trim().parse().ok())
            .collect();
    }
    let length = timeline.frames.len();
    let every = number("HS_RENDER_EVERY", EVERY)
        .max(length.div_ceil(MAX_CELLS))
        .max(1);
    (0..length).step_by(every).collect()
}

fn cell(skill: &str, timeline: &Timeline, frame: usize, view: &View) -> RgbaImage {
    let mut image = RgbaImage::from_pixel(view.w, view.h, BACKGROUND);
    grid(&mut image, view);
    let shapes = timeline.frames.get(frame).map_or(&[][..], Vec::as_slice);
    for shape in shapes {
        let layers = skill_sprites::layers(skill, &shape.object.name);
        for layer in layers.into_iter().flatten() {
            if shape.age < layer.from || layer.until.is_some_and(|until| shape.age >= until) {
                continue;
            }
            let (frames, index) = layer_frames(shape, layer, frame);
            if let Some((corner, size, alpha)) = placed(shape, layer, &frames, shape.height) {
                blit(
                    &mut image,
                    view,
                    &frames.images[index],
                    corner,
                    size,
                    alpha.min(1.),
                );
            }
        }
    }
    // As the preview: a sprited object's hitbox only while it can hit.
    let drawn =
        |shape: &&Shape| shape.active || skill_sprites::layers(skill, &shape.object.name).is_none();
    for shape in shapes.iter().filter(drawn) {
        hitbox_of(&mut image, view, shape);
    }
    square(&mut image, view, [0., 0.], 4., PLAYER);
    let lit = (timeline.hits.iter())
        .any(|&hit| (hit as usize..hit as usize + HIT_FLASH).contains(&frame));
    let color = if lit { DUMMY_HIT } else { DUMMY };
    ring(&mut image, view, timeline.dummy, DUMMY_RADIUS, color);
    image
}

fn grid(image: &mut RgbaImage, view: &View) {
    let (w, h) = (view.w as f32 / SCALE, view.h as f32 / SCALE);
    let first = |from: f32| (from / GRID_STEP).ceil() * GRID_STEP;
    let mut x = first(view.x0);
    while x < view.x0 + w {
        line(image, view, [x, view.y0], [x, view.y0 + h], GRID, 1.);
        x += GRID_STEP;
    }
    let mut y = first(view.y0);
    while y < view.y0 + h {
        line(image, view, [view.x0, y], [view.x0 + w, y], GRID, 1.);
        y += GRID_STEP;
    }
}

/// A frame scaled into the game-px rectangle at `corner`, `size` big, by nearest pixel.
fn blit(
    image: &mut RgbaImage,
    view: &View,
    source: &RenderImage,
    corner: [f32; 2],
    size: [f32; 2],
    alpha: f32,
) {
    let Some(bytes) = source.as_bytes(0) else {
        return;
    };
    let dims = source.size(0);
    let (sw, sh) = (dims.width.0.max(0) as u32, dims.height.0.max(0) as u32);
    let [x0, y0] = view.px(corner);
    let [x1, y1] = view.px([corner[0] + size[0], corner[1] + size[1]]);
    let (cw, ch) = (x1 - x0, y1 - y0);
    if cw <= 0. || ch <= 0. || sw == 0 || sh == 0 {
        return;
    }
    let span = |from: f32, to: f32, limit: u32| {
        (from.max(0.) as u32)..(to.min(limit as f32).max(0.) as u32)
    };
    for oy in span(y0, y1, view.h) {
        for ox in span(x0, x1, view.w) {
            let sx = ((ox as f32 + 0.5 - x0) / cw * sw as f32) as u32;
            let sy = ((oy as f32 + 0.5 - y0) / ch * sh as f32) as u32;
            if sx >= sw || sy >= sh {
                continue;
            }
            let i = ((sy * sw + sx) * 4) as usize;
            // GPUI keeps BGRA.
            let [b, g, r, a] = [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]];
            blend(
                image.get_pixel_mut(ox, oy),
                [r, g, b],
                f32::from(a) / 255. * alpha,
            );
        }
    }
}

fn blend(pixel: &mut Rgba<u8>, color: [u8; 3], alpha: f32) {
    if alpha <= 0. {
        return;
    }
    for (channel, value) in pixel.0.iter_mut().zip(color) {
        *channel = (f32::from(value) * alpha + f32::from(*channel) * (1. - alpha)).round() as u8;
    }
}

/// The object's mask lightly filled or its box edged, turned like the collision turns it; an
/// airborne object's outline is lifted by its height in the idle colour.
fn hitbox_of(image: &mut RgbaImage, view: &View, shape: &Shape) {
    let color = if shape.active { ACTIVE } else { IDLE };
    if shape.height > 0. {
        let lifted = [shape.pos[0], shape.pos[1] - shape.height];
        outline(image, view, shape, lifted, IDLE);
    }
    outline(image, view, shape, shape.pos, color);
}

fn outline(image: &mut RgbaImage, view: &View, shape: &Shape, pos: [f32; 2], color: Rgba<u8>) {
    let object = shape.object;
    let (sin, cos) = shape.angle.to_radians().sin_cos();
    let corner = |[x, y]: [f32; 2]| {
        let dx = (x - object.origin[0]) * shape.scale[0];
        let dy = (y - object.origin[1]) * shape.scale[1];
        [pos[0] + dx * cos + dy * sin, pos[1] + dy * cos - dx * sin]
    };
    if let Some(mask) = object.mask.as_deref().and_then(hitbox::mask) {
        // Each mask pixel turned about the origin, as the collision turns it.
        let half = (shape.scale[0].abs().max(shape.scale[1].abs()) / 2.).max(0.5);
        for (row, runs) in mask.rows.iter().enumerate() {
            for run in runs.as_chunks::<2>().0 {
                for col in run[0]..run[1] {
                    let x = object.at[0] + f32::from(col) + 0.5;
                    let at = corner([x, object.at[1] + row as f32 + 0.5]);
                    let from = view.px([at[0] - half, at[1] - half]);
                    let to = view.px([at[0] + half, at[1] + half]);
                    fill(image, from, to, color, MASK_ALPHA);
                }
            }
        }
        return;
    }
    let Some([x0, y0, x1, y1]) = object.bounds else {
        return square(image, view, pos, 2., color);
    };
    let corners = [[x0, y0], [x1 + 1., y0], [x1 + 1., y1 + 1.], [x0, y1 + 1.]].map(corner);
    for i in 0..4 {
        line(image, view, corners[i], corners[(i + 1) % 4], color, 1.);
    }
}

fn fill(image: &mut RgbaImage, from: [f32; 2], to: [f32; 2], color: Rgba<u8>, alpha: f32) {
    let (xa, xb) = (from[0].min(to[0]), from[0].max(to[0]));
    let (ya, yb) = (from[1].min(to[1]), from[1].max(to[1]));
    let (w, h) = image.dimensions();
    let span = |a: f32, b: f32, limit: u32| {
        (a.max(0.) as u32)..(b.ceil().min(limit as f32).max(0.) as u32)
    };
    for y in span(ya, yb, h) {
        for x in span(xa, xb, w) {
            blend(
                image.get_pixel_mut(x, y),
                [color[0], color[1], color[2]],
                alpha,
            );
        }
    }
}

fn line(image: &mut RgbaImage, view: &View, a: [f32; 2], b: [f32; 2], color: Rgba<u8>, alpha: f32) {
    let ([ax, ay], [bx, by]) = (view.px(a), view.px(b));
    let steps = ((bx - ax).abs().max((by - ay).abs()) * 2.).ceil().max(1.) as u32;
    let (w, h) = image.dimensions();
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let (x, y) = (ax + (bx - ax) * t, ay + (by - ay) * t);
        if x >= 0. && y >= 0. && (x as u32) < w && (y as u32) < h {
            blend(
                image.get_pixel_mut(x as u32, y as u32),
                [color[0], color[1], color[2]],
                alpha,
            );
        }
    }
}

fn ring(image: &mut RgbaImage, view: &View, centre: [f32; 2], radius: f32, color: Rgba<u8>) {
    let points = 64;
    let at = |i: u32| {
        let angle = i as f32 / points as f32 * std::f32::consts::TAU;
        [
            centre[0] + radius * angle.cos(),
            centre[1] + radius * angle.sin(),
        ]
    };
    for i in 0..points {
        line(image, view, at(i), at(i + 1), color, 1.);
    }
}

fn square(image: &mut RgbaImage, view: &View, centre: [f32; 2], half: f32, color: Rgba<u8>) {
    let from = view.px([centre[0] - half, centre[1] - half]);
    let to = view.px([centre[0] + half, centre[1] + half]);
    fill(image, from, to, color, 1.);
}

/// The cells in rows of `COLUMNS`, each edged in black.
fn sheet(cells: &[RgbaImage], view: &View) -> RgbaImage {
    let columns = COLUMNS.min(cells.len()).max(1);
    let rows = cells.len().div_ceil(columns).max(1);
    let (cw, ch) = (view.w + BORDER, view.h + BORDER);
    let mut sheet = RgbaImage::from_pixel(
        cw * columns as u32 + BORDER,
        ch * rows as u32 + BORDER,
        EDGE,
    );
    for (n, cell) in cells.iter().enumerate() {
        let (col, row) = ((n % columns) as u32, (n / columns) as u32);
        image::imageops::replace(
            &mut sheet,
            cell,
            i64::from(BORDER + col * cw),
            i64::from(BORDER + row * ch),
        );
    }
    sheet
}
