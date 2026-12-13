//! Interactive placement preview on a child of the existing task surface.
use ab_glyph::{Font, FontArc, ScaleFont, point};
use smithay_client_toolkit::{
    compositor::Region,
    shm::slot::{Buffer, SlotPool},
};
use starr_core::msg;
use starr_core::{
    fps::{Font as FpsFont, Settings as FpsSettings},
    geometry::{Canvas, Point, rescale_point},
    profile::Binding,
    profiles::{ElementKind, Layout},
    viewport::Zoom,
};
use std::{
    fs,
    time::{Duration, Instant},
};
use tiny_skia::{
    Color, FillRule, LineCap, Paint, PathBuilder, PixmapMut, Rect as SkRect, Stroke, Transform,
};
use wayland_client::{
    QueueHandle,
    protocol::{wl_shm, wl_subsurface::WlSubsurface, wl_surface::WlSurface},
};
use wayland_protocols::wp::viewporter::client::wp_viewport::WpViewport;

use super::{
    App, TaskObjectId,
    starr_editor::{self, Command},
};

const FONT: &str = "/usr/share/fonts/noto/NotoSans-Regular.ttf";
const FRAME_INTERVAL: Duration = Duration::from_millis(16);
const WHITE: [u8; 4] = [244, 246, 254, 255];
const ACCENT: [u8; 4] = [77, 212, 171, 255];
pub(super) const FPS_SIZE: [u32; 2] = [96, 28];

pub(super) struct Overlay {
    pub object: TaskObjectId,
    surface: WlSurface,
    role: WlSubsurface,
    viewport: WpViewport,
    above: WlSurface,
    buffers: [Buffer; 2],
    pool: SlotPool,
    font: FontArc,
    scale: f32,
    resolution: [u32; 2],
    pub frame: Option<Frame>,
    pub dimensions: ([u32; 2], [u32; 2]),
    next_frame: Instant,
    staged: Option<Frame>,
}

impl Overlay {
    pub fn new(
        app: &App,
        qh: &QueueHandle<App>,
        object: TaskObjectId,
        root: &WlSurface,
        above: &WlSurface,
        logical: [u32; 2],
        display: [u32; 2],
    ) -> Result<Self, String> {
        Self::new_at(app, qh, object, root, above, logical, display, [0; 2], FONT)
    }

    pub fn new_fps(
        app: &App,
        qh: &QueueHandle<App>,
        object: TaskObjectId,
        root: &WlSurface,
        above: &WlSurface,
        scale: u32,
        offset: [i32; 2],
        font: FpsFont,
    ) -> Result<Self, String> {
        let font = match font {
            FpsFont::Sans => FONT,
            FpsFont::Bold => "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            FpsFont::Mono => "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
            FpsFont::Serif => "/usr/share/fonts/noto/NotoSerif-Regular.ttf",
        };
        let display = FPS_SIZE.map(|n| (n * scale).div_ceil(120));
        Self::new_at(
            app, qh, object, root, above, FPS_SIZE, display, offset, font,
        )
    }

    fn new_at(
        app: &App,
        qh: &QueueHandle<App>,
        object: TaskObjectId,
        root: &WlSurface,
        above: &WlSurface,
        logical: [u32; 2],
        display: [u32; 2],
        [x, y]: [i32; 2],
        font_path: &str,
    ) -> Result<Self, String> {
        let bytes = fs::read(font_path)
            .or_else(|_| {
                let name = font_path.rsplit('/').next().unwrap_or_default();
                fs::read(format!("/usr/share/fonts/truetype/noto/{name}")).or_else(|_| {
                    let pattern = match name {
                        "NotoSans-Bold.ttf" => "Noto Sans:style=Bold",
                        "NotoSansMono-Regular.ttf" => "Noto Sans Mono",
                        "NotoSerif-Regular.ttf" => "Noto Serif",
                        _ => "Noto Sans",
                    };
                    let fallback = std::process::Command::new("fc-match")
                        .args(["-f", "%{file}", pattern])
                        .output()?;
                    fs::read(String::from_utf8_lossy(&fallback.stdout).trim())
                })
            })
            .map_err(|e| e.to_string())?;
        let font = FontArc::try_from_vec(bytes).map_err(|e| e.to_string())?;
        let ratio = (2560.0 / f64::from(display[0].max(display[1]))).min(1.0);
        let resolution = display.map(|value| (f64::from(value) * ratio).round().max(1.0) as u32);
        let [w, h] = resolution.map(|n| n as i32);
        let mut pool = SlotPool::new((w * h * 8) as usize, &app.shm).map_err(|e| e.to_string())?;
        let mut allocate = || {
            pool.create_buffer(w, h, w * 4, wl_shm::Format::Argb8888)
                .map(|(buffer, _)| buffer)
                .map_err(|e| e.to_string())
        };
        let buffers = [allocate()?, allocate()?];

        let empty = Region::new(&app.compositor).map_err(|e| e.to_string())?;
        let surface = app.compositor.create_surface(qh);
        surface.set_input_region(Some(empty.wl_region()));
        let role = app
            .layer_globals
            .subcompositor
            .get_subsurface(&surface, root, qh, ());
        role.set_desync();
        role.set_position(x, y);
        role.place_above(above);
        let viewport = app.viewporter.get_viewport(&surface, qh, ());
        viewport.set_destination(logical[0] as i32, logical[1] as i32);
        root.commit();

        Ok(Self {
            object,
            surface,
            role,
            viewport,
            above: above.clone(),
            buffers,
            pool,
            font,
            scale: w as f32 / logical[0] as f32,
            resolution,
            frame: None,
            dimensions: (logical, display),
            next_frame: Instant::now(),
            staged: None,
        })
    }

    pub fn surface(&self) -> &WlSurface {
        &self.surface
    }

    pub fn stack_above(&mut self, above: &WlSurface) {
        if self.above != *above {
            self.role.place_above(above);
            self.above = above.clone();
        }
    }

    pub fn deadline(&self, now: Instant) -> Option<Instant> {
        (self.staged.is_some() && self.next_frame > now).then_some(self.next_frame)
    }

    pub fn stage(&mut self, frame: Frame) {
        self.staged = (self.frame.as_ref() != Some(&frame)).then_some(frame);
    }

    pub fn draw_editor(&mut self) -> Result<bool, String> {
        let now = Instant::now();
        let Some(frame) = self.staged.as_ref() else {
            return Ok(false);
        };
        if now < self.next_frame {
            return Ok(false);
        }
        let [w, h] = self.resolution;
        for buffer in &self.buffers {
            let Some(bytes) = self.pool.canvas(buffer) else {
                continue;
            };
            let pixels = PixmapMut::from_bytes(bytes, w, h).ok_or(msg::BAD_BUFFER.get())?;
            frame.render(
                Scene {
                    pixels,
                    scale: self.scale,
                    logical: self.dimensions.0,
                },
                &self.font,
            );
            for pixel in bytes.chunks_exact_mut(4) {
                pixel.swap(0, 2);
            }
            buffer.attach_to(&self.surface).map_err(|e| e.to_string())?;
            self.surface.damage_buffer(0, 0, w as i32, h as i32);
            self.surface.commit();
            self.frame = self.staged.take();
            self.next_frame = now + FRAME_INTERVAL;
            return Ok(true);
        }
        Ok(false)
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.viewport.destroy();
        self.role.destroy();
        self.surface.destroy();
    }
}

struct Scene<'a> {
    pixels: PixmapMut<'a>,
    scale: f32,
    logical: [u32; 2],
}

impl Scene<'_> {
    fn transform(&self) -> Transform {
        Transform::from_scale(self.scale, self.scale)
    }

    fn paint(color: [u8; 4]) -> Paint<'static> {
        let [r, g, b, a] = color;
        let mut paint = Paint::default();
        paint.set_color_rgba8(r, g, b, a);
        paint.anti_alias = true;
        paint
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [u8; 4]) {
        if let Some(rect) = SkRect::from_xywh(x, y, w, h) {
            let transform = self.transform();
            self.pixels
                .fill_rect(rect, &Self::paint(color), transform, None);
        }
    }

    fn dot(&mut self, [x, y]: [f32; 2], radius: f32, color: [u8; 4]) {
        let mut builder = PathBuilder::new();
        builder.push_circle(x, y, radius);
        if let Some(path) = builder.finish() {
            let transform = self.transform();
            self.pixels.fill_path(
                &path,
                &Self::paint(color),
                FillRule::Winding,
                transform,
                None,
            );
        }
    }

    fn ring(&mut self, [x, y]: [f32; 2], radius: f32, width: f32, color: [u8; 4]) {
        let mut builder = PathBuilder::new();
        builder.push_circle(x, y, radius);
        self.stroke(builder, width + 2.0, [10, 14, 23, 180]);
        let mut builder = PathBuilder::new();
        builder.push_circle(x, y, radius);
        self.stroke(builder, width, color);
    }

    fn line(&mut self, points: &[[f32; 2]], width: f32, color: [u8; 4]) {
        let mut builder = PathBuilder::new();
        let Some(([x, y], rest)) = points.split_first() else {
            return;
        };
        builder.move_to(*x, *y);
        for [x, y] in rest {
            builder.line_to(*x, *y);
        }
        self.stroke(builder, width, color);
    }

    fn stroke(&mut self, builder: PathBuilder, width: f32, color: [u8; 4]) {
        let Some(path) = builder.finish() else { return };
        let transform = self.transform();
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        self.pixels
            .stroke_path(&path, &Self::paint(color), &stroke, transform, None);
    }

    fn text(&mut self, font: &FontArc, at: [f32; 2], size: f32, text: &str) {
        self.text_color(font, at, size, text, WHITE);
    }

    fn keycap(&mut self, rect: Rect, text: &str, color: [u8; 4], font: &FontArc) {
        let [x, y, w, h] = rect.0.map(|n| n as f32);
        let label = font.as_scaled(HINT_FONT);
        let width: f32 = text
            .chars()
            .map(|ch| label.h_advance(label.glyph_id(ch)))
            .sum();
        self.rect(x, y, w, h, [13, 19, 30, 214]);
        self.rect(x + 2.0, y + h - 2.0, w - 4.0, 1.0, color);
        self.text(font, [x + (w - width) / 2.0, y + 15.0], HINT_FONT, text);
    }

    fn controls(&mut self, hints: &[Hint], reserved: &[Rect], font: &FontArc) {
        let label = font.as_scaled(HINT_FONT);
        let chip_width = |text: &str| {
            let advance: f32 = text
                .chars()
                .map(|ch| label.h_advance(label.glyph_id(ch)))
                .sum();
            f64::from(advance.ceil() + 14.0).max(23.0)
        };
        let mut occupied = reserved.to_vec();
        for hint in hints {
            let color = element_color(hint.kind);
            match &hint.binding {
                HintBinding::Directions(labels) => {
                    let width = labels
                        .iter()
                        .map(|label| chip_width(label))
                        .fold(0., f64::max);
                    let gap = 3.0;
                    let step_x = width + gap;
                    let step_y = HINT_HEIGHT + gap;
                    let rect = place_hint(
                        hint.point,
                        [width + step_x * 2.0, HINT_HEIGHT + step_y * 2.0],
                        self.logical,
                        &occupied,
                    );
                    let [x, y, _, _] = rect.0;
                    self.hint_anchor(hint.point, rect, color);
                    for (label, (column, row)) in
                        labels.iter().zip([(1, 0), (0, 1), (1, 2), (2, 1)])
                    {
                        self.keycap(
                            Rect([
                                x + f64::from(column) * step_x,
                                y + f64::from(row) * step_y,
                                width,
                                HINT_HEIGHT,
                            ]),
                            label,
                            color,
                            font,
                        );
                    }
                    occupied.push(rect);
                }
                HintBinding::Key(key) => {
                    let rect = place_hint(
                        hint.point,
                        [chip_width(key), HINT_HEIGHT],
                        self.logical,
                        &occupied,
                    );
                    self.hint_anchor(hint.point, rect, color);
                    self.keycap(rect, key, color, font);
                    occupied.push(rect);
                }
            }
        }
    }

    fn hint_anchor(&mut self, anchor: Point, rect: Rect, color: [u8; 4]) {
        let [x, y, w, h] = rect.0;
        let edge = [anchor[0].clamp(x, x + w), anchor[1].clamp(y, y + h)];
        if edge != anchor {
            let line = [anchor.map(|n| n as f32), edge.map(|n| n as f32)];
            self.line(&line, 2.0, [13, 19, 30, 184]);
            self.line(&line, 0.9, color);
            self.dot(line[0], 2.0, color);
        }
    }

    fn text_color(
        &mut self,
        font: &FontArc,
        [x, y]: [f32; 2],
        size: f32,
        text: &str,
        color: [u8; 4],
    ) {
        let scaled = font.as_scaled(size * self.scale);
        let y = y * self.scale;
        let mut x = x * self.scale;
        let width = self.pixels.width() as usize;
        let height = self.pixels.height() as usize;
        let pixels = self.pixels.data_mut();
        for ch in text.chars() {
            let id = scaled.glyph_id(ch);
            let glyph = id.with_scale_and_position(scaled.scale, point(x, y));
            x += scaled.h_advance(id);
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                outlined.draw(|dx, dy, coverage| {
                    let x = bounds.min.x as i32 + dx as i32;
                    let y = bounds.min.y as i32 + dy as i32;
                    if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
                        return;
                    }
                    let offset = (y as usize * width + x as usize) * 4;
                    let alpha = coverage.clamp(0.0, 1.0);
                    for i in 0..4 {
                        pixels[offset + i] = (f32::from(color[i]) * alpha
                            + f32::from(pixels[offset + i]) * (1.0 - alpha))
                            as u8;
                    }
                });
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect(pub [f64; 4]);

impl Rect {
    pub fn contains(self, point: Point) -> bool {
        let [x, y, w, h] = self.0;
        (x..x + w).contains(&point[0]) && (y..y + h).contains(&point[1])
    }

    fn touches(self, other: Self) -> bool {
        let [x, y, w, h] = self.0;
        let [ox, oy, ow, oh] = other.0;
        let gap = 3.0;
        x < ox + ow + gap && ox < x + w + gap && y < oy + oh + gap && oy < y + h + gap
    }
}

const HINT_HEIGHT: f64 = 21.0;
const HINT_FONT: f32 = 17.0;

fn element_color(kind: ElementKind) -> [u8; 4] {
    match kind {
        ElementKind::Move => ACCENT,
        ElementKind::Tap => [253, 199, 110, 255],
        ElementKind::Aim => [143, 191, 255, 255],
        ElementKind::TapAim => [195, 164, 255, 255],
    }
}

fn place_hint(point: Point, [w, h]: Point, logical: [u32; 2], occupied: &[Rect]) -> Rect {
    let [max_x, max_y] = logical.map(f64::from);
    let place = |dx: f64, dy: f64| {
        Rect([
            (point[0] - w / 2.0 + dx).clamp(2.0, (max_x - w - 2.0).max(2.0)),
            (point[1] - h / 2.0 + dy).clamp(2.0, (max_y - h - 2.0).max(2.0)),
            w,
            h,
        ])
    };
    let centered = place(0.0, 0.0);
    let open = |rect: Rect| occupied.iter().all(|other| !rect.touches(*other));
    if open(centered) {
        return centered;
    }
    // Keep hints close to their touch positions even for neighboring actions.
    let around = [
        (0.0, -1.0),
        (-1.0, 0.0),
        (1.0, 0.0),
        (0.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (-1.0, 1.0),
        (1.0, 1.0),
    ];
    for ring in [1.0, 2.0, 3.0] {
        for (x, y) in around {
            let candidate = place(x * ring * (w * 0.5 + 13.0), y * ring * (h * 0.5 + 14.0));
            if open(candidate) {
                return candidate;
            }
        }
    }
    centered
}

#[derive(PartialEq)]
enum HintBinding {
    Directions([String; 4]),
    Key(String),
}

#[derive(PartialEq)]
struct Hint {
    point: Point,
    binding: HintBinding,
    kind: ElementKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    Normal,
    Accent,
    Row,
}

#[derive(PartialEq)]
pub struct Button {
    rect: Rect,
    title: String,
    pub command: Command,
    tone: Tone,
}

#[derive(PartialEq)]
struct Caption {
    point: Point,
    size: f32,
    value: String,
}

#[derive(PartialEq)]
struct Marker {
    point: Point,
    radius: f64,
    name: String,
    binding: String,
    kind: ElementKind,
    selected: bool,
}

#[derive(Default, PartialEq)]
pub struct Frame {
    pub editing: bool,
    pub zoom: Zoom,
    pub buttons: Vec<Button>,
    pub focus: Option<usize>,
    pub canvas: Option<Canvas>,
    pub origin: Option<Point>,
    pub scroll_max: usize,
    pub status: String,
    fps: Option<(usize, Option<usize>, FpsSettings)>,
    panels: Vec<Rect>,
    captions: Vec<Caption>,
    marks: Vec<Marker>,
    hints: Option<Vec<Hint>>,
}

impl Frame {
    pub fn has_controls(&self) -> bool {
        self.hints.as_ref().is_some_and(|hints| !hints.is_empty())
    }

    pub fn controls(
        layout: &Layout,
        canvas: Canvas,
        (display, logical): ([u32; 2], [u32; 2]),
        reserved: Vec<Rect>,
        label: impl Fn(&Binding) -> String,
    ) -> Self {
        let mut hints = Vec::new();
        for element in layout
            .elements
            .iter()
            .filter(|element| element.enabled && element.shape.ready())
        {
            let mut labels = element
                .shape
                .slots()
                .iter()
                .filter_map(|&slot| element.shape.binding(slot))
                .map(|binding| starr_editor::ellipsis(&label(binding), 8));
            let kind = element.shape.kind();
            let binding = if kind == ElementKind::Move {
                HintBinding::Directions(std::array::from_fn(|_| {
                    labels.next().expect("validated movement slot")
                }))
            } else {
                HintBinding::Key(labels.next().expect("validated action slot"))
            };
            let point = rescale_point(canvas.position(element.shape.point()), display, logical);
            hints.push(Hint {
                point,
                binding,
                kind,
            });
        }
        hints.sort_by_key(|hint| hint.kind != ElementKind::Move);
        Self {
            hints: Some(hints),
            panels: reserved,
            ..Self::default()
        }
    }

    pub fn fps(value: usize, submitted: Option<usize>, style: FpsSettings) -> Self {
        Self {
            fps: Some((value, submitted, style)),
            ..Self::default()
        }
    }

    pub fn badge(enabled: bool) -> Self {
        let mut frame = Self::default();
        frame.status = if enabled {
            msg::CONTROLS_ON.get()
        } else {
            msg::CONTROLS_PAUSED.get()
        }
        .into();
        frame.panel(starr_editor::BADGE);
        let point = [25.0, 30.0];
        frame.marks.push(Marker {
            point,
            radius: 0.0,
            name: String::new(),
            binding: String::new(),
            kind: ElementKind::Move,
            selected: enabled,
        });
        frame.caption([36.0, 36.0], 16.0, "Starr");
        frame
    }

    pub fn panel(&mut self, rect: Rect) {
        self.panels.push(rect);
    }

    pub fn button(&mut self, rect: Rect, title: &str, command: Command, tone: Tone) {
        self.buttons.push(Button {
            rect,
            title: title.into(),
            command,
            tone,
        });
    }

    pub fn mark(
        &mut self,
        point: Point,
        radius: f64,
        name: String,
        binding: String,
        kind: ElementKind,
        selected: bool,
    ) {
        self.marks.push(Marker {
            point,
            radius,
            name,
            binding,
            kind,
            selected,
        });
    }

    pub fn caption(&mut self, point: Point, size: f32, value: impl Into<String>) {
        self.captions.push(Caption {
            point,
            size,
            value: value.into(),
        });
    }

    pub fn button_at(&self, point: Point) -> Option<(usize, Command)> {
        let i = self.buttons.iter().rposition(|b| b.rect.contains(point))?;
        Some((i, self.buttons[i].command.clone()))
    }

    pub fn over_panel(&self, point: Point) -> bool {
        self.panels.iter().any(|panel| panel.contains(point))
    }

    pub fn semantic_buttons(&self) -> impl Iterator<Item = (Rect, &str, &Command)> {
        self.buttons
            .iter()
            .map(|b| (b.rect, b.title.as_str(), &b.command))
    }

    fn render(&self, mut scene: Scene<'_>, font: &FontArc) {
        if let Some((value, submitted, settings)) = self.fps {
            let [r, g, b] = settings.color;
            let label = settings.format.label(submitted, value);
            let size = (134.0 / label.chars().count() as f32).min(21.0);
            let foreground = if settings.transparent {
                scene.pixels.fill(Color::TRANSPARENT);
                for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    scene.text_color(font, [10.0 + dx, 20.0 + dy], size, &label, [0, 0, 0, 255]);
                }
                WHITE
            } else {
                scene.pixels.fill(Color::from_rgba8(r, g, b, 255));
                if settings.dark_text() {
                    [0, 0, 0, 255]
                } else {
                    [255; 4]
                }
            };
            scene.text_color(font, [10.0, 20.0], size, &label, foreground);
            return;
        }
        if let Some(hints) = &self.hints {
            scene.pixels.fill(Color::TRANSPARENT);
            scene.controls(hints, &self.panels, font);
            return;
        }
        const PANEL_DARK: [u8; 4] = [16, 23, 35, 249];
        const BUTTON: [u8; 4] = [37, 49, 65, 255];
        const ROW: [u8; 4] = [26, 37, 52, 255];
        const MUTED: [u8; 4] = [152, 165, 186, 255];

        scene.pixels.fill(if self.editing {
            Color::from_rgba8(11, 16, 24, 35)
        } else {
            Color::TRANSPARENT
        });
        if let Some(canvas) = self.canvas {
            let [x, y] = canvas.origin.map(|p| p as f32 + 1.0);
            let [right, bottom] = canvas.position([1.0, 1.0]).map(|p| p as f32 - 1.0);
            scene.line(
                &[[x, y], [right, y], [right, bottom], [x, bottom], [x, y]],
                1.5,
                MUTED,
            );
        }
        let marks = if self.editing {
            self.marks.as_slice()
        } else {
            &[]
        };
        let mut occupied = self.panels.clone();
        occupied.extend(marks.iter().map(|mark| {
            let [x, y] = mark.point;
            Rect([x - 11.0, y - 11.0, 22.0, 22.0])
        }));
        let mut labels = Vec::with_capacity(marks.len());
        for mark in marks {
            let point = mark.point.map(|p| p as f32);
            let color = element_color(mark.kind);
            let radius = (mark.radius as f32).max(10.0);
            scene.ring(
                point,
                radius,
                if mark.selected { 6.0 } else { 4.0 },
                PANEL_DARK,
            );
            scene.ring(point, radius, if mark.selected { 3.0 } else { 1.5 }, color);
            scene.dot(point, 5.0, color);
            let [x, y] = mark.point;
            let name = &mark.name;
            let bind = starr_editor::ellipsis(&mark.binding, 26);
            let width =
                ((name.chars().count().max(bind.chars().count()) as f64) * 7.6 + 17.0).max(72.0);
            let offset = width / 2.0 + 15.0;
            let side = if x + offset + width / 2.0 + 2.0 <= f64::from(scene.logical[0]) {
                offset
            } else {
                -offset
            };
            let rect = place_hint([x + side, y - 5.0], [width, 38.0], scene.logical, &occupied);
            occupied.push(rect);
            scene.hint_anchor(mark.point, rect, color);
            labels.push((rect, color, name, bind));
        }
        for (rect, color, name, bind) in labels {
            let [left, top, width, _] = rect.0.map(|n| n as f32);
            scene.rect(left, top, width, 38.0, PANEL_DARK);
            scene.rect(left, top, 2.0, 38.0, color);
            scene.text(font, [left + 7.0, top + 15.0], 13.0, name);
            scene.text(font, [left + 7.0, top + 31.0], 12.0, &bind);
        }
        if let Some(origin) = self.origin {
            let [x, y] = origin.map(|p| p as f32);
            scene.dot([x, y], 11.0, PANEL_DARK);
            scene.line(&[[x - 8.0, y], [x + 8.0, y]], 2.0, WHITE);
            scene.line(&[[x, y - 8.0], [x, y + 8.0]], 2.0, WHITE);
        }
        for panel in &self.panels {
            let [x, y, w, h] = panel.0.map(|p| p as f32);
            scene.rect(x, y, w, h, PANEL_DARK);
        }
        if !self.editing
            && let Some(mark) = self.marks.first()
        {
            scene.dot(
                mark.point.map(|p| p as f32),
                4.0,
                if mark.selected { ACCENT } else { MUTED },
            );
        }
        for (i, button) in self.buttons.iter().enumerate() {
            let [x, y, w, h] = button.rect.0.map(|p| p as f32);
            let color = match button.tone {
                Tone::Normal => BUTTON,
                Tone::Accent => [29, 86, 74, 255],
                Tone::Row => ROW,
            };
            if self.focus == Some(i) {
                scene.rect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, ACCENT);
            }
            scene.rect(x, y, w, h, color);
            let max = ((w - 12.0) / 7.0).max(2.0) as usize;
            scene.text(
                font,
                [x + 7.0, y + h * 0.68],
                13.0,
                &starr_editor::ellipsis(&button.title, max),
            );
        }
        for caption in &self.captions {
            scene.text(
                font,
                caption.point.map(|p| p as f32),
                caption.size,
                &caption.value,
            );
        }
    }
}
