//! The editable screenshot document: shapes kept as objects (so they can be selected, moved,
//! restyled and reordered), orientation, crop and frame, plus snapshot undo history.
//!
//! Coordinate spaces, all in image pixels:
//! - source: the captured bitmap. Shapes are stored here, so rotating or flipping keeps them on
//!   the content they mark.
//! - oriented: the source after flip then rotation. Crops live here, and every edit and hit test
//!   happens here, on shapes mapped with [`Orient::fwd`].
//! - output: the cropped oriented image, offset by the frame padding when the frame is on.
//!
//! The model follows edit.here's image document (MIT, Copyright (c) 2026 OpenCore): whole
//! document snapshots in history, crop/rotation/flip/frame as document fields, text upright.

use crate::render;
use image::RgbaImage;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}

pub const fn pt(x: f32, y: f32) -> Pt {
    Pt { x, y }
}

impl std::ops::Add for Pt {
    type Output = Pt;
    fn add(self, o: Pt) -> Pt {
        pt(self.x + o.x, self.y + o.y)
    }
}

impl std::ops::Sub for Pt {
    type Output = Pt;
    fn sub(self, o: Pt) -> Pt {
        pt(self.x - o.x, self.y - o.y)
    }
}

/// Axis-aligned rectangle with non-negative size.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn spanning(a: Pt, b: Pt) -> Rect {
        Rect {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
            w: (a.x - b.x).abs(),
            h: (a.y - b.y).abs(),
        }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    /// Top-left, top-right, bottom-right, bottom-left.
    pub fn corners(&self) -> [Pt; 4] {
        [
            pt(self.x, self.y),
            pt(self.right(), self.y),
            pt(self.right(), self.bottom()),
            pt(self.x, self.bottom()),
        ]
    }

    pub fn contains(&self, p: Pt, pad: f32) -> bool {
        p.x >= self.x - pad
            && p.x <= self.right() + pad
            && p.y >= self.y - pad
            && p.y <= self.bottom() + pad
    }

    pub fn offset(self, d: Pt) -> Rect {
        Rect {
            x: self.x + d.x,
            y: self.y + d.y,
            ..self
        }
    }

    pub fn union(self, o: Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Rect {
            x,
            y,
            w: self.right().max(o.right()) - x,
            h: self.bottom().max(o.bottom()) - y,
        }
    }

    /// Whole-pixel rect clamped to `width` x `height`: (x0, y0, x1, y1).
    pub fn pixels(&self, width: u32, height: u32) -> (u32, u32, u32, u32) {
        let clamp = |v: f32, max: u32| v.round().clamp(0., max as f32) as u32;
        (
            clamp(self.x, width),
            clamp(self.y, height),
            clamp(self.right(), width),
            clamp(self.bottom(), height),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedactStyle {
    Pixelate,
    Blur,
    Black,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Pen(Vec<Pt>),
    Arrow(Pt, Pt),
    Rectangle(Rect),
    /// Translucent box that keeps text readable (the ShareX highlight).
    Highlight(Rect),
    /// Text with its top-left corner at the point. Text stays upright when the image rotates.
    Text(Pt, String),
    /// Pixelate, blur or black out a box. `strength` is 0..1.
    Redact(Rect, RedactStyle, f32),
    /// Dims everything outside the box.
    Spotlight(Rect),
    /// A numbered step marker: a filled disc with its number, centered on the point.
    Step(Pt, u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub kind: Kind,
    pub color: [u8; 3],
    /// Stroke width in pixels. Text uses `size * TEXT_SIZE_FACTOR` as its font size.
    pub size: f32,
}

/// Text height relative to the stroke size, as in edit.here.
pub const TEXT_SIZE_FACTOR: f32 = 5.;

impl Shape {
    /// The same shape with every point passed through `f`. Rects map by two opposite corners,
    /// which is exact for the quarter turns and flips used here.
    pub fn map(&self, f: impl Fn(Pt) -> Pt) -> Shape {
        let rect = |r: &Rect| Rect::spanning(f(pt(r.x, r.y)), f(pt(r.right(), r.bottom())));
        let kind = match &self.kind {
            Kind::Pen(points) => Kind::Pen(points.iter().map(|&p| f(p)).collect()),
            Kind::Arrow(a, b) => Kind::Arrow(f(*a), f(*b)),
            Kind::Rectangle(r) => Kind::Rectangle(rect(r)),
            Kind::Highlight(r) => Kind::Highlight(rect(r)),
            Kind::Text(at, text) => Kind::Text(f(*at), text.clone()),
            Kind::Redact(r, style, strength) => Kind::Redact(rect(r), *style, *strength),
            Kind::Spotlight(r) => Kind::Spotlight(rect(r)),
            Kind::Step(at, n) => Kind::Step(f(*at), *n),
        };
        Shape { kind, ..self.clone() }
    }

    pub fn font_size(&self) -> f32 {
        self.size * TEXT_SIZE_FACTOR
    }

    /// A step marker's radius: it grows with the stroke size so markers match the arrows.
    pub fn step_radius(&self) -> f32 {
        7. + self.size * 2.
    }

    /// The box this shape resizes by: rect shapes and text. Arrows resize by their ends.
    pub fn rect(&self) -> Option<Rect> {
        match &self.kind {
            Kind::Rectangle(r) | Kind::Highlight(r) | Kind::Redact(r, ..) | Kind::Spotlight(r) => {
                Some(*r)
            }
            _ => None,
        }
    }

    /// Bounds including stroke width, in the shape's own space.
    pub fn bounds(&self) -> Rect {
        let pad = self.size / 2.;
        let grow = |r: Rect| Rect {
            x: r.x - pad,
            y: r.y - pad,
            w: r.w + 2. * pad,
            h: r.h + 2. * pad,
        };
        match &self.kind {
            Kind::Pen(points) => grow(
                points
                    .iter()
                    .fold(Rect::spanning(points[0], points[0]), |r, &p| {
                        r.union(Rect::spanning(p, p))
                    }),
            ),
            Kind::Arrow(a, b) => {
                let head = render::arrow_head(self.size).1;
                let r = Rect::spanning(*a, *b);
                Rect {
                    x: r.x - head,
                    y: r.y - head,
                    w: r.w + 2. * head,
                    h: r.h + 2. * head,
                }
            }
            Kind::Text(at, text) => {
                let (w, h) = render::text_size(text, self.font_size());
                Rect {
                    x: at.x,
                    y: at.y,
                    w: w.max(self.font_size() * 0.3),
                    h,
                }
            }
            Kind::Rectangle(r) => grow(*r),
            Kind::Highlight(r) | Kind::Redact(r, ..) | Kind::Spotlight(r) => *r,
            Kind::Step(at, _) => {
                let r = self.step_radius();
                Rect { x: at.x - r, y: at.y - r, w: 2. * r, h: 2. * r }
            }
        }
    }

    /// Whether `p` touches the shape, within `tolerance` pixels.
    pub fn hit(&self, p: Pt, tolerance: f32) -> bool {
        let reach = self.size / 2. + tolerance;
        match &self.kind {
            Kind::Pen(points) => {
                points.len() == 1 && distance(p, points[0], points[0]) <= reach
                    || points.windows(2).any(|s| distance(p, s[0], s[1]) <= reach)
            }
            Kind::Arrow(a, b) => distance(p, *a, *b) <= reach,
            Kind::Rectangle(r) => r.contains(p, reach) && !inset(*r, reach).contains(p, 0.),
            Kind::Text(..) => self.bounds().contains(p, tolerance),
            Kind::Step(at, _) => distance(p, *at, *at) <= self.step_radius() + tolerance,
            Kind::Highlight(r) | Kind::Redact(r, ..) | Kind::Spotlight(r) => {
                r.contains(p, tolerance)
            }
        }
    }

    /// Whether a just-drawn shape is big enough to keep.
    pub fn is_visible(&self) -> bool {
        match &self.kind {
            Kind::Pen(_) => true,
            Kind::Arrow(a, b) => (*a - *b).x.hypot((*a - *b).y) >= 2.,
            Kind::Text(_, text) => !text.trim().is_empty(),
            Kind::Step(..) => true,
            _ => self.rect().is_some_and(|r| r.w >= 2. && r.h >= 2.),
        }
    }

    /// Resize handles: the box corners, or the arrow's two ends. Text and pen strokes only move.
    pub fn handles(&self) -> Vec<Pt> {
        match &self.kind {
            Kind::Arrow(a, b) => vec![*a, *b],
            _ => self.rect().map(|r| r.corners().to_vec()).unwrap_or_default(),
        }
    }

    /// Moves handle `index` (from [`Shape::handles`]) to `p`, keeping a box's opposite corner fixed.
    pub fn drag_handle(&mut self, index: usize, fixed: Pt, p: Pt) {
        match &mut self.kind {
            Kind::Arrow(a, b) => *(if index == 0 { a } else { b }) = p,
            Kind::Rectangle(r) | Kind::Highlight(r) | Kind::Redact(r, ..) | Kind::Spotlight(r) => {
                *r = Rect::spanning(fixed, p);
            }
            Kind::Pen(_) | Kind::Text(..) | Kind::Step(..) => {}
        }
    }
}

fn inset(r: Rect, by: f32) -> Rect {
    Rect {
        x: r.x + by,
        y: r.y + by,
        w: (r.w - 2. * by).max(0.),
        h: (r.h - 2. * by).max(0.),
    }
}

/// Distance from `p` to the segment `a`-`b`.
pub fn distance(p: Pt, a: Pt, b: Pt) -> f32 {
    let (d, v) = (b - a, p - a);
    let length = d.x * d.x + d.y * d.y;
    let t = if length == 0. {
        0.
    } else {
        ((v.x * d.x + v.y * d.y) / length).clamp(0., 1.)
    };
    (v.x - t * d.x).hypot(v.y - t * d.y)
}

/// Frame background: none (transparent), one of [`render::PRESETS`], or a solid color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Background {
    None,
    Preset(usize),
    Solid([u8; 3]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub enabled: bool,
    pub background: Background,
    /// Output pixels around the image.
    pub padding: f32,
    /// Corner radius of the image, in output pixels.
    pub radius: f32,
    pub shadow: bool,
}

impl Frame {
    /// edit.here's defaults: Dusk, with padding and radius sized to the image.
    fn for_size(width: u32, height: u32) -> Frame {
        let longest = width.max(height) as f32;
        Frame {
            enabled: false,
            background: Background::Preset(0),
            padding: (longest * 0.06).clamp(24., 400.).round(),
            radius: (longest * 0.015).clamp(8., 120.).round(),
            shadow: true,
        }
    }
}

/// Maps between source and oriented space: flip horizontally, then turn clockwise.
#[derive(Clone, Copy, Debug)]
pub struct Orient {
    pub turns: u8,
    pub flip: bool,
    /// Source size.
    pub width: f32,
    pub height: f32,
}

impl Orient {
    pub fn size(&self) -> (f32, f32) {
        if self.turns % 2 == 1 {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        }
    }

    pub fn fwd(&self, p: Pt) -> Pt {
        let (mut w, mut h) = (self.width, self.height);
        let mut p = if self.flip { pt(w - p.x, p.y) } else { p };
        for _ in 0..self.turns {
            p = pt(h - p.y, p.x);
            std::mem::swap(&mut w, &mut h);
        }
        p
    }

    pub fn inv(&self, p: Pt) -> Pt {
        let (mut w, mut h) = self.size();
        let mut p = p;
        for _ in 0..self.turns {
            // Undo one clockwise turn: (x, y) in (w, h) came from (y, w - x).
            p = pt(p.y, w - p.x);
            std::mem::swap(&mut w, &mut h);
        }
        if self.flip { pt(self.width - p.x, p.y) } else { p }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Document {
    /// Paint order: later shapes draw on top.
    pub shapes: Vec<Shape>,
    /// Clockwise quarter turns, 0..4.
    pub turns: u8,
    pub flip: bool,
    /// Crop in oriented space, whole pixels. `None` keeps the whole image.
    pub crop: Option<Rect>,
    pub frame: Frame,
}

impl Document {
    /// Rotates 90° clockwise, carrying the crop along.
    pub fn rotate(&mut self, oriented: (f32, f32)) {
        let h = oriented.1;
        self.crop = self
            .crop
            .map(|c| Rect::spanning(pt(h - c.y, c.x), pt(h - c.bottom(), c.right())));
        self.turns = (self.turns + 1) % 4;
    }

    /// Flips the oriented image horizontally, carrying the crop along.
    pub fn flip(&mut self, oriented: (f32, f32)) {
        // A visual horizontal flip after `turns` clockwise turns is a source flip combined with
        // the same turns only when the turn count is even; odd turns flip the source vertically,
        // which is a horizontal flip plus a half turn.
        self.flip = !self.flip;
        if self.turns % 2 == 1 {
            self.turns = (self.turns + 2) % 4;
        }
        let w = oriented.0;
        self.crop = self.crop.map(|c| Rect {
            x: w - c.right(),
            ..c
        });
    }
}

/// Where the output image sits: the visible oriented rect and the frame padding around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Visible part of the oriented image.
    pub visible: Rect,
    pub padding: f32,
}

impl Layout {
    pub fn to_output(&self, p: Pt) -> Pt {
        pt(
            p.x - self.visible.x + self.padding,
            p.y - self.visible.y + self.padding,
        )
    }

    pub fn from_output(&self, p: Pt) -> Pt {
        pt(
            p.x + self.visible.x - self.padding,
            p.y + self.visible.y - self.padding,
        )
    }
}

/// The source bitmap and the document history. `live` holds the document while a gesture is in
/// progress; it becomes one undo step on [`Editor::commit`].
pub struct Editor {
    pub source: RgbaImage,
    history: Vec<Document>,
    index: usize,
    live: Option<Document>,
}

impl Editor {
    pub fn new(source: RgbaImage) -> Self {
        let (w, h) = source.dimensions();
        let document = Document {
            shapes: Vec::new(),
            turns: 0,
            flip: false,
            crop: None,
            frame: Frame::for_size(w, h),
        };
        Self {
            source,
            history: vec![document],
            index: 0,
            live: None,
        }
    }

    /// The document as currently shown, including a gesture in progress.
    pub fn doc(&self) -> &Document {
        self.live.as_ref().unwrap_or(&self.history[self.index])
    }

    /// Starts or continues a gesture and returns the document to change.
    pub fn edit(&mut self) -> &mut Document {
        self.live
            .get_or_insert_with(|| self.history[self.index].clone())
    }

    /// Ends the gesture; records an undo step when the document changed.
    pub fn commit(&mut self) {
        if let Some(live) = self.live.take()
            && live != self.history[self.index]
        {
            self.history.truncate(self.index + 1);
            self.history.push(live);
            self.index += 1;
        }
    }

    pub fn cancel(&mut self) {
        self.live = None;
    }

    pub fn can_undo(&self) -> bool {
        self.index > 0
    }

    pub fn can_redo(&self) -> bool {
        self.index + 1 < self.history.len()
    }

    pub fn undo(&mut self) {
        self.live = None;
        self.index = self.index.saturating_sub(1);
    }

    pub fn redo(&mut self) {
        self.live = None;
        if self.can_redo() {
            self.index += 1;
        }
    }

    pub fn orient(&self) -> Orient {
        let doc = self.doc();
        Orient {
            turns: doc.turns,
            flip: doc.flip,
            width: self.source.width() as f32,
            height: self.source.height() as f32,
        }
    }

    /// Stores a whole-pixel crop in oriented space, keeping at least one source pixel per axis.
    pub fn set_crop(&mut self, rect: Rect) {
        let (w, h) = self.orient().size();
        let x0 = rect.x.round().clamp(0., (w - 1.).max(0.));
        let y0 = rect.y.round().clamp(0., (h - 1.).max(0.));
        let x1 = rect.right().round().clamp((x0 + 1.).min(w), w);
        let y1 = rect.bottom().round().clamp((y0 + 1.).min(h), h);
        let rect = Rect::spanning(pt(x0, y0), pt(x1, y1));
        self.edit().crop = (rect != Rect { x: 0., y: 0., w, h }).then_some(rect);
    }

    /// Output placement. `uncropped` shows the whole oriented image without the frame, for the
    /// crop tool.
    pub fn layout(&self, uncropped: bool) -> Layout {
        let doc = self.doc();
        let (w, h) = self.orient().size();
        let whole = Rect { x: 0., y: 0., w, h };
        if uncropped {
            return Layout {
                visible: whole,
                padding: 0.,
            };
        }
        Layout {
            visible: doc.crop.unwrap_or(whole),
            padding: if doc.frame.enabled {
                doc.frame.padding.round()
            } else {
                0.
            },
        }
    }

    /// Shape `index` in oriented space.
    pub fn oriented(&self, index: usize) -> Shape {
        let orient = self.orient();
        self.doc().shapes[index].map(|p| orient.fwd(p))
    }

    /// Replaces shape `index` with `shape`, given in oriented space.
    pub fn set_oriented(&mut self, index: usize, shape: &Shape) {
        let orient = self.orient();
        self.edit().shapes[index] = shape.map(|p| orient.inv(p));
    }

    /// Topmost shape under `p` (oriented space).
    pub fn hit(&self, p: Pt, tolerance: f32) -> Option<usize> {
        (0..self.doc().shapes.len())
            .rev()
            .find(|&i| self.oriented(i).hit(p, tolerance))
    }

    /// Composes the document into the output image used by the preview, Copy and Save.
    pub fn render(&self, uncropped: bool) -> RgbaImage {
        let framed = !uncropped && self.doc().frame.enabled;
        render::compose(&self.source, self.doc(), self.orient(), self.layout(uncropped), framed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_round_trips() {
        for turns in 0..4 {
            for flip in [false, true] {
                let o = Orient {
                    turns,
                    flip,
                    width: 40.,
                    height: 30.,
                };
                let p = pt(7., 11.);
                assert_eq!(o.inv(o.fwd(p)), p, "turns {turns} flip {flip}");
            }
        }
    }

    #[test]
    fn quarter_turn_maps_top_left_to_top_right() {
        let o = Orient {
            turns: 1,
            flip: false,
            width: 40.,
            height: 30.,
        };
        assert_eq!(o.size(), (30., 40.));
        assert_eq!(o.fwd(pt(0., 0.)), pt(30., 0.));
    }

    #[test]
    fn history_records_one_step_per_gesture() {
        let mut editor = Editor::new(RgbaImage::new(10, 10));
        let shape = Shape {
            kind: Kind::Arrow(pt(1., 1.), pt(2., 2.)),
            color: [255, 0, 0],
            size: 4.,
        };
        editor.edit().shapes.push(shape.clone());
        editor.edit().shapes[0].kind = Kind::Arrow(pt(1., 1.), pt(8., 8.));
        editor.commit();
        assert!(editor.can_undo());
        editor.undo();
        assert!(editor.doc().shapes.is_empty());
        editor.redo();
        assert_eq!(editor.doc().shapes[0].kind, Kind::Arrow(pt(1., 1.), pt(8., 8.)));
        // A gesture that changes nothing adds no step.
        editor.edit();
        editor.commit();
        editor.undo();
        assert!(!editor.can_undo());
    }

    #[test]
    fn box_handle_keeps_its_anchor_across_successive_moves() {
        let mut shape = Shape {
            kind: Kind::Rectangle(Rect::spanning(pt(20., 20.), pt(100., 100.))),
            color: [255, 0, 0],
            size: 4.,
        };
        let fixed = shape.handles()[2];
        shape.drag_handle(0, fixed, pt(110., 110.));
        shape.drag_handle(0, fixed, pt(140., 140.));
        assert_eq!(shape.rect(), Some(Rect::spanning(fixed, pt(140., 140.))));
    }
}
