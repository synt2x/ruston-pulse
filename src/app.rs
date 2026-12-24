use std::f32::consts::TAU;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use crate::theme::{self, with_alpha};

const MIN_MINUTES: u32 = 1;
const MAX_MINUTES: u32 = 90;
const DEFAULT_MINUTES: u32 = 25;
const PRESETS: [u32; 4] = [5, 15, 25, 45];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Running,
    Paused,
    Done,
}

pub struct PulseApp {
    phase: Phase,
    selected_minutes: u32,
    total: Duration,
    remaining: Duration,
    last_tick: Option<Instant>,
    // drag state
    dragging_ring: bool,
    // finish pulse
    done_at: Option<Instant>,
    // breathe toggle
    breathe: bool,
}

impl Default for PulseApp {
    fn default() -> Self {
        let total = Duration::from_secs(u64::from(DEFAULT_MINUTES) * 60);
        Self {
            phase: Phase::Idle,
            selected_minutes: DEFAULT_MINUTES,
            total,
            remaining: total,
            last_tick: None,
            dragging_ring: false,
            done_at: None,
            breathe: true,
        }
    }
}

impl PulseApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = theme::BG_TOP;
        visuals.override_text_color = Some(theme::TEXT);
        cc.egui_ctx.set_visuals(visuals);
        Self::default()
    }

    fn set_minutes(&mut self, minutes: u32) {
        let minutes = minutes.clamp(MIN_MINUTES, MAX_MINUTES);
        self.selected_minutes = minutes;
        self.total = Duration::from_secs(u64::from(minutes) * 60);
        if self.phase != Phase::Running {
            self.remaining = self.total;
            if self.phase == Phase::Done {
                self.phase = Phase::Idle;
                self.done_at = None;
            }
        }
    }

    fn nudge_minutes(&mut self, delta: i32) {
        let next = (self.selected_minutes as i32 + delta)
            .clamp(MIN_MINUTES as i32, MAX_MINUTES as i32) as u32;
        self.set_minutes(next);
    }

    fn toggle_run(&mut self) {
        match self.phase {
            Phase::Idle | Phase::Done => {
                if self.phase == Phase::Done {
                    self.remaining = self.total;
                    self.done_at = None;
                }
                if self.remaining.is_zero() {
                    self.remaining = self.total;
                }
                self.phase = Phase::Running;
                self.last_tick = Some(Instant::now());
            }
            Phase::Running => {
                self.phase = Phase::Paused;
                self.last_tick = None;
            }
            Phase::Paused => {
                self.phase = Phase::Running;
                self.last_tick = Some(Instant::now());
            }
        }
    }

    fn reset(&mut self) {
        self.phase = Phase::Idle;
        self.remaining = self.total;
        self.last_tick = None;
        self.done_at = None;
        self.dragging_ring = false;
    }

    fn tick(&mut self) {
        if self.phase != Phase::Running {
            return;
        }
        let now = Instant::now();
        if let Some(last) = self.last_tick {
            let dt = now.saturating_duration_since(last);
            // clamp huge dt (sleep/wake) to avoid weird jumps
            let dt = dt.min(Duration::from_secs(2));
            if self.remaining > dt {
                self.remaining -= dt;
            } else {
                self.remaining = Duration::ZERO;
                self.phase = Phase::Done;
                self.done_at = Some(now);
                self.last_tick = None;
                return;
            }
        }
        self.last_tick = Some(now);
    }

    fn progress(&self) -> f32 {
        if self.total.as_secs_f32() <= 0.0 {
            return 0.0;
        }
        let p = 1.0 - (self.remaining.as_secs_f32() / self.total.as_secs_f32());
        p.clamp(0.0, 1.0)
    }

    fn remaining_label(&self) -> String {
        let total_secs = self.remaining.as_secs();
        let m = total_secs / 60;
        let s = total_secs % 60;
        format!("{m:02}:{s:02}")
    }

    fn status_label(&self) -> &'static str {
        match self.phase {
            Phase::Idle => "READY TO FOCUS",
            Phase::Running => "IN FOCUS",
            Phase::Paused => "PAUSED",
            Phase::Done => "DONE - TAKE A BREATH",
        }
    }

    fn primary_button_label(&self) -> &'static str {
        match self.phase {
            Phase::Idle | Phase::Done => "Start",
            Phase::Running => "Pause",
            Phase::Paused => "Resume",
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let mut toggle = false;
        let mut reset = false;
        let mut up = false;
        let mut down = false;
        ctx.input(|i| {
            toggle = i.key_pressed(egui::Key::Space);
            reset = i.key_pressed(egui::Key::R);
            up = i.key_pressed(egui::Key::ArrowUp);
            down = i.key_pressed(egui::Key::ArrowDown);
        });
        if toggle {
            self.toggle_run();
        }
        if reset {
            self.reset();
        }
        if self.phase != Phase::Running {
            if up {
                self.nudge_minutes(1);
            }
            if down {
                self.nudge_minutes(-1);
            }
        }
    }

    fn minutes_from_pointer(&self, center: Pos2, pos: Pos2) -> u32 {
        let v = pos - center;
        // angle: 0 at top, clockwise positive
        let mut angle = v.y.atan2(v.x) + std::f32::consts::FRAC_PI_2;
        if angle < 0.0 {
            angle += TAU;
        }
        let frac = (angle / TAU).clamp(0.0, 1.0);
        let minutes = (frac * MAX_MINUTES as f32).round() as u32;
        minutes.clamp(MIN_MINUTES, MAX_MINUTES)
    }

    fn paint_background(&self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let painter = ui.painter_at(rect);
        // vertical gradient
        let steps = 48;
        for i in 0..steps {
            let t0 = i as f32 / steps as f32;
            let t1 = (i + 1) as f32 / steps as f32;
            let y0 = egui::lerp(rect.top()..=rect.bottom(), t0);
            let y1 = egui::lerp(rect.top()..=rect.bottom(), t1);
            let color = theme::mix(theme::BG_TOP, theme::BG_BOTTOM, t0);
            let strip = Rect::from_min_max(
                Pos2::new(rect.left(), y0),
                Pos2::new(rect.right(), y1 + 1.0),
            );
            painter.rect_filled(strip, 0.0, color);
        }
        // soft ambient glows
        let glow_center = Pos2::new(rect.center().x, rect.top() + rect.height() * 0.38);
        painter.circle_filled(glow_center, 180.0, with_alpha(theme::CORAL, 10));
        painter.circle_filled(
            glow_center + Vec2::new(-80.0, 60.0),
            120.0,
            with_alpha(theme::LILAC, 7),
        );
        painter.circle_filled(
            glow_center + Vec2::new(100.0, 40.0),
            100.0,
            with_alpha(theme::CYAN, 6),
        );
    }
}

impl PulseApp {
    fn paint_ring(&mut self, ui: &mut egui::Ui, size: f32) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click_and_drag());
        let center = rect.center();
        let radius = size * 0.42;
        let stroke_w = 10.0;
        let painter = ui.painter();

        // breathing pulse
        let t = ui.input(|i| i.time) as f32;
        let breath = if self.breathe && self.phase != Phase::Done {
            (t * 1.2).sin() * 0.5 + 0.5
        } else if self.phase == Phase::Done {
            // gentle finish pulse
            let elapsed = self
                .done_at
                .map(|d| d.elapsed().as_secs_f32())
                .unwrap_or(10.0);
            let pulse = (-elapsed * 1.5).exp();
            (t * 2.0).sin().abs() * pulse
        } else {
            0.0
        };

        let pulse_scale = 1.0 + breath * 0.012;
        let glow_alpha = (14.0 + breath * 18.0) as u8;

        // outer glow
        painter.circle_filled(
            center,
            radius * pulse_scale + 18.0,
            with_alpha(theme::GLOW, glow_alpha),
        );
        painter.circle_filled(
            center,
            radius * pulse_scale + 2.0,
            with_alpha(theme::SURFACE, 220),
        );

        // track
        painter.circle_stroke(center, radius, Stroke::new(stroke_w, theme::RING_TRACK));

        // progress arc
        let progress = self.progress();
        let start = -std::f32::consts::FRAC_PI_2;
        let sweep = TAU * progress;
        let segments = ((sweep.abs() / TAU) * 240.0).ceil().max(1.0) as usize;
        if sweep > 0.0005 {
            let mut points: Vec<Pos2> = Vec::with_capacity(segments + 1);
            for i in 0..=segments {
                let a = start + sweep * (i as f32 / segments as f32);
                points.push(center + Vec2::new(a.cos(), a.sin()) * radius);
            }
            // glow stroke under
            painter.add(egui::Shape::line(
                points.clone(),
                Stroke::new(stroke_w + 6.0, with_alpha(theme::CORAL, 35)),
            ));
            painter.add(egui::Shape::line(
                points.clone(),
                Stroke::new(stroke_w, theme::CORAL),
            ));
            // end cap
            if let Some(end) = points.last().copied() {
                painter.circle_filled(end, stroke_w * 0.55, theme::CORAL);
                painter.circle_filled(end, stroke_w * 0.25, Color32::from_rgb(255, 235, 225));
            }
        }

        // handle for setting time (visible when not running)
        let handle_angle = start + TAU * (self.selected_minutes as f32 / MAX_MINUTES as f32);
        let handle_pos = center + Vec2::new(handle_angle.cos(), handle_angle.sin()) * radius;
        let handle_active = self.phase != Phase::Running;
        let handle_color = if handle_active {
            theme::CYAN
        } else {
            with_alpha(theme::CYAN, 80)
        };
        painter.circle_stroke(handle_pos, 9.0, Stroke::new(2.0_f32, handle_color));
        painter.circle_filled(handle_pos, 4.5, handle_color);

        // inner text
        let time_text = self.remaining_label();
        let time_font = egui::FontId::proportional(52.0);
        let label_font = egui::FontId::proportional(13.0);
        let sub_font = egui::FontId::proportional(13.0);

        painter.text(
            center + Vec2::new(0.0, -8.0),
            egui::Align2::CENTER_CENTER,
            time_text,
            time_font,
            theme::TEXT,
        );
        painter.text(
            center + Vec2::new(0.0, 30.0),
            egui::Align2::CENTER_CENTER,
            self.status_label(),
            label_font,
            match self.phase {
                Phase::Running => theme::CORAL,
                Phase::Done => theme::CYAN,
                Phase::Paused => theme::LILAC,
                Phase::Idle => theme::MUTED,
            },
        );

        let hint = match self.phase {
            Phase::Running => "space pause  В·  r reset",
            Phase::Paused => "space resume  В·  r reset",
            Phase::Idle | Phase::Done => "drag ring or scroll to set time",
        };
        painter.text(
            center + Vec2::new(0.0, 52.0),
            egui::Align2::CENTER_CENTER,
            hint,
            sub_font,
            theme::DIM,
        );

        // interaction: drag handle to set minutes
        if handle_active {
            if response.drag_started() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let dist = pos.distance(handle_pos);
                    let dist_center = pos.distance(center);
                    // allow drag if near handle or generally on ring area
                    if dist < 28.0 || (dist_center > radius - 40.0 && dist_center < radius + 40.0) {
                        self.dragging_ring = true;
                    }
                }
            }
            if self.dragging_ring && response.dragged() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let minutes = self.minutes_from_pointer(center, pos);
                    self.set_minutes(minutes);
                }
            }
            if response.drag_stopped() {
                self.dragging_ring = false;
            }

            // scroll to nudge
            let scroll = ui.input(|i| i.raw_scroll_delta.y);
            if response.hovered() && scroll.abs() > 0.0 {
                let delta = if scroll > 0.0 { 1 } else { -1 };
                // one step per event
                self.nudge_minutes(delta);
            }

            // click (not drag) on center area toggles run - but we use button below; ignore
        } else {
            // while running, allow click on ring to pause (direct, responsive)
            if response.clicked() {
                self.toggle_run();
            }
        }

        // pointer cursor hint
        if response.hovered() && handle_active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if self.dragging_ring {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }

        response
    }

    fn paint_preset_button(
        &self,
        ui: &mut egui::Ui,
        minutes: u32,
        selected: bool,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(64.0, 36.0), Sense::click());
        let painter = ui.painter();
        let hovered = response.hovered();
        let bg = if selected {
            with_alpha(theme::CORAL, 38)
        } else if hovered {
            theme::SURFACE_HOVER
        } else {
            theme::SURFACE
        };
        let stroke = if selected {
            Stroke::new(1.0_f32, with_alpha(theme::CORAL, 160))
        } else {
            Stroke::new(1.0_f32, theme::STROKE)
        };
        let text_color = if selected {
            theme::CORAL
        } else if hovered {
            theme::TEXT
        } else {
            theme::MUTED
        };
        painter.rect(rect, 10.0, bg, stroke, egui::StrokeKind::Inside);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("{minutes}m"),
            egui::FontId::proportional(14.0),
            text_color,
        );
        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response
    }

    fn paint_action_button(
        &self,
        ui: &mut egui::Ui,
        label: &str,
        primary: bool,
        width: f32,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click());
        let painter = ui.painter();
        let hovered = response.hovered();
        let down = response.is_pointer_button_down_on();
        let (bg, text, stroke) = if primary {
            let bg = if down {
                theme::CORAL_SOFT
            } else if hovered {
                Color32::from_rgb(255, 176, 136)
            } else {
                theme::CORAL
            };
            (bg, Color32::from_rgb(0x1a, 0x14, 0x12), Stroke::NONE)
        } else {
            let bg = if down {
                with_alpha(theme::SURFACE_HOVER, 255)
            } else if hovered {
                theme::SURFACE_HOVER
            } else {
                theme::SURFACE
            };
            (bg, theme::TEXT, Stroke::new(1.0_f32, theme::STROKE))
        };
        painter.rect(rect, 12.0, bg, stroke, egui::StrokeKind::Inside);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(15.0),
            text,
        );
        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response
    }
}

impl eframe::App for PulseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick();
        self.handle_keyboard(ctx);

        // smooth animation repaint
        let repaint = match self.phase {
            Phase::Running => Duration::from_millis(16),
            Phase::Done => Duration::from_millis(32),
            _ if self.breathe => Duration::from_millis(32),
            _ => Duration::from_millis(250),
        };
        ctx.request_repaint_after(repaint);

        let panel_frame = egui::Frame::NONE;
        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ctx, |ui| {
                self.paint_background(ui);

                let available = ui.available_rect_before_wrap();
                let mut content = ui.new_child(egui::UiBuilder::new().max_rect(available));

                content.vertical_centered(|ui| {
                    ui.add_space(28.0);

                    // Header
                    ui.label(
                        egui::RichText::new("RUSTON PULSE")
                            .font(egui::FontId::proportional(13.0))
                            .color(theme::MUTED),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("A calm focus timer that breathes with you.")
                            .font(egui::FontId::proportional(14.0))
                            .color(theme::DIM),
                    );

                    ui.add_space(18.0);

                    // Ring
                    let ring_size = (ui.available_width().min(ui.available_height() - 220.0))
                        .clamp(240.0, 340.0);
                    self.paint_ring(ui, ring_size);

                    ui.add_space(20.0);

                    // Presets
                    ui.horizontal(|ui| {
                        let total_w =
                            PRESETS.len() as f32 * 64.0 + (PRESETS.len() as f32 - 1.0) * 10.0;
                        let pad = ((ui.available_width() - total_w) / 2.0).max(0.0);
                        ui.add_space(pad);
                        for (i, &m) in PRESETS.iter().enumerate() {
                            let selected =
                                self.selected_minutes == m && self.phase != Phase::Running;
                            let resp = self.paint_preset_button(ui, m, selected);
                            if resp.clicked() && self.phase != Phase::Running {
                                self.set_minutes(m);
                            }
                            if i + 1 < PRESETS.len() {
                                ui.add_space(10.0);
                            }
                        }
                    });

                    ui.add_space(20.0);

                    // Actions
                    ui.horizontal(|ui| {
                        let total_w = 160.0 + 12.0 + 110.0;
                        let pad = ((ui.available_width() - total_w) / 2.0).max(0.0);
                        ui.add_space(pad);
                        let primary =
                            self.paint_action_button(ui, self.primary_button_label(), true, 160.0);
                        if primary.clicked() {
                            self.toggle_run();
                        }
                        ui.add_space(12.0);
                        let reset = self.paint_action_button(ui, "Reset", false, 110.0);
                        if reset.clicked() {
                            self.reset();
                        }
                    });

                    ui.add_space(18.0);

                    // Footer hint
                    let mode_hint = if self.breathe {
                        "breathing on"
                    } else {
                        "breathing off"
                    };
                    let footer = format!(
                        "space start/pause  В·  r reset  В·  scroll adjust  В·  {mode_hint}"
                    );
                    let resp = ui.add(
                        egui::Label::new(
                            egui::RichText::new(footer)
                                .font(egui::FontId::proportional(12.0))
                                .color(theme::DIM),
                        )
                        .sense(Sense::click()),
                    );
                    if resp.clicked() {
                        self.breathe = !self.breathe;
                    }
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_is_idle_25_minutes() {
        let app = PulseApp::default();
        assert_eq!(app.phase, Phase::Idle);
        assert_eq!(app.selected_minutes, 25);
        assert_eq!(app.remaining, Duration::from_secs(25 * 60));
        assert_eq!(app.total, Duration::from_secs(25 * 60));
    }

    #[test]
    fn set_minutes_clamps_range() {
        let mut app = PulseApp::default();
        app.set_minutes(0);
        assert_eq!(app.selected_minutes, MIN_MINUTES);
        app.set_minutes(500);
        assert_eq!(app.selected_minutes, MAX_MINUTES);
    }

    #[test]
    fn nudge_minutes_respects_bounds() {
        let mut app = PulseApp::default();
        app.set_minutes(1);
        app.nudge_minutes(-5);
        assert_eq!(app.selected_minutes, 1);
        app.nudge_minutes(2);
        assert_eq!(app.selected_minutes, 3);
    }

    #[test]
    fn progress_starts_at_zero_and_ends_at_one() {
        let mut app = PulseApp::default();
        assert_eq!(app.progress(), 0.0);
        app.remaining = Duration::ZERO;
        assert!((app.progress() - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn remaining_label_formats_mm_ss() {
        let mut app = PulseApp {
            remaining: Duration::from_secs(65),
            ..PulseApp::default()
        };
        assert_eq!(app.remaining_label(), "01:05");
        app.remaining = Duration::ZERO;
        assert_eq!(app.remaining_label(), "00:00");
    }

    #[test]
    fn toggle_run_and_reset_cycle() {
        let mut app = PulseApp::default();
        assert_eq!(app.phase, Phase::Idle);
        app.toggle_run();
        assert_eq!(app.phase, Phase::Running);
        app.toggle_run();
        assert_eq!(app.phase, Phase::Paused);
        app.toggle_run();
        assert_eq!(app.phase, Phase::Running);
        app.reset();
        assert_eq!(app.phase, Phase::Idle);
        assert_eq!(app.remaining, app.total);
    }
}
