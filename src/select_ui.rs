//! The capture screen on macOS and Linux: a borderless window over one monitor showing its
//! screenshot dimmed, where you drag (or click a snapped window) to choose a region, then Copy,
//! Save or Edit it. Windows draws the same screen with GDI in `win.rs`, which keeps its tray
//! process free of GPUI; here the screen lives in a short-lived GPUI process instead.
//!
//! It mirrors the Windows behavior: a magnifier while choosing, W toggles snapping, R brings
//! back the last region, Space held while dragging moves the selection, arrows move it (Shift
//! resizes, Ctrl steps 10 px), Enter copies, Tab and Space work the buttons, Escape cancels.

use crate::editor_ui::{
    ACCENT, BUTTON_BOTTOM, BUTTON_HOVER, BUTTON_PRESSED, BUTTON_TOP, EDGE, FOCUS, HOVER, MONO_FONT, PRESSED, QUIET, SUBTLE, TEXT,
    UI_FONT, icon_svg, panel,
};
use crate::chrome::{Action, Buttons};
use crate::selector::{Key, Mods, Response, Selector};
use crate::protocol::{Rect, Selection};
use gpui::prelude::*;
use gpui::{
    App, Bounds, FocusHandle, FontWeight, KeyDownEvent, SharedString, KeyUpEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, ObjectFit, Pixels, RenderImage, Window, canvas, div, fill, img,
    linear_color_stop, linear_gradient, point, px, rgb, rgba, size,
};
use image::{Frame, RgbaImage};
use std::{rc::Rc, sync::Arc};

/// How the capture screen ended. Every choice except Cancel carries the selection.
pub enum Outcome {
    Copy(RgbaImage, Rect),
    Save(RgbaImage, Rect),
    /// The image and the screen point (in image pixels) its editor opens near.
    Edit(RgbaImage, Rect),
    /// The selection was made under quick copy or save: run these on it.
    Quick(RgbaImage, Rect, crate::settings::QuickActions),
    Cancel,
}

pub type DoneHandler = Rc<dyn Fn(Outcome, &mut Window, &mut App)>;

/// Magnifier: SPAN x SPAN image pixels around the pointer, CELL logical pixels each.
const SPAN: i32 = 15;
const CELL: f32 = 8.;

pub struct SelectView {
    image: Rc<RgbaImage>,
    frame: Arc<RenderImage>,
    dimmed: Arc<RenderImage>,
    /// Image pixels per logical pixel.
    scale: f32,
    sel: Selector,
    buttons: Buttons,
    /// What finishing the selection does at once (with `sel.instant`).
    quick: crate::settings::QuickActions,
    focus: FocusHandle,
    on_done: DoneHandler,
}

/// GPUI renders BGRA frames.
fn render_image(image: &RgbaImage, dim: bool) -> Arc<RenderImage> {
    let mut bgra = image.clone();
    for pixel in bgra.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let k = |c: u8| if dim { (u16::from(c) * 166 / 255) as u8 } else { c };
        pixel.0 = [k(b), k(g), k(r), a];
    }
    Arc::new(RenderImage::new([Frame::new(bgra)]))
}

pub fn frames(image: &RgbaImage) -> [Arc<RenderImage>; 2] {
    [render_image(image, false), render_image(image, true)]
}

impl SelectView {
    pub fn new(
        selection: Selection,
        frames: [Arc<RenderImage>; 2],
        on_done: DoneHandler,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window);
        let size = (selection.image.width() as i32, selection.image.height() as i32);
        // A click may wander 3 logical pixels and still take the snapped window.
        let slop = (3. * selection.scale).round() as i32;
        let [frame, dimmed] = frames;
        let last = selection.last.filter(|&[left, top, right, bottom]| {
            0 <= left && left < right && right <= size.0 &&
                0 <= top && top < bottom && bottom <= size.1
        });
        let mut sel = Selector::new(size, selection.targets, last, slop);
        sel.instant = selection.quick.any();
        let quick = selection.quick;
        Self {
            frame,
            dimmed,
            sel,
            buttons: Buttons::saved(),
            quick,
            image: Rc::new(selection.image),
            scale: selection.scale,
            focus,
            on_done,
        }
    }

    fn size(&self) -> (i32, i32) {
        (self.image.width() as i32, self.image.height() as i32)
    }

    /// A pointer position in image pixels.
    fn to_image(&self, p: gpui::Point<Pixels>) -> (i32, i32) {
        ((f32::from(p.x) * self.scale) as i32, (f32::from(p.y) * self.scale) as i32)
    }

    /// The action button under `p`, while the bar shows.
    fn button_at(&self, p: gpui::Point<Pixels>, viewport: gpui::Size<Pixels>) -> Option<usize> {
        if !self.sel.selected {
            return None;
        }
        self.buttons(viewport).iter().position(|b| b.contains(&p))
    }

    /// Acts on what the selector says an event did.
    fn respond(&mut self, response: Response, window: &mut Window, cx: &mut Context<Self>) {
        match response {
            Response::Ignored => {}
            Response::Cursor | Response::Redraw => cx.notify(),
            Response::Done(action) => self.finish(action, window, cx),
            Response::Quick => {
                let (image, rect) = (self.crop(), self.sel.rect());
                (self.on_done)(Outcome::Quick(image, rect, self.quick), window, cx);
            }
            Response::Cancel => (self.on_done)(Outcome::Cancel, window, cx),
        }
    }

    fn crop(&self) -> RgbaImage {
        let r = self.sel.rect();
        image::imageops::crop_imm(
            self.image.as_ref(),
            r[0] as u32,
            r[1] as u32,
            (r[2] - r[0]) as u32,
            (r[3] - r[1]) as u32,
        )
        .to_image()
    }

    fn finish(&mut self, action: Action, window: &mut Window, cx: &mut Context<Self>) {
        let (image, rect) = (self.crop(), self.sel.rect());
        let outcome = match action {
            Action::Copy => Outcome::Copy(image, rect),
            Action::Save => Outcome::Save(image, rect),
            Action::Edit => Outcome::Edit(image, rect),
        };
        (self.on_done)(outcome, window, cx);
    }

    /// Action button bounds in logical pixels, placed and sized like the other platforms' bar.
    fn buttons(&self, viewport: gpui::Size<Pixels>) -> [Bounds<Pixels>; Action::ALL.len()] {
        let (bw, bh) = crate::chrome::bar_size(self.buttons);
        let r = self.sel.rect().map(|v| (v as f32 / self.scale).round() as i32);
        let area = [0, 0, f32::from(viewport.width) as i32, f32::from(viewport.height) as i32];
        let (x, y) = crate::chrome::place_bar(r, (bw.ceil() as i32, bh.ceil() as i32), 8, area);
        crate::chrome::button_spans(self.buttons).map(|(bx, w)| {
            Bounds::new(point(px(x as f32 + bx), px(y as f32 + crate::chrome::BAR_PAD)), size(px(w), px(crate::chrome::BUTTON_H)))
        })
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let key = match stroke.key.as_str() {
            "escape" => Key::Escape,
            "enter" => Key::Enter,
            "space" => Key::Space,
            "tab" => Key::Tab,
            "left" => Key::Left,
            "right" => Key::Right,
            "up" => Key::Up,
            "down" => Key::Down,
            "m" => Key::Magnifier,
            "w" => Key::Snap,
            "r" => Key::Repeat,
            _ => return,
        };
        let mods = Mods { shift: stroke.modifiers.shift, ctrl: stroke.modifiers.control };
        let response = self.sel.key(key, mods);
        self.respond(response, window, cx);
    }
}

impl Render for SelectView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let (w, h) = self.size();
        let full = size(px(w as f32 / self.scale), px(h as f32 / self.scale));
        let live = self.sel.live();
        let view = |r: Rect| {
            let r = r.map(|v| v as f32 / self.scale);
            Bounds::new(point(px(r[0]), px(r[1])), size(px(r[2] - r[0]), px(r[3] - r[1])))
        };
        let mut root = div()
            .id("capture")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .font_family(UI_FONT)
            .text_color(rgb(TEXT))
            .cursor_crosshair()
            .on_key_down(cx.listener(Self::key))
            .on_key_up(cx.listener(|this, event: &KeyUpEvent, _, _| {
                if event.keystroke.key == "space" {
                    this.sel.space_up();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    let button = this.button_at(event.position, window.viewport_size());
                    let response = this.sel.pointer_down(this.to_image(event.position), button);
                    this.respond(response, window, cx);
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                let button = this.button_at(event.position, window.viewport_size());
                let response = this.sel.pointer_move(this.to_image(event.position), button);
                this.respond(response, window, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, window, cx| {
                    let button = this.button_at(event.position, window.viewport_size());
                    let response = this.sel.pointer_up(this.to_image(event.position), button);
                    this.respond(response, window, cx);
                }),
            )
            .child(img(self.dimmed.clone()).absolute().w(full.width).h(full.height).object_fit(ObjectFit::Fill));

        if let Some(r) = live {
            let b = view(r);
            // The live area shows the undimmed screenshot: a clipped window onto the full image.
            root = root
                .child(
                    div()
                        .absolute()
                        .left(b.origin.x)
                        .top(b.origin.y)
                        .w(b.size.width)
                        .h(b.size.height)
                        .overflow_hidden()
                        .child(
                            img(self.frame.clone())
                                .absolute()
                                .left(-b.origin.x)
                                .top(-b.origin.y)
                                .w(full.width)
                                .h(full.height)
                                .object_fit(ObjectFit::Fill),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .left(b.origin.x - px(1.))
                        .top(b.origin.y - px(1.))
                        .w(b.size.width + px(2.))
                        .h(b.size.height + px(2.))
                        .border_1()
                        .border_color(rgb(ACCENT)),
                )
                .child(
                    badge(format!("{} × {}", r[2] - r[0], r[3] - r[1]))
                        .absolute()
                        .left(b.origin.x)
                        .top(if f32::from(b.origin.y) >= 30. { b.origin.y - px(30.) } else { b.origin.y + px(6.) }),
                );
        }

        if self.sel.selected {
            let buttons = self.buttons(viewport);
            let bar = Bounds::from_corners(
                buttons[0].origin - point(px(4.), px(4.)),
                buttons[buttons.len() - 1].bottom_right() + point(px(4.), px(4.)),
            );
            let mut row = panel().absolute().left(bar.origin.x).top(bar.origin.y).p(px(4.)).gap(px(2.));
            let labeled = self.buttons == Buttons::Labeled;
            for (i, action) in Action::ALL.into_iter().enumerate() {
                let primary = i == 0;
                let hot = self.sel.hot == Some(i);
                let pressed = self.sel.pressed == Some(i);
                row = row.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .h(px(32.))
                        .w(buttons[i].size.width)
                        .when(labeled, |b| {
                            b.pl(px(crate::chrome::BUTTON_PAD_ICON)).pr(px(crate::chrome::BUTTON_PAD_LABEL))
                        })
                        .when(!labeled, |b| b.justify_center())
                        .rounded(px(8.))
                        .border_1()
                        .border_color(if self.sel.focus == Some(i) {
                            rgba(FOCUS)
                        } else if primary {
                            rgba(EDGE)
                        } else {
                            gpui::transparent_black().into()
                        })
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .when(primary && !hot && !pressed, |b| {
                            b.bg(linear_gradient(
                                180.,
                                linear_color_stop(rgb(BUTTON_TOP), 0.),
                                linear_color_stop(rgb(BUTTON_BOTTOM), 1.),
                            ))
                        })
                        .when(primary && hot && !pressed, |b| b.bg(rgb(BUTTON_HOVER)))
                        .when(!primary && hot && !pressed, |b| b.bg(rgba(HOVER)))
                        .when(primary && pressed, |b| b.bg(rgb(BUTTON_PRESSED)))
                        .when(!primary && pressed, |b| b.bg(rgba(PRESSED)))
                        .child(icon_svg(action.icon(), 16., TEXT))
                        .when(labeled, |b| b.child(action.label())),
                );
            }
            root = root.child(row);
        } else if self.sel.loupe && self.sel.cursor.0 >= 0 {
            root = root.child(self.loupe(viewport));
        }
        root
    }
}

impl SelectView {
    /// The magnifier: the pixels around the pointer as sharp squares, the center one outlined,
    /// and the pointer's coordinates. Placed below-right of the pointer, flipped near edges.
    fn loupe(&self, viewport: gpui::Size<Pixels>) -> impl IntoElement {
        let side = SPAN as f32 * CELL;
        let c = (self.sel.cursor.0 as f32 / self.scale, self.sel.cursor.1 as f32 / self.scale);
        let (vw, vh) = (f32::from(viewport.width), f32::from(viewport.height));
        let x = if c.0 + 20. + side <= vw { c.0 + 20. } else { c.0 - 20. - side };
        let y = if c.1 + 20. + side + 30. <= vh { c.1 + 20. } else { c.1 - 20. - side - 30. };
        let (cursor, image) = (self.sel.cursor, self.image.clone());
        let pixels = canvas(
            |_, _, _| {},
            move |bounds: Bounds<Pixels>, _, window, _| {
                let (w, h) = (image.width() as i32, image.height() as i32);
                for row in 0..SPAN {
                    for col in 0..SPAN {
                        let (px_, py_) = (cursor.0 + col - SPAN / 2, cursor.1 + row - SPAN / 2);
                        let color = if px_ >= 0 && py_ >= 0 && px_ < w && py_ < h {
                            let [r, g, b, _] = image.get_pixel(px_ as u32, py_ as u32).0;
                            rgb(u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b))
                        } else {
                            rgb(0x000000)
                        };
                        let origin = bounds.origin + point(px(col as f32 * CELL), px(row as f32 * CELL));
                        window.paint_quad(fill(Bounds::new(origin, size(px(CELL), px(CELL))), color));
                    }
                }
            },
        )
        .absolute()
        .size_full();
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .child(
                div()
                    .relative()
                    .size(px(side))
                    .child(pixels)
                    // Drawn over the pixels: the accent edge, and a dark line inside it that keeps
                    // the edge visible over pink or red content.
                    .child(div().absolute().inset_0().border_1().border_color(rgb(ACCENT)))
                    .child(div().absolute().inset(px(1.)).border_1().border_color(rgb(0x202023)))
                    .child(
                        div()
                            .absolute()
                            .left(px(CELL * (SPAN / 2) as f32))
                            .top(px(CELL * (SPAN / 2) as f32))
                            .size(px(CELL))
                            .border_1()
                            .border_color(rgb({
                                let (w, h) = (self.image.width() as i32, self.image.height() as i32);
                                let [r, g, b, _] = self
                                    .image
                                    .get_pixel(cursor.0.clamp(0, w - 1) as u32, cursor.1.clamp(0, h - 1) as u32)
                                    .0;
                                let [r, g, b] = crate::chrome::marker_on([r, g, b]);
                                u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
                            })),
                    ),
            )
            .child(badge(format!("{}, {}", cursor.0, cursor.1)).mt(px(4.)))
    }
}

fn badge(text: String) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .h(px(24.))
        .px(px(8.))
        .rounded(px(7.))
        .bg(linear_gradient(
            180.,
            linear_color_stop(rgb(0x2e2e31), 0.),
            linear_color_stop(rgb(0x1f1f22), 1.),
        ))
        .border_1()
        .border_color(rgba(EDGE))
        .font_family(MONO_FONT)
        .text_size(px(12.))
        .text_color(rgb(SUBTLE))
        .child(text)
}

// ---- shortcut dialog (macOS and Linux) ------------------------------------------------------------

/// The capture-shortcut dialog for macOS and Linux, as its own small process: press keys to
/// see them as caps, with an inline note when the combination can't be used; Save reports the
/// accelerator to the tray. Mirrors the Windows dialog in `win.rs`.
pub struct ShortcutView {
    focus: FocusHandle,
    current: String,
    draft: Option<String>,
    problem: Option<String>,
}

/// Whether `accelerator` can be registered right now (another app may own it).
fn available(accelerator: &str) -> Result<(), String> {
    let hotkey: global_hotkey::hotkey::HotKey = accelerator.parse().map_err(|e| format!("{e}"))?;
    let manager = global_hotkey::GlobalHotKeyManager::new().map_err(|e| format!("{e}"))?;
    manager
        .register(hotkey)
        .map_err(|_| format!("{} is taken by the system or another app.", crate::settings_ui::hotkey_label(accelerator)))?;
    let _ = manager.unregister(hotkey);
    Ok(())
}

impl ShortcutView {
    fn save(&mut self, window: &mut Window) {
        if let (Some(draft), None) = (&self.draft, &self.problem) {
            let mut out = std::io::stdout().lock();
            let _ = crate::protocol::Report::Shortcut(draft.clone()).write(&mut out);
            window.remove_window();
        }
    }

    fn set(&mut self, accelerator: String) {
        self.problem = if accelerator == self.current { None } else { available(&accelerator).err() };
        self.draft = Some(accelerator);
    }
}

impl Render for ShortcutView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.draft.clone().unwrap_or_else(|| self.current.clone());
        let pending = self.draft.is_some();
        let label = crate::settings_ui::hotkey_label(&shown);
        let mut caps = div().flex().items_center().gap(px(6.));
        for (i, key) in label.split('+').enumerate() {
            if i > 0 {
                caps = caps.child(div().text_color(rgb(QUIET)).child("+"));
            }
            caps = caps.child(
                div()
                    .px(px(10.))
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .rounded(px(7.))
                    .border_1()
                    .border_color(if pending { rgb(ACCENT) } else { rgba(EDGE) })
                    .bg(rgb(if pending { 0x3a1a26 } else { 0x2a2a2e }))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(if pending { TEXT } else { SUBTLE }))
                    .child(key.to_owned()),
            );
        }
        let status = match (&self.problem, pending) {
            (Some(problem), _) => (problem.clone(), 0xff8a8a),
            (None, true) => ("Enter saves · Esc cancels".to_owned(), SUBTLE),
            (None, false) => ("Current shortcut · Esc closes".to_owned(), QUIET),
        };
        let can_save = pending && self.problem.is_none();
        let button = |id: &'static str, text: SharedString, primary: bool| {
            let enabled = !primary || can_save;
            div()
                .id(id)
                .h(px(32.))
                .px(px(16.))
                .flex()
                .items_center()
                .rounded(px(8.))
                .border_1()
                .border_color(rgba(EDGE))
                .font_weight(FontWeight::MEDIUM)
                .when(enabled, |b| b.cursor_pointer())
                // Disabled Save has its own quiet colors rather than a faded copy of itself.
                .when(primary && !enabled, |b| b.bg(rgb(0x3a2a30)).text_color(rgb(QUIET)))
                .when(primary && enabled, |b| {
                    b.bg(linear_gradient(
                        180.,
                        linear_color_stop(rgb(BUTTON_TOP), 0.),
                        linear_color_stop(rgb(BUTTON_BOTTOM), 1.),
                    ))
                    .hover(|s| s.bg(rgb(BUTTON_HOVER)))
                    .active(|s| s.bg(rgb(BUTTON_PRESSED)))
                })
                .when(!primary, |b| b.hover(|s| s.bg(rgba(HOVER))).active(|s| s.bg(rgba(PRESSED))))
                .child(text)
        };
        div()
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(24.))
            .bg(rgb(0x171719))
            .font_family(UI_FONT)
            .text_color(rgb(TEXT))
            .text_size(px(14.))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let stroke = &event.keystroke;
                let plain = !stroke.modifiers.modified();
                match stroke.key.as_str() {
                    "escape" if plain => return window.remove_window(),
                    "enter" if plain => return this.save(window),
                    "shift" | "control" | "alt" | "platform" | "function" => return,
                    _ => match crate::settings_ui::accelerator(stroke) {
                        Ok(accelerator) => this.set(accelerator),
                        Err(problem) => this.problem = Some(problem),
                    },
                }
                cx.notify();
            }))
            .child(div().text_size(px(16.)).font_weight(FontWeight::MEDIUM).child("Capture shortcut"))
            .child(div().text_color(rgb(SUBTLE)).text_size(px(13.)).child("Press the keys you want to use."))
            .child(caps)
            .child(div().text_size(px(12.)).text_color(rgb(status.1)).child(status.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        button("reset", format!("Reset to {}", crate::settings_ui::hotkey_label(crate::unix::DEFAULT_HOTKEY)).into(), false)
                            .border_color(gpui::transparent_black())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set(crate::unix::DEFAULT_HOTKEY.to_owned());
                                cx.notify();
                            })),
                    )
                    .child(div().flex_1())
                    .child(button("cancel", "Cancel".into(), false).on_click(|_, window, _| window.remove_window()))
                    .child(button("save", "Save".into(), true).on_click(cx.listener(|this, _, window, _| this.save(window)))),
            )
    }
}

pub fn run_shortcut_dialog() {
    let current = crate::settings::load()
        .hotkey
        .unwrap_or_else(|| crate::unix::DEFAULT_HOTKEY.to_owned());
    crate::editor_ui::application().run(move |cx| {
        crate::editor_ui::init(cx);
        cx.on_window_closed(|cx| cx.quit()).detach();
        let (w, h) = crate::chrome::DIALOG;
        let bounds = Bounds::centered(None, size(px(w), px(h)), cx);
        let options = gpui::WindowOptions {
            window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Capture shortcut".into()),
                ..Default::default()
            }),
            is_resizable: false,
            ..Default::default()
        };
        let _ = cx.open_window(options, |window, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                focus.focus(window);
                ShortcutView { focus, current, draft: None, problem: None }
            })
        });
        cx.activate(true);
    });
}

/// The capture-delay countdown (`Enquadre --countdown <seconds>`): the seconds left in a small
/// panel by the pointer, on top of everything. The tray waits for this process to exit before
/// taking the screenshot, so the countdown is never in it.
struct Countdown {
    left: u8,
}

impl Render for Countdown {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p(px(4.)).child(
            panel()
                .size_full()
                .justify_center()
                .font_family(MONO_FONT)
                .text_size(px(18.))
                .text_color(rgb(TEXT))
                .child(self.left.to_string()),
        )
    }
}

pub fn run_countdown(seconds: u8) {
    let (x, y) = crate::unix::cursor();
    crate::editor_ui::application().run(move |cx| {
        crate::editor_ui::init(cx);
        // Below-right of the pointer, like the Windows countdown.
        let bounds = Bounds::new(point(px(x as f32 + 20.), px(y as f32 + 20.)), size(px(48.), px(48.)));
        let options = gpui::WindowOptions {
            window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
            titlebar: None,
            kind: gpui::WindowKind::PopUp,
            focus: false,
            is_movable: false,
            is_resizable: false,
            window_background: gpui::WindowBackgroundAppearance::Transparent,
            window_decorations: Some(gpui::WindowDecorations::Client),
            ..Default::default()
        };
        let Ok(window) = cx.open_window(options, |_, cx| cx.new(|_| Countdown { left: seconds })) else {
            return cx.quit();
        };
        cx.spawn(async move |cx| {
            for left in (0..seconds).rev() {
                cx.background_executor().timer(std::time::Duration::from_secs(1)).await;
                if left == 0 {
                    break;
                }
                let _ = window.update(cx, |view, _, cx| {
                    view.left = left;
                    cx.notify();
                });
            }
            let _ = cx.update(|cx| cx.quit());
        })
        .detach();
    });
}
