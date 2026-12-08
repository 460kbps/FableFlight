//! On-screen controls for Android: a left thumb stick, a throttle lever and
//! the few buttons a phone has no keyboard for. Menus and the cockpit use
//! egui's own touch handling (egui-winit turns a touch into a pointer);
//! this file only flies the aircraft and draws the overlay.
//!
//! Touches are `WindowEvent::Touch` and carry their own ids, so the stick,
//! the view and a held button can be used at once with several fingers.
//! Positions are in winit's physical pixels; the layout (and egui's drawing)
//! is in logical points, divided by `pixels_per_point`.

use crate::*;
use egui::{Align2, Color32, FontId, Pos2, Rect, Stroke};
use winit::event::TouchPhase;
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Btn {
    Gear,
    FlapUp,
    FlapDown,
    Brake,
    Boost,
    View,
    Autopilot,
    Panel,
    YawLeft,
    YawRight,
    Pause,
}

impl Btn {
    fn label(self) -> &'static str {
        match self {
            Btn::Gear => "GEAR",
            Btn::FlapUp => "FLAP-",
            Btn::FlapDown => "FLAP+",
            Btn::Brake => "BRAKE",
            Btn::Boost => "BOOST",
            Btn::View => "VIEW",
            Btn::Autopilot => "AP",
            Btn::Panel => "MENU",
            Btn::YawLeft => "RUD<",
            Btn::YawRight => "RUD>",
            Btn::Pause => "II",
        }
    }
    fn held(self) -> bool {
        matches!(self, Btn::Brake | Btn::Boost | Btn::YawLeft | Btn::YawRight)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Role {
    Stick,
    Look,
    Throttle,
    Button(Btn),
    Hotspot,
}

#[derive(Clone, Copy, Debug)]
struct Point {
    id: u64,
    role: Role,
    start: Pos2,
    last: Pos2,
}

/// The current touch state: the stick's deflection, the throttle lever and the
/// held buttons, plus each finger's job.
#[derive(Default)]
pub struct TouchUi {
    points: Vec<Point>,
    stick: (f64, f64),
    yaw: f64,
    brake: bool,
    boost: bool,
    throttle: Option<f64>,
}

struct Layout {
    stick: Pos2,
    stick_r: f32,
    throttle: Rect,
    buttons: [(Btn, Pos2); 11],
    r: f32,
}

fn layout(w: f32, h: f32) -> Layout {
    let s = w.min(h);
    let r = (s * 0.062).clamp(20.0, 30.0);
    let stick_r = (s * 0.155).clamp(46.0, 96.0);
    let buttons = [
        (Btn::Gear, Pos2::new(w * 0.72, h * 0.18)),
        (Btn::FlapUp, Pos2::new(w * 0.84, h * 0.18)),
        (Btn::Brake, Pos2::new(w * 0.72, h * 0.34)),
        (Btn::FlapDown, Pos2::new(w * 0.84, h * 0.34)),
        (Btn::Boost, Pos2::new(w * 0.72, h * 0.50)),
        (Btn::View, Pos2::new(w * 0.84, h * 0.50)),
        (Btn::Autopilot, Pos2::new(w * 0.72, h * 0.66)),
        (Btn::Panel, Pos2::new(w * 0.84, h * 0.66)),
        (Btn::YawLeft, Pos2::new(w * 0.36, h * 0.88)),
        (Btn::YawRight, Pos2::new(w * 0.48, h * 0.88)),
        (Btn::Pause, Pos2::new(w - r - 10.0, r + 10.0)),
    ];
    Layout {
        stick: Pos2::new(w * 0.16, h * 0.70),
        stick_r,
        throttle: Rect::from_min_max(Pos2::new(w - 66.0, h * 0.14), Pos2::new(w - 18.0, h * 0.64)),
        buttons,
        r,
    }
}

impl TouchUi {
    fn release_all(&mut self) {
        self.points.clear();
        self.stick = (0.0, 0.0);
        self.yaw = 0.0;
        self.brake = false;
        self.boost = false;
    }
}

impl Game {
    /// Drops every held touch (pausing, losing focus, leaving the flight).
    pub(crate) fn touch_release_all(&mut self) {
        self.touch.release_all();
    }

    /// Whether an egui panel currently owns the screen (so touches go to it).
    fn touch_blocked(&self) -> bool {
        self.pause_open || self.info_open || self.show_help || self.goto_open
    }

    /// One finger's event, from the winit event loop.
    pub(crate) fn touch_event(&mut self, touch: &winit::event::Touch, consumed: bool) {
        let ppp = self.egui_ctx.pixels_per_point() as f64;
        let px = (touch.location.x, touch.location.y);
        let p = Pos2::new((px.0 / ppp) as f32, (px.1 / ppp) as f32);
        let loading = self.loading.as_ref().is_some_and(|l| l.done.is_none());
        if loading {
            // A tap skips the loading screen, like Enter does.
            if touch.phase == TouchPhase::Started {
                self.finish_loading();
            }
            return;
        }
        if self.mode == Mode::Fly && self.crashed {
            // The crash card has no buttons on a phone; a tap starts again.
            if touch.phase == TouchPhase::Started {
                self.key(KeyCode::KeyR);
            }
            return;
        }
        let flying = self.mode == Mode::Fly && !self.touch_blocked() && !self.crashed;

        if !flying {
            self.touch.release_all();
            self.touch_menu(touch, p, px, consumed);
            return;
        }

        let size = self.window.inner_size();
        let l = layout(size.width as f32 / ppp as f32, size.height as f32 / ppp as f32);
        match touch.phase {
            TouchPhase::Started => {
                // The view aims at a cockpit control from where the finger is.
                self.cursor = Some(px);
                self.last_cursor = Some(px);
                self.pad_aim = false;
                if let Some(b) = l.buttons.iter().find(|b| b.1.distance(p) <= l.r * 1.25).map(|(b, _)| *b) {
                    self.touch_button(b, true);
                    self.touch.points.push(Point { id: touch.id, role: Role::Button(b), start: p, last: p });
                } else if l.throttle.expand(18.0).contains(p) {
                    self.touch.throttle = Some(1.0 - ((p.y - l.throttle.top()) / l.throttle.height()).clamp(0.0, 1.0) as f64);
                    self.touch.points.push(Point { id: touch.id, role: Role::Throttle, start: p, last: p });
                } else if p.distance(l.stick) <= l.stick_r * 1.35 {
                    self.touch.points.push(Point { id: touch.id, role: Role::Stick, start: p, last: p });
                } else if self.cam_mode == 1 && self.hotspot_under_mouse().is_some() {
                    self.hot_click(true);
                    self.touch.points.push(Point { id: touch.id, role: Role::Hotspot, start: p, last: p });
                } else {
                    self.touch.points.push(Point { id: touch.id, role: Role::Look, start: p, last: p });
                }
            }
            TouchPhase::Moved => {
                // Read these before borrowing a point mutably: `look_signs` borrows
                // the whole game, and the point borrows its touch list.
                let (sx, sy) = self.look_signs();
                let sens = self.look_sens;
                let Some(pt) = self.touch.points.iter_mut().find(|t| t.id == touch.id) else { return };
                let role = pt.role;
                match role {
                    Role::Stick => {
                        let dx = (p.x - pt.start.x) / (l.stick_r * 1.15);
                        let dy = (p.y - pt.start.y) / (l.stick_r * 1.15);
                        let shape = |v: f32| {
                            let v = v.clamp(-1.0, 1.0);
                            let a = ((v.abs() - 0.03) / 0.97).max(0.0);
                            (v.signum() * a.powf(1.5)) as f64
                        };
                        self.touch.stick = (shape(-dy), shape(dx));
                    }
                    Role::Look => {
                        let (dx, dy) = (p.x - pt.last.x, p.y - pt.last.y);
                        // a little faster than a mouse: a thumb has less travel.
                        let k = 2.4 * sens;
                        self.cam_yaw += dx as f64 * 0.005 * k * sx;
                        self.cam_pitch = (self.cam_pitch + dy as f64 * 0.004 * k * sy).clamp(-1.2, 1.4);
                        self.cursor = Some(px);
                        self.last_cursor = Some(px);
                    }
                    Role::Throttle => {
                        self.touch.throttle = Some(1.0 - ((p.y - l.throttle.top()) / l.throttle.height()).clamp(0.0, 1.0) as f64);
                    }
                    Role::Button(_) | Role::Hotspot => {}
                }
                pt.last = p;
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                let Some(i) = self.touch.points.iter().position(|t| t.id == touch.id) else { return };
                let pt = self.touch.points.remove(i);
                match pt.role {
                    Role::Button(b) => self.touch_button(b, false),
                    Role::Stick => self.touch.stick = (0.0, 0.0),
                    Role::Hotspot => self.hot_click(false),
                    Role::Look | Role::Throttle => {}
                }
                if self.touch.points.is_empty() {
                    self.touch.stick = (0.0, 0.0);
                }
            }
        }
    }

    /// The start screen's globe is drawn by the game, not egui, so a touch has
    /// to drag it like the mouse does.
    fn touch_menu(&mut self, touch: &winit::event::Touch, p: Pos2, px: (f64, f64), consumed: bool) {
        if self.mode != Mode::Menu || self.menu.screen != menu::Screen::Fly {
            return;
        }
        match touch.phase {
            TouchPhase::Started if !consumed => {
                self.cursor = Some(px);
                self.last_cursor = Some(px);
                self.menu.press = Some(px);
                self.menu.dragged = 0.0;
            }
            TouchPhase::Moved if self.menu.press.is_some() => {
                if let Some((x, y)) = self.last_cursor {
                    let h = self.window.inner_size().height.max(1) as f64;
                    self.menu.drag(px.0 - x, px.1 - y, h, 60f64.to_radians());
                }
                self.cursor = Some(px);
                self.last_cursor = Some(px);
                let _ = p;
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                self.globe_release();
            }
            _ => {}
        }
    }

    fn touch_button(&mut self, b: Btn, down: bool) {
        if down {
            match b {
                Btn::Gear => self.key(KeyCode::KeyL),
                Btn::FlapUp => self.key(KeyCode::KeyV),
                Btn::FlapDown => self.key(KeyCode::KeyF),
                Btn::View => self.key(KeyCode::KeyC),
                Btn::Autopilot => self.key(KeyCode::F5),
                Btn::Panel => self.key(KeyCode::Tab),
                Btn::Pause => self.set_pause_menu(true),
                Btn::Brake => self.touch.brake = true,
                Btn::Boost => self.touch.boost = true,
                Btn::YawLeft => self.touch.yaw = (self.touch.yaw - 1.0).clamp(-1.0, 1.0),
                Btn::YawRight => self.touch.yaw = (self.touch.yaw + 1.0).clamp(-1.0, 1.0),
            }
        } else {
            match b {
                Btn::Brake => self.touch.brake = false,
                Btn::Boost => self.touch.boost = false,
                Btn::YawLeft => self.touch.yaw = (self.touch.yaw + 1.0).clamp(-1.0, 1.0),
                Btn::YawRight => self.touch.yaw = (self.touch.yaw - 1.0).clamp(-1.0, 1.0),
                _ => {}
            }
        }
    }

    /// The stick, throttle, rudder and brakes, added to the frame's controls.
    pub(crate) fn touch_controls(&mut self, c: &mut Controls) {
        if self.mode != Mode::Fly || self.touch_blocked() {
            return;
        }
        let (pitch, roll) = self.touch.stick;
        if pitch != 0.0 || roll != 0.0 {
            c.pitch = (c.pitch + pitch).clamp(-1.0, 1.0);
            c.roll = (c.roll + roll).clamp(-1.0, 1.0);
        }
        if self.touch.yaw != 0.0 {
            c.yaw = (c.yaw + self.touch.yaw).clamp(-1.0, 1.0);
        }
        c.brake |= self.touch.brake;
        c.boost |= self.touch.boost && (self.arcade || self.spec.real_boost());
        if let Some(t) = self.touch.throttle {
            c.throttle_set = Some(t);
        }
    }

    /// Draws the overlay. Called inside the UI pass, above the HUD.
    pub(crate) fn touch_ui(&self, ctx: &egui::Context) {
        if !cfg!(target_os = "android") {
            return;
        }
        if self.mode != Mode::Fly || self.touch_blocked() || self.crashed || self.loading.as_ref().is_some_and(|l| l.done.is_none()) {
            return;
        }
        let screen = ctx.content_rect();
        let l = layout(screen.width(), screen.height());
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("touch_controls")));
        let white = Color32::from_rgba_unmultiplied(255, 255, 255, 150);
        let dim = Color32::from_rgba_unmultiplied(255, 255, 255, 70);
        let fill = Color32::from_rgba_unmultiplied(8, 12, 18, 90);
        let accent = Color32::from_rgb(90, 200, 255);
        // the stick
        painter.circle_filled(l.stick, l.stick_r, fill);
        painter.circle_stroke(l.stick, l.stick_r, Stroke::new(1.5, dim));
        let knob = l.stick + egui::vec2(self.touch.stick.1 as f32, -self.touch.stick.0 as f32) * l.stick_r * 0.8;
        painter.circle_filled(knob, l.stick_r * 0.28, Color32::from_rgba_unmultiplied(90, 200, 255, 150));
        painter.text(l.stick + egui::vec2(0.0, l.stick_r + 12.0), Align2::CENTER_CENTER, "STICK", FontId::proportional(10.0), dim);
        // the throttle
        painter.rect_filled(l.throttle, 6.0, fill);
        painter.rect_stroke(l.throttle, 6.0, Stroke::new(1.5, dim), egui::StrokeKind::Inside);
        if let Some(t) = self.touch.throttle {
            let top = l.throttle.bottom() - l.throttle.height() * t as f32;
            painter.rect_filled(Rect::from_min_max(Pos2::new(l.throttle.left() + 3.0, top), Pos2::new(l.throttle.right() - 3.0, l.throttle.bottom() - 3.0)), 4.0, Color32::from_rgba_unmultiplied(90, 200, 255, 120));
        }
        painter.text(l.throttle.center_top() - egui::vec2(0.0, 12.0), Align2::CENTER_CENTER, "THR", FontId::proportional(10.0), dim);
        // the buttons
        for (b, at) in l.buttons {
            let on = match b {
                Btn::Brake => self.touch.brake,
                Btn::Boost => self.touch.boost,
                Btn::YawLeft => self.touch.yaw < 0.0,
                Btn::YawRight => self.touch.yaw > 0.0,
                _ => false,
            };
            let bg = if on { Color32::from_rgba_unmultiplied(90, 200, 255, 110) } else { fill };
            painter.circle_filled(at, l.r, bg);
            painter.circle_stroke(at, l.r, Stroke::new(1.2, if on { accent } else { dim }));
            painter.text(at, Align2::CENTER_CENTER, b.label(), FontId::proportional(if b == Btn::Pause { 14.0 } else { 9.5 }), white);
        }
    }
}
