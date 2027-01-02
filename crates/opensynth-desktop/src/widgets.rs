//! Flagship synthesizer custom widgets:
//! - Sculpted 54px vector `rotary_knob` with tick marks, value arc, CV mod ring & skin-aware shading
//! - Skin-styled hanging Bezier patch cables (`paint_styled_cable`)
//! - Hero live Oscilloscope + Filter Frequency-Response Curve + ADSR Envelope Visualizer
//! - Authentic 25-key (C3–C5) MicroFreak capacitive touch keyboard with glowing pressure halos

use std::f32::consts::{PI, TAU};

use nih_plug_egui::egui::{
    self, epaint::CubicBezierShape, Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke,
    Ui, Vec2,
};

use crate::theme::{CableStyle, KnobStyle, ThemeKind, ThemeTokens};

/// Visual range overlay for a rotary knob with an active Auto-Sweep (`min_norm..max_norm` in `[0, 1]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnobSweepVisual {
    pub min_norm: f32,
    pub max_norm: f32,
}

/// Which interactive control inside the Circular Knob Automation HUD is currently being dragged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudDragTarget {
    Start,
    End,
    Speed,
}

/// Returned by `knob_automation_hud` each frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct KnobHudResult {
    pub close_requested: bool,
    pub reset_requested: bool,
    pub changed: bool,
}

pub const KNOB_START_ANGLE: f32 = 0.75 * PI;
pub const KNOB_SWEEP_ANGLE: f32 = 1.5 * PI;
pub const SWEEP_MIN_HZ: f32 = 0.02;
pub const SWEEP_MAX_HZ: f32 = 3.0;

/// Normalize a parameter value into `[0.0, 1.0]`.
pub fn normalize_param(value: f32, min: f32, max: f32) -> f32 {
    let span = (max - min).max(1e-6);
    ((value - min) / span).clamp(0.0, 1.0)
}

/// Denormalize `[0.0, 1.0]` back into `[min, max]`.
pub fn denormalize_param(norm: f32, min: f32, max: f32) -> f32 {
    min + norm.clamp(0.0, 1.0) * (max - min)
}

/// Convert normalized `[0.0, 1.0]` knob position to polar angle in radians along the 270° sweep.
pub fn knob_norm_to_angle(norm: f32) -> f32 {
    KNOB_START_ANGLE + norm.clamp(0.0, 1.0) * KNOB_SWEEP_ANGLE
}

/// Convert a polar angle (radians, e.g. from `atan2(dy, dx)`) into normalized `[0.0, 1.0]`
/// along the 270° knob arc, clamping cleanly across the bottom 90° dead-zone gap.
pub fn knob_angle_to_norm(angle_rad: f32) -> f32 {
    let rel = (angle_rad - KNOB_START_ANGLE).rem_euclid(TAU);
    if rel <= KNOB_SWEEP_ANGLE {
        (rel / KNOB_SWEEP_ANGLE).clamp(0.0, 1.0)
    } else if rel < KNOB_SWEEP_ANGLE + 0.25 * PI {
        1.0
    } else {
        0.0
    }
}

/// Logarithmic vertical drag for sweep speed (`SWEEP_MIN_HZ..SWEEP_MAX_HZ`, up = faster).
pub fn apply_speed_drag(rate_hz: f32, delta_y: f32) -> f32 {
    let log_min = SWEEP_MIN_HZ.ln();
    let log_max = SWEEP_MAX_HZ.ln();
    let cur = rate_hz.clamp(SWEEP_MIN_HZ, SWEEP_MAX_HZ);
    let t = ((cur.ln() - log_min) / (log_max - log_min)).clamp(0.0, 1.0);
    let next_t = (t - delta_y * 0.006).clamp(0.0, 1.0);
    (log_min + next_t * (log_max - log_min))
        .exp()
        .clamp(SWEEP_MIN_HZ, SWEEP_MAX_HZ)
}

/// Human-readable cycle duration for musicians (e.g. `25s`, `6.2s`, `0.33s`).
pub fn format_sweep_period(rate_hz: f32) -> String {
    let period = 1.0 / rate_hz.clamp(SWEEP_MIN_HZ, SWEEP_MAX_HZ);
    if period >= 10.0 {
        format!("{:.0}s", period)
    } else if period >= 1.0 {
        format!("{:.1}s", period)
    } else {
        format!("{:.2}s", period)
    }
}

/// Apply vertical pointer drag delta (up = increase, down = decrease) to a parameter value.
pub fn apply_knob_drag(value: f32, delta_y: f32, min: f32, max: f32) -> f32 {
    let norm = normalize_param(value, min, max);
    let next_norm = (norm - delta_y * 0.0055).clamp(0.0, 1.0);
    denormalize_param(next_norm, min, max)
}

/// Compute hanging cubic Bezier control points between two jacks.
pub fn cable_bezier_points(p0: Pos2, p3: Pos2) -> [Pos2; 4] {
    let dist_x = (p0.x - p3.x).abs();
    let sag = 42.0 + dist_x * 0.16;
    let p1 = Pos2::new(p0.x, p0.y + sag);
    let p2 = Pos2::new(p3.x, p3.y + sag);
    [p0, p1, p2, p3]
}

/// Draw a skin-styled hanging patch cable between `p0` and `p3`.
pub fn paint_styled_cable(
    painter: &egui::Painter,
    p0: Pos2,
    p3: Pos2,
    color: Color32,
    style: CableStyle,
) {
    let pts = cable_bezier_points(p0, p3);
    match style {
        CableStyle::FiberOpticGlow => {
            painter.add(CubicBezierShape::from_points_stroke(
                pts,
                false,
                Color32::TRANSPARENT,
                Stroke::new(5.5_f32, color.linear_multiply(0.14)),
            ));
            painter.add(CubicBezierShape::from_points_stroke(
                pts,
                false,
                Color32::TRANSPARENT,
                Stroke::new(2.8_f32, color.linear_multiply(0.32)),
            ));
            painter.add(CubicBezierShape::from_points_stroke(
                pts,
                false,
                Color32::TRANSPARENT,
                Stroke::new(1.6_f32, color),
            ));
            // Luminous plug cores
            painter.circle_filled(p0, 2.6_f32, color);
            painter.circle_filled(p3, 2.6_f32, color);
        }
        CableStyle::TactileRubber3D => {
            let shadow_pts = [
                pts[0] + Vec2::new(2.0, 5.0),
                pts[1] + Vec2::new(2.0, 8.0),
                pts[2] + Vec2::new(2.0, 8.0),
                pts[3] + Vec2::new(2.0, 5.0),
            ];
            painter.add(CubicBezierShape::from_points_stroke(
                shadow_pts,
                false,
                Color32::TRANSPARENT,
                Stroke::new(6.2_f32, Color32::from_rgba_premultiplied(0, 0, 0, 130)),
            ));
            painter.add(CubicBezierShape::from_points_stroke(
                pts,
                false,
                Color32::TRANSPARENT,
                Stroke::new(4.8_f32, color),
            ));
            painter.add(CubicBezierShape::from_points_stroke(
                pts,
                false,
                Color32::TRANSPARENT,
                Stroke::new(1.2_f32, Color32::from_rgba_premultiplied(255, 255, 255, 90)),
            ));
            // Metallic 3D jack plug barrels
            for end in [p0, p3] {
                painter.circle_filled(end, 5.2_f32, Color32::from_rgb(175, 180, 188));
                painter.circle_filled(end, 3.0_f32, color);
            }
        }
        CableStyle::CrispVector => {
            painter.add(CubicBezierShape::from_points_stroke(
                pts,
                false,
                Color32::TRANSPARENT,
                Stroke::new(2.5_f32, color),
            ));
            painter.circle_filled(p0, 3.0_f32, color);
            painter.circle_filled(p3, 3.0_f32, color);
        }
    }
}

/// Draw ambient skin-specific canvas background (aurora glow, metal grain, editorial grid, plasma).
pub fn paint_canvas_backdrop(painter: &egui::Painter, rect: Rect, kind: ThemeKind, tokens: &ThemeTokens) {
    painter.rect_filled(rect, 0.0, tokens.bg_canvas);
    match kind {
        ThemeKind::OmniFxObsidian => {
            // Pure refined matte obsidian studio surface (#15171C) matching Reference A/B (no noisy grid)
            painter.rect_filled(rect, 0.0, Color32::from_rgb(21, 23, 28));
        }
        ThemeKind::LiquidGlass => {
            // Soft aurora radial blooms behind frosted glass panels
            let c1 = Pos2::new(rect.left() + rect.width() * 0.18, rect.top() + rect.height() * 0.25);
            let c2 = Pos2::new(rect.left() + rect.width() * 0.82, rect.top() + rect.height() * 0.35);
            let c3 = Pos2::new(rect.left() + rect.width() * 0.50, rect.top() + rect.height() * 0.82);
            for (c, col, r) in [
                (c1, Color32::from_rgb(30, 110, 220), 260.0_f32),
                (c2, Color32::from_rgb(150, 50, 210), 240.0_f32),
                (c3, Color32::from_rgb(20, 165, 195), 220.0_f32),
            ] {
                for ring in 0..6 {
                    let frac = (ring + 1) as f32 / 6.0;
                    painter.circle_filled(c, r * frac, col.linear_multiply(0.032 * (1.1 - frac)));
                }
            }
        }
        ThemeKind::Reason3dRack => {
            // Subtle brushed metal horizontal lines + studio rack rails on left/right edges
            let rail_w = 16.0_f32;
            let rail_col = Color32::from_rgb(18, 18, 20);
            painter.rect_filled(
                Rect::from_min_max(rect.left_top(), Pos2::new(rect.left() + rail_w, rect.bottom())),
                0.0,
                rail_col,
            );
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(rect.right() - rail_w, rect.top()), rect.right_bottom()),
                0.0,
                rail_col,
            );
            let mut y = rect.top() + 18.0;
            while y < rect.bottom() {
                painter.circle_filled(Pos2::new(rect.left() + 8.0, y), 2.5_f32, Color32::from_rgb(48, 50, 54));
                painter.circle_filled(Pos2::new(rect.right() - 8.0, y), 2.5_f32, Color32::from_rgb(48, 50, 54));
                y += 32.0;
            }
        }
        ThemeKind::SwissMinimalist => {
            // Subtle Swiss architectural drafting grid
            let step = 32.0_f32;
            let grid_col = Color32::from_rgba_premultiplied(180, 176, 168, 55);
            let mut x = rect.left();
            while x < rect.right() {
                painter.line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], Stroke::new(0.6_f32, grid_col));
                x += step;
            }
            let mut y = rect.top();
            while y < rect.bottom() {
                painter.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(0.6_f32, grid_col));
                y += step;
            }
        }
        ThemeKind::CyberBioluminescent => {
            // Deep bioluminescent plasma glow + faint hex/dot grid
            let c1 = Pos2::new(rect.left() + rect.width() * 0.25, rect.top() + rect.height() * 0.30);
            let c2 = Pos2::new(rect.left() + rect.width() * 0.75, rect.top() + rect.height() * 0.65);
            for (c, col, r) in [
                (c1, Color32::from_rgb(20, 190, 160), 270.0_f32),
                (c2, Color32::from_rgb(130, 50, 220), 250.0_f32),
            ] {
                for ring in 0..6 {
                    let frac = (ring + 1) as f32 / 6.0;
                    painter.circle_filled(c, r * frac, col.linear_multiply(0.036 * (1.1 - frac)));
                }
            }
        }
        ThemeKind::VitalSerumPrecision | ThemeKind::BlackGoldAcrylic => {
            // Clean precision subtle dot grid
            let dot_col = tokens.card_border.linear_multiply(0.22);
            let mut y = rect.top() + 16.0;
            while y < rect.bottom() {
                let mut x = rect.left() + 16.0;
                while x < rect.right() {
                    painter.circle_filled(Pos2::new(x, y), 0.9_f32, dot_col);
                    x += 28.0;
                }
                y += 28.0;
            }
        }
    }
}

/// Sculpted 54px vector rotary knob widget with tick marks, value arc, CV mod ring & skin shading.
pub fn rotary_knob(
    ui: &mut Ui,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    label: &str,
    has_cv_mod: bool,
    tokens: &ThemeTokens,
) -> Response {
    rotary_knob_ex(ui, value, min, max, default, label, has_cv_mod, None, tokens).0
}

/// Extended rotary knob that also renders a glowing `Start <-> End` auto-sweep range arc
/// when `sweep_vis` is active and returns the exact screen-space knob `center: Pos2`.
#[allow(clippy::too_many_arguments)]
pub fn rotary_knob_ex(
    ui: &mut Ui,
    value: &mut f32,
    min: f32,
    max: f32,
    default: f32,
    label: &str,
    has_cv_mod: bool,
    sweep_vis: Option<KnobSweepVisual>,
    tokens: &ThemeTokens,
) -> (Response, Pos2) {
    let mut changed = false;
    let mut knob_center = Pos2::ZERO;
    let resp = ui.vertical_centered(|ui| {
        let size = Vec2::new(56.0, 54.0);
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());

        if response.double_clicked() {
            *value = default;
            changed = true;
        } else if response.dragged() {
            let dy = response.drag_delta().y;
            if dy.abs() > 0.0 {
                *value = apply_knob_drag(*value, dy, min, max);
                changed = true;
            }
        }

        let center = rect.center();
        knob_center = center;
        let radius = 20.0_f32;
        let painter = ui.painter();
        let norm = normalize_param(*value, min, max);

        let start_angle = KNOB_START_ANGLE;
        let sweep = KNOB_SWEEP_ANGLE;
        let current_angle = knob_norm_to_angle(norm);

        // Dial tick marks around outer perimeter (11 ticks)
        for t in 0..=10 {
            let a = start_angle + (t as f32 / 10.0) * sweep;
            let r_in = radius + 3.0_f32;
            let r_out = radius + 5.5_f32;
            let p_in = Pos2::new(center.x + a.cos() * r_in, center.y + a.sin() * r_in);
            let p_out = Pos2::new(center.x + a.cos() * r_out, center.y + a.sin() * r_out);
            let tick_col = if (t as f32 / 10.0) <= norm + 0.01 {
                tokens.knob_arc.linear_multiply(0.8)
            } else {
                tokens.card_border.linear_multiply(0.45)
            };
            painter.line_segment([p_in, p_out], Stroke::new(1.2_f32, tick_col));
        }

        // Glowing Start <-> End sweep sector arc when Auto-Sweep is active on this knob
        if let Some(sv) = sweep_vis {
            let a0 = knob_norm_to_angle(sv.min_norm);
            let a1 = knob_norm_to_angle(sv.max_norm.max(sv.min_norm));
            let ring_r = radius + 5.8_f32;
            draw_arc(
                painter,
                center,
                ring_r,
                a0,
                a1,
                Stroke::new(6.0_f32, tokens.accent.linear_multiply(0.24)),
            );
            draw_arc(
                painter,
                center,
                ring_r,
                a0,
                a1,
                Stroke::new(2.4_f32, tokens.accent),
            );
            // Crisp glowing end-cap markers showing exact Start and End boundaries
            let p0 = Pos2::new(center.x + a0.cos() * ring_r, center.y + a0.sin() * ring_r);
            let p1 = Pos2::new(center.x + a1.cos() * ring_r, center.y + a1.sin() * ring_r);
            painter.circle_filled(p0, 2.5_f32, Color32::from_rgb(103, 232, 249));
            painter.circle_filled(p1, 2.5_f32, Color32::from_rgb(232, 121, 249));
        } else if has_cv_mod {
            // Outer modulation ring when external CV cable is patched to this knob
            painter.circle_stroke(
                center,
                radius + 6.5_f32,
                Stroke::new(1.8_f32, tokens.mod_ring),
            );
        }

        // Knob cap body per skin
        match tokens.render.knob {
            KnobStyle::Machined3D => {
                painter.circle_filled(
                    center + Vec2::new(2.0, 3.0),
                    radius - 1.5_f32,
                    Color32::from_rgba_premultiplied(0, 0, 0, 145),
                );
                painter.circle_filled(center, radius - 2.0_f32, Color32::from_rgb(56, 58, 64));
                painter.circle_filled(center, radius - 5.0_f32, tokens.knob_track);
                painter.circle_stroke(
                    center,
                    radius - 2.0_f32,
                    Stroke::new(1.3_f32, Color32::from_rgb(130, 134, 142)),
                );
            }
            KnobStyle::GlowArc => {
                painter.circle_filled(center, radius - 2.5_f32, tokens.knob_track);
                painter.circle_stroke(
                    center,
                    radius,
                    Stroke::new(5.5_f32, tokens.knob_arc.linear_multiply(0.16)),
                );
                painter.circle_stroke(
                    center,
                    radius - 3.0_f32,
                    Stroke::new(1.0_f32, tokens.card_border.linear_multiply(0.55)),
                );
            }
            KnobStyle::VectorPrecision => {
                painter.circle_filled(center, radius - 2.5_f32, tokens.knob_track);
                painter.circle_stroke(
                    center,
                    radius - 2.5_f32,
                    Stroke::new(1.2_f32, tokens.card_border),
                );
            }
            KnobStyle::MinimalGeometric => {
                painter.circle_filled(center, radius - 2.5_f32, tokens.card_bg);
                painter.circle_stroke(
                    center,
                    radius - 2.5_f32,
                    Stroke::new(1.4_f32, tokens.text_primary.linear_multiply(0.65)),
                );
            }
        }

        // Track & active value arc
        draw_arc(
            painter,
            center,
            radius,
            start_angle,
            start_angle + sweep,
            Stroke::new(2.4_f32, tokens.card_border.linear_multiply(0.35)),
        );
        if norm > 0.005 {
            draw_arc(
                painter,
                center,
                radius,
                start_angle,
                current_angle,
                Stroke::new(3.2_f32, tokens.knob_arc),
            );
        }

        // Indicator pointer
        let p_mid = Pos2::new(
            center.x + current_angle.cos() * 5.0_f32,
            center.y + current_angle.sin() * 5.0_f32,
        );
        let p_tip = Pos2::new(
            center.x + current_angle.cos() * (radius - 4.5_f32),
            center.y + current_angle.sin() * (radius - 4.5_f32),
        );
        painter.line_segment([p_mid, p_tip], Stroke::new(2.2_f32, tokens.text_primary));

        ui.label(
            egui::RichText::new(label.to_uppercase())
                .size(9.5)
                .strong()
                .color(tokens.text_muted),
        );
        ui.label(
            egui::RichText::new(format_param_value(*value))
                .size(10.0)
                .color(tokens.text_primary),
        );

        if changed {
            response.mark_changed();
        }
        response.on_hover_text(format!(
            "{}: {:.3} (drag vertically · right-click to automate · double-click to reset)",
            label, *value
        ))
    })
    .inner;
    (resp, knob_center)
}

/// Interactive Circular Knob Automation HUD centered directly over the selected knob:
/// - Softly dims the background; clicking outside or pressing `Esc` closes the HUD.
/// - Outer glowing 270° ring with two draggable handles (`Start` cyan, `End` magenta) defining the sweep range.
/// - Live animated ghost dot gliding along the selected sector at the real sweep speed.
/// - Center dial (vertical drag or mouse wheel) + compact bottom pill (`ON/OFF`, slim speed slider, `RST`).
#[allow(clippy::too_many_arguments)]
pub fn knob_automation_hud(
    ctx: &egui::Context,
    anchor_center: Pos2,
    param_label: &str,
    pmin: f32,
    pmax: f32,
    enabled: &mut bool,
    rate_hz: &mut f32,
    range_min: &mut f32,
    range_max: &mut f32,
    live_phase: f32,
    drag_target: &mut Option<HudDragTarget>,
    tokens: &ThemeTokens,
) -> KnobHudResult {
    let mut res = KnobHudResult::default();
    let screen = ctx.screen_rect();

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        res.close_requested = true;
        return res;
    }

    // Clamp HUD center cleanly inside screen bounds so edge knobs never clip
    let hud_r = 68.0_f32;
    let cx = anchor_center.x.clamp(screen.left() + 110.0, screen.right() - 110.0);
    let cy = anchor_center.y.clamp(screen.top() + 104.0, screen.bottom() - 118.0);
    let center = Pos2::new(cx, cy);
    let ring_r = 52.0_f32;
    let center_r = 33.0_f32;

    // 1. Soft full-screen scrim behind the circular HUD
    egui::Area::new(egui::Id::new("knob_hud_scrim"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.left_top())
        .show(ctx, |ui| {
            let (scrim_rect, scrim_resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(
                scrim_rect,
                0.0,
                Color32::from_rgba_unmultiplied(8, 12, 20, 150),
            );
            if scrim_resp.clicked() || scrim_resp.secondary_clicked() {
                res.close_requested = true;
            }
        });

    // 2. Circular HUD + Top Title Pill + Compact Bottom Control Pill
    let hud_box = Rect::from_min_max(
        Pos2::new(center.x - 102.0, center.y - hud_r - 28.0),
        Pos2::new(center.x + 102.0, center.y + hud_r + 44.0),
    );

    egui::Area::new(egui::Id::new("knob_hud_body"))
        .order(egui::Order::Foreground)
        .fixed_pos(hud_box.left_top())
        .show(ctx, |ui| {
            ui.set_min_size(hud_box.size());
            ui.set_max_size(hud_box.size());

            // Top title badge showing parameter name + live From <-> To values
            let title_rect = Rect::from_center_size(
                Pos2::new(center.x, center.y - hud_r - 14.0),
                Vec2::new(196.0, 22.0),
            );
            let p = ui.painter();
            p.rect_filled(title_rect, 11.0, Color32::from_rgba_unmultiplied(18, 24, 36, 238));
            p.rect_stroke(
                title_rect,
                11.0,
                Stroke::new(1.0_f32, tokens.card_border.linear_multiply(0.9)),
                egui::StrokeKind::Inside,
            );
            p.text(
                title_rect.center(),
                Align2::CENTER_CENTER,
                format!(
                    "{}  ·  {} ↔ {}",
                    param_label,
                    format_param_value(*range_min),
                    format_param_value(*range_max)
                ),
                FontId::proportional(10.5),
                tokens.text_primary,
            );

            // Interactive circular canvas region
            let circle_rect = Rect::from_center_size(center, Vec2::splat(hud_r * 2.0 + 12.0));
            let circle_resp = ui.interact(
                circle_rect,
                egui::Id::new("knob_hud_circle_interact"),
                Sense::click_and_drag(),
            );

            // Mouse wheel anywhere over the HUD adjusts Speed smoothly
            if circle_resp.hovered() {
                let scroll_y = ctx.input(|i| i.raw_scroll_delta.y);
                if scroll_y.abs() > 0.0 {
                    *rate_hz = apply_speed_drag(*rate_hz, -scroll_y * 0.45);
                    res.changed = true;
                }
            }

            let min_norm = normalize_param(*range_min, pmin, pmax);
            let max_norm = normalize_param(*range_max, pmin, pmax);
            let a_start = knob_norm_to_angle(min_norm);
            let a_end = knob_norm_to_angle(max_norm);
            let p_start = Pos2::new(center.x + a_start.cos() * ring_r, center.y + a_start.sin() * ring_r);
            let p_end = Pos2::new(center.x + a_end.cos() * ring_r, center.y + a_end.sin() * ring_r);

            // Determine drag target on press
            if circle_resp.drag_started() {
                if let Some(pos) = circle_resp.interact_pointer_pos() {
                    let d_start = pos.distance(p_start);
                    let d_end = pos.distance(p_end);
                    let d_center = pos.distance(center);
                    if d_start <= 16.0 && d_start <= d_end {
                        *drag_target = Some(HudDragTarget::Start);
                    } else if d_end <= 16.0 {
                        *drag_target = Some(HudDragTarget::End);
                    } else if d_center <= center_r + 3.0 {
                        *drag_target = Some(HudDragTarget::Speed);
                    } else if d_center <= hud_r + 6.0 {
                        // Clicked directly on the outer ring -> grab nearest handle
                        *drag_target = if d_start <= d_end {
                            Some(HudDragTarget::Start)
                        } else {
                            Some(HudDragTarget::End)
                        };
                    }
                }
            }

            if circle_resp.dragged() {
                if let Some(target) = *drag_target {
                    match target {
                        HudDragTarget::Start => {
                            if let Some(pos) = circle_resp.interact_pointer_pos() {
                                let ang = (pos.y - center.y).atan2(pos.x - center.x);
                                let n = knob_angle_to_norm(ang).min(max_norm);
                                *range_min = denormalize_param(n, pmin, pmax);
                                *enabled = true;
                                res.changed = true;
                            }
                        }
                        HudDragTarget::End => {
                            if let Some(pos) = circle_resp.interact_pointer_pos() {
                                let ang = (pos.y - center.y).atan2(pos.x - center.x);
                                let n = knob_angle_to_norm(ang).max(min_norm);
                                *range_max = denormalize_param(n, pmin, pmax);
                                *enabled = true;
                                res.changed = true;
                            }
                        }
                        HudDragTarget::Speed => {
                            let dy = circle_resp.drag_delta().y;
                            if dy.abs() > 0.0 {
                                *rate_hz = apply_speed_drag(*rate_hz, dy);
                                res.changed = true;
                            }
                        }
                    }
                }
            }

            if circle_resp.drag_stopped() {
                *drag_target = None;
            }

            // Recompute updated angles for crisp same-frame painting
            let min_norm = normalize_param(*range_min, pmin, pmax);
            let max_norm = normalize_param(*range_max, pmin, pmax);
            let a_start = knob_norm_to_angle(min_norm);
            let a_end = knob_norm_to_angle(max_norm);
            let p_start = Pos2::new(center.x + a_start.cos() * ring_r, center.y + a_start.sin() * ring_r);
            let p_end = Pos2::new(center.x + a_end.cos() * ring_r, center.y + a_end.sin() * ring_r);

            // Paint circular HUD plate with drop shadow
            p.circle_filled(
                center + Vec2::new(0.0, 5.0),
                hud_r + 2.0,
                Color32::from_rgba_unmultiplied(0, 0, 0, 140),
            );
            p.circle_filled(center, hud_r, Color32::from_rgba_unmultiplied(18, 24, 36, 244));
            p.circle_stroke(
                center,
                hud_r,
                Stroke::new(1.5_f32, tokens.card_border.linear_multiply(1.1)),
            );

            // Outer 270° background groove
            draw_arc(
                p,
                center,
                ring_r,
                KNOB_START_ANGLE,
                KNOB_START_ANGLE + KNOB_SWEEP_ANGLE,
                Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(45, 58, 80, 165)),
            );

            // Subtle degree ticks along outer ring
            for t in 0..=16 {
                let a = knob_norm_to_angle(t as f32 / 16.0);
                let p0 = Pos2::new(center.x + a.cos() * (ring_r + 5.5), center.y + a.sin() * (ring_r + 5.5));
                let p1 = Pos2::new(center.x + a.cos() * (ring_r + 8.5), center.y + a.sin() * (ring_r + 8.5));
                p.line_segment([p0, p1], Stroke::new(1.0_f32, tokens.card_border.linear_multiply(0.5)));
            }

            // Glowing Start <-> End active range arc
            let arc_col = if *enabled {
                tokens.accent
            } else {
                tokens.text_muted
            };
            if max_norm > min_norm + 0.002 {
                draw_arc(
                    p,
                    center,
                    ring_r,
                    a_start,
                    a_end,
                    Stroke::new(11.0_f32, arc_col.linear_multiply(0.22)),
                );
                draw_arc(
                    p,
                    center,
                    ring_r,
                    a_start,
                    a_end,
                    Stroke::new(4.2_f32, arc_col),
                );
            }

            // Live animated ghost dot gliding along the selected arc at real speed!
            let sweep_t = 0.5 - 0.5 * live_phase.cos();
            let live_norm = min_norm + sweep_t * (max_norm - min_norm);
            let a_live = knob_norm_to_angle(live_norm);
            let p_live = Pos2::new(center.x + a_live.cos() * ring_r, center.y + a_live.sin() * ring_r);
            p.circle_filled(p_live, 8.5_f32, arc_col.linear_multiply(0.32));
            p.circle_filled(p_live, 4.0_f32, Color32::WHITE);

            // Draggable Start handle (Cyan) & End handle (Magenta)
            let start_col = Color32::from_rgb(56, 210, 248);
            let end_col = Color32::from_rgb(232, 121, 249);
            for (hpos, hcol, active) in [
                (p_start, start_col, *drag_target == Some(HudDragTarget::Start)),
                (p_end, end_col, *drag_target == Some(HudDragTarget::End)),
            ] {
                let r_outer = if active { 9.0_f32 } else { 7.2_f32 };
                p.circle_filled(hpos, r_outer + 3.0, hcol.linear_multiply(0.28));
                p.circle_filled(hpos, r_outer, hcol);
                p.circle_filled(hpos, 3.0_f32, Color32::WHITE);
            }

            // Center Speed Dial
            let speed_active = *drag_target == Some(HudDragTarget::Speed);
            p.circle_filled(center, center_r, tokens.knob_track);
            p.circle_stroke(
                center,
                center_r,
                Stroke::new(
                    if speed_active { 2.0_f32 } else { 1.2_f32 },
                    if speed_active { tokens.accent } else { tokens.card_border },
                ),
            );
            p.text(
                Pos2::new(center.x, center.y - 12.0),
                Align2::CENTER_CENTER,
                "SPEED",
                FontId::proportional(8.5),
                tokens.text_muted,
            );
            p.text(
                Pos2::new(center.x, center.y + 1.0),
                Align2::CENTER_CENTER,
                format_sweep_period(*rate_hz),
                FontId::proportional(15.5),
                if *enabled { tokens.text_primary } else { tokens.text_muted },
            );
            p.text(
                Pos2::new(center.x, center.y + 16.0),
                Align2::CENTER_CENTER,
                "drag / wheel",
                FontId::proportional(7.5),
                tokens.text_muted.linear_multiply(0.8),
            );

            // Compact Bottom Pill: [ON/OFF] + slim synced horizontal Speed slider + [RST]
            let bar_rect = Rect::from_center_size(
                Pos2::new(center.x, center.y + hud_r + 22.0),
                Vec2::new(200.0, 28.0),
            );
            p.rect_filled(bar_rect, 14.0, Color32::from_rgba_unmultiplied(18, 24, 36, 242));
            p.rect_stroke(
                bar_rect,
                14.0,
                Stroke::new(1.0_f32, tokens.card_border.linear_multiply(0.95)),
                egui::StrokeKind::Inside,
            );

            let bar_inner = bar_rect.shrink2(Vec2::new(8.0, 4.0));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(bar_inner), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 0.0);
                    let on_btn = egui::Button::new(
                        egui::RichText::new(if *enabled { "ON" } else { "OFF" })
                            .size(9.5)
                            .strong()
                            .color(if *enabled { tokens.bg_canvas } else { tokens.text_muted }),
                    )
                    .fill(if *enabled { tokens.accent } else { tokens.knob_track })
                    .corner_radius(8.0);
                    if ui.add_sized(Vec2::new(34.0, 19.0), on_btn).clicked() {
                        *enabled = !*enabled;
                        res.changed = true;
                    }

                    // Slim synced horizontal speed slider (Slow left <-> Fast right)
                    let slider = egui::Slider::new(rate_hz, SWEEP_MIN_HZ..=SWEEP_MAX_HZ)
                        .logarithmic(true)
                        .show_value(false);
                    if ui.add_sized(Vec2::new(108.0, 18.0), slider).changed() {
                        res.changed = true;
                    }

                    let rst_btn = egui::Button::new(
                        egui::RichText::new("RST")
                            .size(9.0)
                            .color(tokens.text_muted),
                    )
                    .fill(tokens.knob_track)
                    .corner_radius(8.0);
                    if ui
                        .add_sized(Vec2::new(32.0, 19.0), rst_btn)
                        .on_hover_text("Reset parameter & stop automation")
                        .clicked()
                    {
                        *enabled = false;
                        res.reset_requested = true;
                        res.close_requested = true;
                    }
                });
            });
        });

    res
}

/// Hero Live Oscilloscope display (shows real audio samples or gentle idle preview wave).
pub fn paint_hero_oscilloscope(
    ui: &mut Ui,
    rect: Rect,
    samples: &[f32],
    phase_anim: f32,
    tokens: &ThemeTokens,
) {
    let p = ui.painter_at(rect);
    let r = tokens.render.corner_radius as f32;
    p.rect_filled(rect, r, tokens.knob_track);
    p.rect_stroke(rect, r, Stroke::new(1.2_f32, tokens.card_border), egui::StrokeKind::Inside);

    // Subtle oscilloscope grid
    let grid = tokens.card_border.linear_multiply(0.28);
    for i in 1..4 {
        let y = rect.top() + rect.height() * (i as f32 / 4.0);
        p.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(0.7_f32, grid));
    }
    for i in 1..8 {
        let x = rect.left() + rect.width() * (i as f32 / 8.0);
        p.line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], Stroke::new(0.7_f32, grid));
    }

    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 8.0),
        Align2::LEFT_TOP,
        "OSCILLOSCOPE // LIVE AUDIO",
        FontId::proportional(10.0),
        tokens.text_muted,
    );

    let peak = samples.iter().fold(0.0_f32, |a, &s| a.max(s.abs()));
    let mid_y = rect.center().y + 5.0;
    let amp_h = rect.height() * 0.36;
    let n = 128usize;

    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let x = rect.left() + 8.0 + t * (rect.width() - 16.0);
        let v = if peak > 0.001 && !samples.is_empty() {
            let idx = ((t * (samples.len() - 1) as f32) as usize).min(samples.len() - 1);
            (samples[idx] / peak.max(0.05)).clamp(-1.0, 1.0)
        } else {
            // Subtle idle preview harmonics so display always feels alive
            0.55 * (t * TAU * 2.0 + phase_anim).sin() + 0.22 * (t * TAU * 4.0 - phase_anim * 0.5).sin()
        };
        pts.push(Pos2::new(x, mid_y - v * amp_h));
    }

    // Glowing trace
    p.add(egui::Shape::line(
        pts.clone(),
        Stroke::new(6.0_f32, tokens.scope_trace.linear_multiply(0.20)),
    ));
    p.add(egui::Shape::line(
        pts,
        Stroke::new(2.2_f32, tokens.scope_trace),
    ));
}

/// Live Filter Frequency-Response Visualizer (Moog 24dB Ladder / SVF magnitude curve).
pub fn paint_filter_curve(
    ui: &mut Ui,
    rect: Rect,
    cutoff_hz: f32,
    resonance: f32,
    tokens: &ThemeTokens,
) {
    let p = ui.painter_at(rect);
    let r = tokens.render.corner_radius as f32;
    p.rect_filled(rect, r, tokens.knob_track);
    p.rect_stroke(rect, r, Stroke::new(1.2_f32, tokens.card_border), egui::StrokeKind::Inside);

    let grid = tokens.card_border.linear_multiply(0.28);
    for i in 1..4 {
        let y = rect.top() + rect.height() * (i as f32 / 4.0);
        p.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(0.7_f32, grid));
    }

    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 8.0),
        Align2::LEFT_TOP,
        format!("FILTER RESPONSE // {:.0} Hz  RES {:.0}%", cutoff_hz, resonance * 100.0),
        FontId::proportional(10.0),
        tokens.text_muted,
    );

    let n = 96usize;
    let min_log = 20.0_f32.ln();
    let max_log = 18000.0_f32.ln();
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let freq = (min_log + t * (max_log - min_log)).exp();
        let ratio = freq / cutoff_hz.max(20.0);
        // 4-pole resonant lowpass magnitude approximation
        let r2 = ratio * ratio;
        let denom = ((1.0 - r2).powi(2) + (ratio * (1.8 - 1.62 * resonance.clamp(0.0, 0.98))).powi(2)).sqrt();
        let mag = (1.0 / denom.max(0.18)).min(2.6);
        let db_norm = ((mag.ln() / 2.2) + 0.58).clamp(0.04, 0.96);

        let x = rect.left() + 8.0 + t * (rect.width() - 16.0);
        let y = rect.bottom() - 10.0 - db_norm * (rect.height() - 32.0);
        pts.push(Pos2::new(x, y));
    }

    let col = tokens.mod_ring;
    p.add(egui::Shape::line(pts.clone(), Stroke::new(5.5_f32, col.linear_multiply(0.20))));
    p.add(egui::Shape::line(pts, Stroke::new(2.2_f32, col)));
}

/// Live ADSR Envelope Curve Visualizer.
pub fn paint_adsr_curve(
    ui: &mut Ui,
    rect: Rect,
    attack_s: f32,
    decay_s: f32,
    sustain: f32,
    release_s: f32,
    tokens: &ThemeTokens,
) {
    let p = ui.painter_at(rect);
    let r = tokens.render.corner_radius as f32;
    p.rect_filled(rect, r, tokens.knob_track);
    p.rect_stroke(rect, r, Stroke::new(1.2_f32, tokens.card_border), egui::StrokeKind::Inside);

    p.text(
        Pos2::new(rect.left() + 10.0, rect.top() + 8.0),
        Align2::LEFT_TOP,
        "ADSR ENVELOPE",
        FontId::proportional(10.0),
        tokens.text_muted,
    );

    let pad_x = 12.0_f32;
    let top_y = rect.top() + 26.0;
    let bot_y = rect.bottom() - 12.0;
    let w = rect.width() - 2.0 * pad_x;
    let h = (bot_y - top_y).max(10.0);

    let a_w = (attack_s.sqrt() * 0.28).clamp(0.06, 0.30) * w;
    let d_w = (decay_s.sqrt() * 0.28).clamp(0.08, 0.28) * w;
    let r_w = (release_s.sqrt() * 0.28).clamp(0.08, 0.30) * w;
    let s_w = (w - a_w - d_w - r_w).max(w * 0.14);

    let p0 = Pos2::new(rect.left() + pad_x, bot_y);
    let p1 = Pos2::new(p0.x + a_w, top_y);
    let p2 = Pos2::new(p1.x + d_w, bot_y - sustain.clamp(0.0, 1.0) * h);
    let p3 = Pos2::new(p2.x + s_w, p2.y);
    let p4 = Pos2::new((p3.x + r_w).min(rect.right() - pad_x), bot_y);

    let pts = vec![p0, p1, p2, p3, p4];
    p.add(egui::Shape::line(pts.clone(), Stroke::new(5.0_f32, tokens.accent.linear_multiply(0.22))));
    p.add(egui::Shape::line(pts, Stroke::new(2.2_f32, tokens.accent)));
    for node in [p1, p2, p3] {
        p.circle_filled(node, 3.2_f32, tokens.text_primary);
        p.circle_stroke(node, 3.2_f32, Stroke::new(1.2_f32, tokens.accent));
    }
}

/// Authentic 25-key (C3–C5) MicroFreak capacitive touch keyboard with white/black keys & glowing pressure halo.
pub fn paint_capacitive_keyboard(
    painter: &egui::Painter,
    rect: Rect,
    touch_active: bool,
    touch_x: f32,
    touch_y: f32,
    touch_z: f32,
    tokens: &ThemeTokens,
) {
    let r = tokens.render.corner_radius as f32;
    painter.rect_filled(rect, r, tokens.knob_track);
    painter.rect_stroke(rect, r, Stroke::new(1.4_f32, tokens.card_border), egui::StrokeKind::Inside);

    // 15 white keys across C3..C5
    let white_count = 15usize;
    let key_w = (rect.width() - 12.0) / white_count as f32;
    let top_y = rect.top() + 6.0;
    let bot_y = rect.bottom() - 6.0;

    let white_fill = if tokens.render.is_light {
        Color32::from_rgb(252, 251, 248)
    } else {
        tokens.card_bg
    };
    let black_fill = if tokens.render.is_light {
        Color32::from_rgb(32, 34, 40)
    } else {
        tokens.bg_canvas
    };

    for i in 0..white_count {
        let x0 = rect.left() + 6.0 + i as f32 * key_w + 1.5;
        let x1 = x0 + key_w - 3.0;
        let kr = Rect::from_min_max(Pos2::new(x0, top_y), Pos2::new(x1, bot_y));
        painter.rect_filled(kr, 3.0, white_fill);
        painter.rect_stroke(
            kr,
            3.0,
            Stroke::new(1.0_f32, tokens.card_border.linear_multiply(0.65)),
            egui::StrokeKind::Inside,
        );
        // Capacitive PCB trace stripe down center of each white key
        let cx = kr.center().x;
        painter.line_segment(
            [Pos2::new(cx, kr.top() + 14.0), Pos2::new(cx, kr.bottom() - 10.0)],
            Stroke::new(1.0_f32, tokens.accent.linear_multiply(0.18)),
        );
    }

    // 10 black sharp keys in authentic 2-3-2-3 pattern
    let black_after = [0usize, 1, 3, 4, 5, 7, 8, 10, 11, 12];
    let bk_h = (bot_y - top_y) * 0.58;
    let bk_w = key_w * 0.62;
    for &wi in &black_after {
        let cx = rect.left() + 6.0 + (wi + 1) as f32 * key_w;
        let kr = Rect::from_min_max(
            Pos2::new(cx - bk_w * 0.5, top_y),
            Pos2::new(cx + bk_w * 0.5, top_y + bk_h),
        );
        painter.rect_filled(kr, 3.0, black_fill);
        painter.rect_stroke(
            kr,
            3.0,
            Stroke::new(1.2_f32, tokens.accent.linear_multiply(0.65)),
            egui::StrokeKind::Inside,
        );
    }

    // Glowing multi-ring expressive touch halo
    if touch_active {
        let px = rect.left() + 6.0 + touch_x.clamp(0.0, 1.0) * (rect.width() - 12.0);
        let py = bot_y - touch_y.clamp(0.0, 1.0) * (bot_y - top_y);
        let pos = Pos2::new(px, py);
        let rad = 12.0 + touch_z.clamp(0.0, 1.0) * 24.0;
        painter.circle_filled(pos, rad * 1.45, tokens.accent.linear_multiply(0.14));
        painter.circle_filled(pos, rad, tokens.accent.linear_multiply(0.32));
        painter.circle_stroke(pos, rad, Stroke::new(2.4_f32, tokens.accent));
        painter.circle_stroke(pos, rad * 0.55, Stroke::new(1.5_f32, tokens.mod_ring));
        painter.text(
            Pos2::new(pos.x, (pos.y - rad - 10.0).max(rect.top() + 8.0)),
            Align2::CENTER_CENTER,
            format!("X:{:.2} Y:{:.2} Z:{:.2}", touch_x, touch_y, touch_z),
            FontId::proportional(10.0),
            tokens.text_primary,
        );
    }
}

fn draw_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    a0: f32,
    a1: f32,
    stroke: Stroke,
) {
    let steps = 22usize;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = (i as f32) / (steps as f32);
        let a = a0 + (a1 - a0) * t;
        pts.push(Pos2::new(center.x + a.cos() * radius, center.y + a.sin() * radius));
    }
    painter.add(egui::Shape::line(pts, stroke));
}

fn format_param_value(v: f32) -> String {
    if v.abs() >= 1000.0 {
        format!("{:.1}k", v / 1000.0)
    } else if v.abs() >= 10.0 {
        format!("{:.1}", v)
    } else {
        format!("{:.2}", v)
    }
}

/// Live custom micro-visualizer embedded inside Milestone 4 FX effector cards.
/// Returns `true` if `kind` has a custom micro-display and was painted.
pub fn paint_effector_visualizer(
    ui: &mut Ui,
    kind: opensynth_core::ModuleKind,
    params: &[opensynth_preset::PresetParam],
    anim_phase: f32,
    tokens: &ThemeTokens,
) -> bool {
    use opensynth_core::ModuleKind;

    if !matches!(
        kind,
        ModuleKind::GranularCloud
            | ModuleKind::ShimmerPitchDelay
            | ModuleKind::TapeSatComp
            | ModuleKind::LoFiCrusher
            | ModuleKind::FormantFilter
            | ModuleKind::FreqShifter
            | ModuleKind::StereoEqTilt
            | ModuleKind::TremoloAutoPan
            | ModuleKind::HarmonicExciter
    ) {
        return false;
    }

    let get_p = |id: u8, def: f32| -> f32 {
        params.iter().find(|p| p.id == id).map(|p| p.value).unwrap_or(def)
    };

    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 5.0, tokens.bg_canvas.linear_multiply(0.85));
    painter.rect_stroke(
        rect,
        5.0,
        Stroke::new(1.0, tokens.card_border.linear_multiply(0.55)),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink2(Vec2::new(6.0, 5.0));

    match kind {
        ModuleKind::GranularCloud => {
            let grain_ms = get_p(0, 65.0);
            let density = get_p(1, 0.72);
            let pitch = get_p(2, 12.0);
            let spread = get_p(3, 0.75);
            let freeze = get_p(4, 0.0) >= 0.5;
            let count = (5.0 + density * 11.0) as usize;
            let grain_w = (4.0 + (grain_ms / 180.0) * 14.0).clamp(4.0, 18.0);
            for k in 0..count {
                let kf = k as f32;
                let t = if freeze {
                    (kf * 0.271) % 1.0
                } else {
                    (kf * 0.271 + anim_phase * (0.28 + (k % 3) as f32 * 0.09)) % 1.0
                };
                let y_norm = 0.5 + (((kf * 1.618).sin()) * 0.42 * spread);
                let cx = inner.left() + t * inner.width();
                let cy = inner.top() + y_norm.clamp(0.12, 0.88) * inner.height();
                let col = if freeze { tokens.mod_ring } else { tokens.accent };
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(grain_w, 4.0)),
                    2.0,
                    col.linear_multiply(0.72),
                );
            }
            let badge = if freeze {
                "FROZEN CLOUD".to_string()
            } else {
                format!("GRAIN {:+.0}st · {:.0}ms", pitch, grain_ms)
            };
            painter.text(
                Pos2::new(inner.right() - 2.0, inner.top() + 6.0),
                Align2::RIGHT_CENTER,
                badge,
                FontId::proportional(9.5),
                if freeze { tokens.mod_ring } else { tokens.text_muted },
            );
        }

        ModuleKind::FormantFilter => {
            let vowel = get_p(0, 0.5).clamp(0.0, 4.0);
            let res = get_p(1, 0.65);
            let shift = get_p(2, 1.0);
            let centers: [[f32; 3]; 5] = [
                [0.22, 0.36, 0.74],
                [0.16, 0.58, 0.76],
                [0.09, 0.70, 0.88],
                [0.18, 0.28, 0.72],
                [0.10, 0.30, 0.68],
            ];
            let i0 = (vowel as usize).min(3);
            let frac = vowel - i0 as f32;
            let mut peaks = [0.0f32; 3];
            for b in 0..3 {
                peaks[b] = ((centers[i0][b] * (1.0 - frac) + centers[i0 + 1][b] * frac) * (0.65 + shift * 0.35)).clamp(0.06, 0.94);
            }
            let steps = 44usize;
            let mut pts = Vec::with_capacity(steps + 1);
            for s in 0..=steps {
                let x_norm = s as f32 / steps as f32;
                let mut h = 0.08f32;
                for &pk in &peaks {
                    let d = (x_norm - pk) / (0.11 - res * 0.06).max(0.03);
                    h += (-d * d).exp() * 0.65;
                }
                let y = inner.bottom() - h.clamp(0.05, 0.95) * inner.height();
                pts.push(Pos2::new(inner.left() + x_norm * inner.width(), y));
            }
            painter.add(egui::Shape::line(pts, Stroke::new(1.8, tokens.mod_ring)));
            let labels = ["A", "E", "I", "O", "U"];
            let active_v = (vowel.round() as usize).min(4);
            for (idx, &lbl) in labels.iter().enumerate() {
                let lx = inner.left() + 8.0 + (idx as f32) * 14.0;
                painter.text(
                    Pos2::new(lx, inner.top() + 6.0),
                    Align2::CENTER_CENTER,
                    lbl,
                    FontId::proportional(9.5),
                    if idx == active_v { tokens.accent } else { tokens.text_muted.linear_multiply(0.55) },
                );
            }
        }

        ModuleKind::TapeSatComp => {
            let drive = get_p(0, 0.42);
            let comp = get_p(1, 0.38);
            let steps = 32usize;
            let mut pts = Vec::with_capacity(steps + 1);
            let drv = 1.0 + drive * 3.0;
            for s in 0..=steps {
                let xn = (s as f32 / steps as f32) * 2.0 - 1.0;
                let yn = (xn * drv).tanh() / drv.tanh().max(0.2);
                let x = inner.left() + (s as f32 / steps as f32) * inner.width();
                let y = inner.center().y - yn * (inner.height() * 0.44);
                pts.push(Pos2::new(x, y));
            }
            painter.add(egui::Shape::line(pts, Stroke::new(1.8, tokens.cable_audio)));
            painter.text(
                Pos2::new(inner.right() - 2.0, inner.top() + 6.0),
                Align2::RIGHT_CENTER,
                format!("TAPE {:.0}% · COMP {:.0}%", drive * 100.0, comp * 100.0),
                FontId::proportional(9.5),
                tokens.text_muted,
            );
        }

        ModuleKind::StereoEqTilt => {
            let low = get_p(0, 2.0);
            let high = get_p(1, 1.5);
            let tilt = get_p(2, 0.0);
            let width = get_p(3, 1.2);
            let steps = 32usize;
            let mut pts = Vec::with_capacity(steps + 1);
            for s in 0..=steps {
                let x_norm = s as f32 / steps as f32;
                let low_w = (1.0 - x_norm * 2.2).clamp(0.0, 1.0);
                let hi_w = ((x_norm - 0.5) * 2.2).clamp(0.0, 1.0);
                let db = low * low_w + high * hi_w + tilt * (x_norm * 2.0 - 1.0) * 6.0;
                let y = inner.center().y - (db / 14.0).clamp(-0.9, 0.9) * (inner.height() * 0.45);
                pts.push(Pos2::new(inner.left() + x_norm * inner.width(), y));
            }
            painter.line_segment(
                [Pos2::new(inner.left(), inner.center().y), Pos2::new(inner.right(), inner.center().y)],
                Stroke::new(0.8, tokens.card_border.linear_multiply(0.5)),
            );
            painter.add(egui::Shape::line(pts, Stroke::new(1.8, tokens.accent)));
            painter.text(
                Pos2::new(inner.right() - 2.0, inner.top() + 6.0),
                Align2::RIGHT_CENTER,
                format!("EQ W:{:.0}%", width * 100.0),
                FontId::proportional(9.5),
                tokens.text_muted,
            );
        }

        ModuleKind::HarmonicExciter => {
            let even = get_p(0, 0.38);
            let odd = get_p(1, 0.26);
            let air = get_p(2, 0.32);
            let sub = get_p(3, 0.22);
            let bars = [
                (0.70 + sub * 0.28, true),
                (0.20 + even * 0.72, false),
                (0.18 + odd * 0.70, true),
                (0.10 + even * 0.52, false),
                (0.10 + odd * 0.48, true),
                (0.08 + air * 0.65, false),
                (0.08 + air * 0.78, true),
                (0.06 + air * 0.58, false),
            ];
            for (idx, &(amp, is_odd)) in bars.iter().enumerate() {
                let x = inner.left() + 8.0 + (idx as f32) * (inner.width() - 16.0) / 8.0;
                let h = (amp * inner.height()).clamp(3.0, inner.height());
                let col = if is_odd { tokens.accent } else { tokens.mod_ring };
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x, inner.bottom() - h), Vec2::new(6.0, h)),
                    2.0,
                    col.linear_multiply(0.75),
                );
            }
            painter.text(
                Pos2::new(inner.right() - 2.0, inner.top() + 6.0),
                Align2::RIGHT_CENTER,
                format!("HARM E:{:.0}% O:{:.0}%", even * 100.0, odd * 100.0),
                FontId::proportional(9.5),
                tokens.text_muted,
            );
        }

        ModuleKind::TremoloAutoPan => {
            let rate = get_p(0, 2.8);
            let depth = get_p(1, 0.62);
            let ph_off = get_p(2, 0.50);
            let steps = 36usize;
            let mut pts_l = Vec::with_capacity(steps + 1);
            let mut pts_r = Vec::with_capacity(steps + 1);
            for s in 0..=steps {
                let x_norm = s as f32 / steps as f32;
                let ang = x_norm * TAU * 2.0 + anim_phase * rate.clamp(0.5, 4.0);
                let yl = inner.center().y - ang.sin() * depth * (inner.height() * 0.40);
                let yr = inner.center().y - (ang + ph_off * TAU).sin() * depth * (inner.height() * 0.40);
                let x = inner.left() + x_norm * inner.width();
                pts_l.push(Pos2::new(x, yl));
                pts_r.push(Pos2::new(x, yr));
            }
            painter.add(egui::Shape::line(pts_l, Stroke::new(1.6, tokens.accent)));
            painter.add(egui::Shape::line(pts_r, Stroke::new(1.4, tokens.mod_ring.linear_multiply(0.85))));
            painter.text(
                Pos2::new(inner.right() - 2.0, inner.top() + 6.0),
                Align2::RIGHT_CENTER,
                format!("PAN {:.1}Hz", rate),
                FontId::proportional(9.5),
                tokens.text_muted,
            );
        }

        ModuleKind::ShimmerPitchDelay => {
            let fb = get_p(1, 0.56);
            let pitch = get_p(2, 12.0);
            let shim = get_p(3, 0.55);
            for tap in 0..7 {
                let amp = fb.powi(tap) * 0.9;
                let x = inner.left() + 10.0 + (tap as f32) * (inner.width() - 20.0) / 6.5;
                let h = (amp * inner.height()).clamp(3.0, inner.height());
                let col = if tap % 2 == 0 { tokens.accent } else { tokens.mod_ring };
                painter.rect_filled(
                    Rect::from_min_size(Pos2::new(x, inner.bottom() - h), Vec2::new(7.0, h)),
                    2.0,
                    col.linear_multiply(0.45 + shim * 0.5),
                );
            }
            painter.text(
                Pos2::new(inner.right() - 2.0, inner.top() + 6.0),
                Align2::RIGHT_CENTER,
                format!("SHIMMER {:+.0}st", pitch),
                FontId::proportional(9.5),
                tokens.text_muted,
            );
        }

        ModuleKind::FreqShifter => {
            let shift_hz = get_p(0, 12.0);
            let spread = get_p(1, 0.65);
            let cx = inner.center().x;
            let norm = (shift_hz / 400.0).clamp(-1.0, 1.0);
            let x_l = cx + norm * (inner.width() * 0.44);
            let x_r = cx + norm * (1.0 - spread * 2.0) * (inner.width() * 0.44);
            painter.line_segment(
                [Pos2::new(cx, inner.top()), Pos2::new(cx, inner.bottom())],
                Stroke::new(1.0, tokens.card_border),
            );
            painter.line_segment(
                [Pos2::new(cx, inner.center().y - 5.0), Pos2::new(x_l, inner.center().y - 5.0)],
                Stroke::new(3.0, tokens.accent),
            );
            painter.line_segment(
                [Pos2::new(cx, inner.center().y + 5.0), Pos2::new(x_r, inner.center().y + 5.0)],
                Stroke::new(3.0, tokens.mod_ring),
            );
            painter.text(
                Pos2::new(inner.right() - 2.0, inner.top() + 6.0),
                Align2::RIGHT_CENTER,
                format!("BODE {:+.1}Hz", shift_hz),
                FontId::proportional(9.5),
                tokens.text_muted,
            );
        }

        ModuleKind::LoFiCrusher => {
            let bits = get_p(0, 10.0);
            let ds = get_p(1, 3.0);
            let steps = (36.0 / ds.clamp(1.0, 12.0)).clamp(6.0, 36.0) as usize;
            let levels = 2.0_f32.powf((bits * 0.45).clamp(1.5, 6.0));
            let mut pts = Vec::with_capacity(steps * 2);
            for s in 0..steps {
                let x0 = inner.left() + (s as f32 / steps as f32) * inner.width();
                let x1 = inner.left() + ((s + 1) as f32 / steps as f32) * inner.width();
                let raw = ((s as f32 / steps as f32) * TAU).sin();
                let q = (raw * levels).round() / levels;
                let y = inner.center().y - q * (inner.height() * 0.42);
                pts.push(Pos2::new(x0, y));
                pts.push(Pos2::new(x1, y));
            }
            painter.add(egui::Shape::line(pts, Stroke::new(1.7, tokens.cable_gate)));
            painter.text(
                Pos2::new(inner.right() - 2.0, inner.top() + 6.0),
                Align2::RIGHT_CENTER,
                format!("{:.0}-BIT · {:.0}x", bits, ds),
                FontId::proportional(9.5),
                tokens.text_muted,
            );
        }

        _ => {}
    }

    true
}

// ============================================================================
// OmniFX-Grade Hybrid Raster + Vector Studio Widgets (Flowchart #19 / Task 2)
// Reuses embedded 32-bit RGBA PNG sprites from `UiRasterAtlas` while rendering
// all 60 FPS dynamic meters, arcs, waveforms, curves, halos & cables in vector.
// ============================================================================

/// Draw a transparent 32-bit RGBA 3.5mm Eurorack hex patch jack socket.
pub fn paint_jack_raster(
    painter: &egui::Painter,
    center: Pos2,
    diameter: f32,
    active: bool,
    hovered: bool,
    atlas: &crate::ui_assets::UiRasterAtlas,
) {
    let tex = if active { &atlas.jack_active } else { &atlas.jack_idle };
    let rect = Rect::from_center_size(center, Vec2::splat(diameter));
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(tex.id(), rect, uv, Color32::WHITE);
    if hovered {
        painter.circle_stroke(
            center,
            diameter * 0.54,
            Stroke::new(1.5, Color32::from_rgb(56, 189, 248)),
        );
    }
}

/// Draw a slim vertical stereo LED meter (`In` or `Out`) using the embedded raster housing
/// plus live 60 FPS segmented green -> amber -> coral LED bars.
pub fn paint_stereo_meter_raster(
    painter: &egui::Painter,
    rect: Rect,
    level_l: f32,
    level_r: f32,
    label: &str,
    atlas: &crate::ui_assets::UiRasterAtlas,
    tokens: &ThemeTokens,
) {
    // Card background
    painter.rect_filled(rect, 8.0, Color32::from_rgb(26, 28, 34));
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.0_f32, tokens.card_border),
        egui::StrokeKind::Inside,
    );

    // Top dB readout
    let peak = level_l.max(level_r).clamp(0.0, 1.5);
    let db = if peak > 1e-4 {
        (20.0 * peak.log10()).clamp(-48.0, 3.0)
    } else {
        -48.0
    };
    let db_txt = if db <= -47.0 {
        "-inf".to_string()
    } else {
        format!("{:+.1}", db)
    };
    painter.text(
        Pos2::new(rect.center().x, rect.top() + 10.0),
        Align2::CENTER_CENTER,
        db_txt,
        FontId::monospace(8.5),
        tokens.text_muted,
    );

    // Raster meter housing centered inside card with exact 1:1 natural aspect (97/192 = 0.505)
    let avail_h = (rect.height() - 38.0).max(24.0);
    let avail_w = (rect.width() - 10.0).max(16.0);
    let nat_ar = 97.0_f32 / 192.0_f32;
    let (mw, mh) = if avail_w / avail_h > nat_ar {
        (avail_h * nat_ar, avail_h)
    } else {
        (avail_w, avail_w / nat_ar)
    };
    let meter_rect = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 20.0 + avail_h * 0.5),
        Vec2::new(mw, mh),
    );
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(atlas.meter_housing.id(), meter_rect, uv, Color32::WHITE);

    // Live segmented stereo LED bars overlaid inside the housing slots
    let segs = 12usize;
    let slot_w = (meter_rect.width() * 0.24).max(3.0);
    let l_x = meter_rect.center().x - slot_w - 2.0;
    let r_x = meter_rect.center().x + 2.0;
    let inner_top = meter_rect.top() + 6.0;
    let inner_h = (meter_rect.height() - 12.0).max(8.0);
    let seg_h = (inner_h / segs as f32) - 1.5;

    let norm_l = ((level_l.clamp(0.0, 1.2) / 1.0).powf(0.55)).clamp(0.0, 1.0);
    let norm_r = ((level_r.clamp(0.0, 1.2) / 1.0).powf(0.55)).clamp(0.0, 1.0);

    for s in 0..segs {
        let frac = (s as f32 + 0.5) / segs as f32;
        let y_bot = inner_top + inner_h - (s as f32 / segs as f32) * inner_h;
        let y_top = y_bot - seg_h.max(1.5);
        let seg_col = if frac > 0.85 {
            Color32::from_rgb(251, 113, 133)
        } else if frac > 0.65 {
            Color32::from_rgb(245, 158, 11)
        } else {
            Color32::from_rgb(52, 211, 153)
        };
        if norm_l >= frac {
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(l_x, y_top), Pos2::new(l_x + slot_w, y_bot)),
                1.0,
                seg_col,
            );
        }
        if norm_r >= frac {
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(r_x, y_top), Pos2::new(r_x + slot_w, y_bot)),
                1.0,
                seg_col,
            );
        }
    }

    // Bottom label ("In" / "Out")
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 9.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(9.5),
        tokens.text_muted,
    );
}

/// Hybrid Raster+Vector Rotary Knob: draws the photorealistic RGBA knob sprite
/// (`knob_matte.png` or `knob_titanium.png`) inside a 270-degree luminous colored arc ring,
/// rotating indicator tick, optional Auto-Sweep range arc, and crisp value/label readout.
/// Returns `(value_changed, open_hud_clicked, knob_center)`.
#[allow(clippy::too_many_arguments)]
pub fn rotary_knob_raster(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    diameter: f32,
    accent: Color32,
    sweep: Option<KnobSweepVisual>,
    use_titanium: bool,
    atlas: &crate::ui_assets::UiRasterAtlas,
    tokens: &ThemeTokens,
) -> (bool, bool, Pos2) {
    let total_w = (diameter + 20.0).max(64.0);
    let total_h = diameter + 30.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::click_and_drag());

    let mut changed = false;
    if response.dragged() {
        let delta = -response.drag_delta().y;
        if delta.abs() > 0.0 {
            let sensitivity = if ui.input(|i| i.modifiers.shift) { 0.0014 } else { 0.0052 };
            let mut norm = normalize_param(*value, min, max);
            norm = (norm + delta * sensitivity).clamp(0.0, 1.0);
            *value = denormalize_param(norm, min, max);
            changed = true;
        }
    }
    if response.double_clicked() {
        *value = (min + max) * 0.5;
        changed = true;
    }
    let open_hud = response.secondary_clicked();

    let norm = normalize_param(*value, min, max);
    let center = Pos2::new(rect.center().x, rect.top() + diameter * 0.5 + 3.0);
    let arc_r = diameter * 0.48;
    let cap_r = diameter * 0.39;
    let painter = ui.painter_at(rect);

    let start_ang = std::f32::consts::FRAC_PI_2 + 0.72;
    let sweep_span = TAU - 1.44;
    let cur_ang = start_ang + norm * sweep_span;

    // 1. Background 270-degree track arc
    let arc_pts = |a0: f32, a1: f32, r: f32, steps: usize| -> Vec<Pos2> {
        (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                let a = a0 + (a1 - a0) * t;
                Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r)
            })
            .collect()
    };
    painter.add(egui::Shape::line(
        arc_pts(start_ang, start_ang + sweep_span, arc_r, 32),
        Stroke::new(2.2_f32, Color32::from_rgb(44, 48, 58)),
    ));

    // 2. Active luminous value arc (thin refined 2.2px + subtle soft glow matching Reference A/B)
    if norm > 0.004 {
        painter.add(egui::Shape::line(
            arc_pts(start_ang, cur_ang, arc_r, 28),
            Stroke::new(4.6_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 38)),
        ));
        painter.add(egui::Shape::line(
            arc_pts(start_ang, cur_ang, arc_r, 28),
            Stroke::new(2.2_f32, accent),
        ));
    }

    // 3. Optional Auto-Sweep Start <-> End glowing rim arc
    if let Some(sw) = sweep {
        let a_min = start_ang + sw.min_norm.clamp(0.0, 1.0) * sweep_span;
        let a_max = start_ang + sw.max_norm.clamp(0.0, 1.0) * sweep_span;
        painter.add(egui::Shape::line(
            arc_pts(a_min, a_max, arc_r + 3.0, 20),
            Stroke::new(2.0_f32, tokens.mod_ring),
        ));
    }

    // 4. Embedded RGBA raster knob cap sprite
    let tex = if use_titanium {
        &atlas.knob_titanium
    } else {
        &atlas.knob_matte
    };
    let cap_rect = Rect::from_center_size(center, Vec2::splat(cap_r * 2.0));
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(tex.id(), cap_rect, uv, Color32::WHITE);

    // 5. Dynamic rotating indicator needle over the raster cap
    let p_in = Pos2::new(
        center.x + cur_ang.cos() * (cap_r * 0.28),
        center.y + cur_ang.sin() * (cap_r * 0.28),
    );
    let p_out = Pos2::new(
        center.x + cur_ang.cos() * (cap_r * 0.86),
        center.y + cur_ang.sin() * (cap_r * 0.86),
    );
    painter.line_segment([p_in, p_out], Stroke::new(2.2, Color32::from_rgb(245, 248, 255)));

    // 6. Crisp numeric value & parameter label underneath
    let val_str = if max >= 1000.0 {
        if *value >= 1000.0 {
            format!("{:.1} kHz", *value / 1000.0)
        } else {
            format!("{:.0} Hz", *value)
        }
    } else if max <= 1.05 && min >= 0.0 {
        format!("{:.0}%", *value * 100.0)
    } else {
        format!("{:.2}", *value)
    };
    painter.text(
        Pos2::new(rect.center().x, center.y + arc_r + 9.0),
        Align2::CENTER_CENTER,
        val_str,
        FontId::monospace(9.5),
        tokens.text_primary,
    );
    painter.text(
        Pos2::new(rect.center().x, center.y + arc_r + 21.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(9.0),
        tokens.text_muted,
    );

    (changed, open_hud, center)
}

/// Zone 3 Hero Center Visualizer Stage matching our exact CAD Blueprint:
/// - Left (68%): Live glowing stereo Waveform Oscilloscope + interactive Cerulean Filter Curve & FFT
///   (switches to Before/After dry cyan vs fiery amber-coral saturated wave when `focus_harmonics` is true).
/// - Top-Right (32%): Analog Saturation Transfer S-Curve (`tanh`) with live operating drive dot.
/// - Bottom-Right (32%): 8-Bar Harmonic Overtone Spectrum (`2nd..7th, Air, Sub`) with peak-hold caps.
#[allow(clippy::too_many_arguments)]
pub fn paint_omnifx_hero_stage(
    ui: &mut Ui,
    rect: Rect,
    scope: &[f32],
    anim_phase: f32,
    cutoff_hz: f32,
    resonance: f32,
    sat_drive: f32,
    harm_even: f32,
    harm_odd: f32,
    harm_air: f32,
    harm_sub: f32,
    focus_harmonics: bool,
    tokens: &ThemeTokens,
) {
    let painter = ui.painter_at(rect);
    let gap = 10.0_f32;
    let right_w = (rect.width() * 0.305).clamp(240.0, 400.0);
    let left_w = (rect.width() - right_w - gap).max(260.0);

    let left_rect = Rect::from_min_size(rect.min, Vec2::new(left_w, rect.height()));
    let right_top_h = (rect.height() - gap) * 0.5;
    let right_top = Rect::from_min_size(
        Pos2::new(left_rect.right() + gap, rect.top()),
        Vec2::new(right_w, right_top_h),
    );
    let right_bot = Rect::from_min_size(
        Pos2::new(left_rect.right() + gap, right_top.bottom() + gap),
        Vec2::new(right_w, rect.height() - right_top_h - gap),
    );

    let panel_bg = Color32::from_rgb(20, 22, 27);
    let grid_col = Color32::from_rgba_unmultiplied(148, 163, 184, 22);

    // ------------------------------------------------------------------------
    // Z3-A: Main Waveform Oscilloscope + Filter Curve + Live FFT (Reference A/B)
    // ------------------------------------------------------------------------
    painter.rect_filled(left_rect, 8.0, panel_bg);
    painter.rect_stroke(left_rect, 8.0, Stroke::new(1.0_f32, tokens.card_border), egui::StrokeKind::Inside);
    let l_in = Rect::from_min_max(
        Pos2::new(left_rect.left() + 34.0, left_rect.top() + 14.0),
        Pos2::new(left_rect.right() - 14.0, left_rect.bottom() - 20.0),
    );

    // Subtle studio grid lines
    let db_labels = ["+24", "+12", "0", "-12", "-24"];
    for i in 0..5 {
        let frac = i as f32 / 4.0;
        let y = l_in.top() + frac * l_in.height();
        let line_col = if i == 2 {
            Color32::from_rgba_unmultiplied(148, 163, 184, 34)
        } else {
            grid_col
        };
        painter.line_segment([Pos2::new(l_in.left(), y), Pos2::new(l_in.right(), y)], Stroke::new(1.0_f32, line_col));
        painter.text(
            Pos2::new(l_in.left() - 8.0, y),
            Align2::RIGHT_CENTER,
            db_labels[i],
            FontId::monospace(8.5),
            tokens.text_muted,
        );
    }
    for i in 1..9 {
        let x = l_in.left() + (i as f32 / 9.0) * l_in.width();
        painter.line_segment([Pos2::new(x, l_in.top()), Pos2::new(x, l_in.bottom())], Stroke::new(1.0_f32, grid_col));
    }

    let live_peak = scope.iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
    let n_pts = 140usize;
    let cy = l_in.center().y;
    let amp = l_in.height() * 0.36;

    if focus_harmonics {
        // Reference B: Before/After Dry (cool cyan) vs Saturated (lush filled glowing coral-amber)
        let mut dry_pts = Vec::with_capacity(n_pts);
        let mut wet_pts = Vec::with_capacity(n_pts);
        let drv = (1.0 + sat_drive * 2.2 + harm_even * 1.4 + harm_odd * 1.4).clamp(1.0, 4.5);
        for i in 0..n_pts {
            let t = i as f32 / (n_pts - 1) as f32;
            let x = l_in.left() + t * l_in.width();
            let s = if live_peak > 0.008 && !scope.is_empty() {
                let idx = ((t * (scope.len() - 1) as f32) as usize).min(scope.len() - 1);
                scope[idx].clamp(-1.0, 1.0)
            } else {
                (t * TAU * 3.0 + anim_phase * 2.2).sin() * 0.72
            };
            let wet = (s * drv + harm_even * 0.25 * s * s).tanh();
            dry_pts.push(Pos2::new(x, cy - s * amp));
            wet_pts.push(Pos2::new(x, cy - wet * amp));
        }
        // Soft translucent coral-amber fill between wet wave and centerline
        let mut fill_poly = Vec::with_capacity(n_pts + 2);
        fill_poly.push(Pos2::new(l_in.left(), cy));
        fill_poly.extend_from_slice(&wet_pts);
        fill_poly.push(Pos2::new(l_in.right(), cy));
        painter.add(egui::Shape::convex_polygon(
            fill_poly,
            Color32::from_rgba_unmultiplied(251, 113, 133, 22),
            Stroke::NONE,
        ));
        painter.add(egui::Shape::line(
            dry_pts,
            Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(110, 178, 228, 165)),
        ));
        painter.add(egui::Shape::line(
            wet_pts.clone(),
            Stroke::new(5.5_f32, Color32::from_rgba_unmultiplied(251, 113, 133, 45)),
        ));
        painter.add(egui::Shape::line(
            wet_pts,
            Stroke::new(2.0_f32, Color32::from_rgb(251, 136, 98)),
        ));
        painter.circle_filled(Pos2::new(l_in.left() + 8.0, l_in.top() + 8.0), 4.0, Color32::from_rgb(251, 136, 98));
        painter.text(
            Pos2::new(l_in.left() + 18.0, l_in.top() + 8.0),
            Align2::LEFT_CENTER,
            "Harmonics & Saturation",
            FontId::proportional(11.0),
            tokens.text_primary,
        );
    } else {
        // Reference A:
        // 1) Translucent cerulean-blue FFT spectrum area fill beneath the filter curve
        let cut_norm = ((cutoff_hz.clamp(25.0, 18_000.0).ln() - 25.0_f32.ln())
            / (18_000.0_f32.ln() - 25.0_f32.ln()))
        .clamp(0.06, 0.94);

        let fft_bins = 72usize;
        let mut fft_pts = Vec::with_capacity(fft_bins);
        for i in 0..fft_bins {
            let t = i as f32 / (fft_bins - 1) as f32;
            let x = l_in.left() + t * l_in.width();
            let ratio = 2.0_f32.powf((t - cut_norm) * 5.8);
            let flt_att = 1.0 / (1.0 + ratio.powf(3.2)).sqrt();
            let spec = (0.42 * (-((t - 0.24) / 0.14).powi(2)).exp()
                + 0.22 * (-((t - 0.50) / 0.18).powi(2)).exp()
                + 0.12 * (t * 42.0 + anim_phase * 2.4).sin().abs() * (1.0 - t * 0.5))
                * (0.35 + 0.65 * flt_att + live_peak * 0.35);
            let y = l_in.bottom() - (spec.clamp(0.02, 0.62) * l_in.height());
            fft_pts.push(Pos2::new(x, y));
        }
        for i in 0..(fft_bins - 1) {
            let p0 = fft_pts[i];
            let p1 = fft_pts[i + 1];
            let quad = vec![
                p0,
                p1,
                Pos2::new(p1.x, l_in.bottom()),
                Pos2::new(p0.x, l_in.bottom()),
            ];
            painter.add(egui::Shape::convex_polygon(
                quad,
                Color32::from_rgba_unmultiplied(56, 130, 210, 32),
                Stroke::NONE,
            ));
        }
        painter.add(egui::Shape::line(
            fft_pts,
            Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(110, 175, 235, 95)),
        ));

        // 2) Lush glowing translucent emerald-teal stereo waveform ribbon (smooth envelope + core)
        let mut upper_pts = Vec::with_capacity(n_pts);
        let mut lower_pts = Vec::with_capacity(n_pts);
        let mut core_pts = Vec::with_capacity(n_pts);
        for i in 0..n_pts {
            let t = i as f32 / (n_pts - 1) as f32;
            let x = l_in.left() + t * l_in.width();
            let edge_taper = (t * 7.0).min(1.0) * ((1.0 - t) * 5.0).min(1.0);
            let (env_h, core_s) = if live_peak > 0.008 && !scope.is_empty() {
                let idx = ((t * (scope.len() - 1) as f32) as usize).min(scope.len() - 1);
                let s = scope[idx].clamp(-1.0, 1.0);
                (s.abs().max(0.06) * edge_taper, s * edge_taper)
            } else {
                // Organic studio bass/synth amplitude packet matching Reference A
                let burst1 = (-((t - 0.14) / 0.065).powi(2)).exp() * 0.78;
                let burst2 = (-((t - 0.37) / 0.055).powi(2)).exp() * 0.62;
                let burst3 = (-((t - 0.56) / 0.075).powi(2)).exp() * 0.44;
                let ripple = (0.14 + 0.18 * (t * TAU * 8.5 - anim_phase * 1.6).sin().abs()) * (1.0 - t * 0.55);
                let e = ((burst1 + burst2 + burst3 + ripple) * edge_taper).clamp(0.02, 0.88);
                let c = (t * TAU * 18.0 + anim_phase * 2.8).sin() * e * 0.42;
                (e, c)
            };
            upper_pts.push(Pos2::new(x, cy - env_h * amp));
            lower_pts.push(Pos2::new(x, cy + env_h * amp));
            core_pts.push(Pos2::new(x, cy - core_s * amp));
        }
        // Translucent emerald ribbon fill between upper and lower envelopes
        for i in 0..(n_pts - 1) {
            let quad = vec![upper_pts[i], upper_pts[i + 1], lower_pts[i + 1], lower_pts[i]];
            painter.add(egui::Shape::convex_polygon(
                quad,
                Color32::from_rgba_unmultiplied(45, 212, 160, 44),
                Stroke::NONE,
            ));
        }
        painter.add(egui::Shape::line(
            upper_pts,
            Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(72, 236, 184, 185)),
        ));
        painter.add(egui::Shape::line(
            lower_pts,
            Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(72, 236, 184, 155)),
        ));
        painter.add(egui::Shape::line(
            core_pts,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(180, 255, 230, 145)),
        ));

        // 3) Cerulean Filter Response Curve + exact on-curve glowing handle dot
        let eval_filter_y = |t: f32| -> f32 {
            let ratio = 2.0_f32.powf((t - cut_norm) * 5.8);
            let mag = 1.0 / (1.0 + ratio.powf(4.0)).sqrt();
            let res_bump = resonance * 0.34 * (-((t - cut_norm) / 0.065).powi(2)).exp();
            l_in.bottom() - ((mag * 0.50 + res_bump).clamp(0.02, 0.94) * l_in.height())
        };
        let mut flt_pts = Vec::with_capacity(72);
        for i in 0..72 {
            let t = i as f32 / 71.0;
            flt_pts.push(Pos2::new(l_in.left() + t * l_in.width(), eval_filter_y(t)));
        }
        painter.add(egui::Shape::line(
            flt_pts.clone(),
            Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(34, 162, 242, 48)),
        ));
        painter.add(egui::Shape::line(
            flt_pts,
            Stroke::new(1.8_f32, Color32::from_rgb(56, 189, 248)),
        ));

        // Handle dot sits EXACTLY ON the filter curve at cut_norm!
        let dot_x = l_in.left() + cut_norm * l_in.width();
        let dot_y = eval_filter_y(cut_norm);
        painter.circle_filled(Pos2::new(dot_x, dot_y), 9.0, Color32::from_rgba_unmultiplied(34, 162, 242, 65));
        painter.circle_filled(Pos2::new(dot_x, dot_y), 4.6, Color32::from_rgb(34, 162, 242));
        painter.circle_stroke(Pos2::new(dot_x, dot_y), 4.6, Stroke::new(1.4_f32, Color32::WHITE));

        // Frequency scale labels along bottom
        for &(lbl, frac) in &[("50", 0.08), ("100", 0.19), ("200", 0.30), ("500", 0.44), ("1k", 0.56), ("2k", 0.67), ("5k", 0.79), ("10k", 0.89), ("20k", 0.97)] {
            painter.text(
                Pos2::new(l_in.left() + frac * l_in.width(), left_rect.bottom() - 8.0),
                Align2::CENTER_CENTER,
                lbl,
                FontId::monospace(8.5),
                tokens.text_muted,
            );
        }
        // Top-right "24 dB/oct" dark pill matching Reference A
        let pill = Rect::from_min_size(
            Pos2::new(left_rect.right() - 104.0, left_rect.top() + 8.0),
            Vec2::new(94.0, 22.0),
        );
        painter.rect_filled(pill, 5.0, Color32::from_rgb(28, 31, 38));
        painter.rect_stroke(pill, 5.0, Stroke::new(1.0_f32, tokens.card_border), egui::StrokeKind::Inside);
        painter.text(
            pill.center(),
            Align2::CENTER_CENTER,
            format!("24 dB/oct"),
            FontId::proportional(10.0),
            tokens.text_primary,
        );
    }

    // ------------------------------------------------------------------------
    // Z3-B: Analog Saturation Transfer S-Curve (Top-Right)
    // ------------------------------------------------------------------------
    painter.rect_filled(right_top, 8.0, panel_bg);
    painter.rect_stroke(right_top, 8.0, Stroke::new(1.0_f32, tokens.card_border), egui::StrokeKind::Inside);
    let rt_in = right_top.shrink2(Vec2::new(10.0, 10.0));
    painter.text(
        Pos2::new(rt_in.left(), rt_in.top() + 5.0),
        Align2::LEFT_CENTER,
        "Analog Saturation Transfer Curve",
        FontId::proportional(10.0),
        tokens.text_primary,
    );
    let curve_box = Rect::from_min_max(
        Pos2::new(rt_in.left(), rt_in.top() + 18.0),
        rt_in.max,
    );
    painter.line_segment(
        [Pos2::new(curve_box.left(), curve_box.center().y), Pos2::new(curve_box.right(), curve_box.center().y)],
        Stroke::new(1.0, grid_col),
    );
    painter.line_segment(
        [Pos2::new(curve_box.center().x, curve_box.top()), Pos2::new(curve_box.center().x, curve_box.bottom())],
        Stroke::new(1.0, grid_col),
    );
    let drive_gain = (1.2 + sat_drive * 2.6).clamp(1.2, 5.0);
    let mut s_pts = Vec::with_capacity(48);
    for i in 0..48 {
        let u = (i as f32 / 47.0) * 2.0 - 1.0;
        let y_v = (u * drive_gain).tanh();
        let px = curve_box.left() + (u * 0.5 + 0.5) * curve_box.width();
        let py = curve_box.center().y - y_v * (curve_box.height() * 0.44);
        s_pts.push(Pos2::new(px, py));
    }
    painter.add(egui::Shape::line(
        s_pts.clone(),
        Stroke::new(5.0, Color32::from_rgba_unmultiplied(245, 158, 11, 55)),
    ));
    painter.add(egui::Shape::line(s_pts, Stroke::new(2.0, Color32::from_rgb(251, 146, 60))));
    let op_u = (0.35 + sat_drive * 0.35).clamp(0.15, 0.85);
    let op_x = curve_box.left() + (op_u * 0.5 + 0.5) * curve_box.width();
    let op_y = curve_box.center().y - (op_u * drive_gain).tanh() * (curve_box.height() * 0.44);
    painter.circle_filled(Pos2::new(op_x, op_y), 6.5, Color32::from_rgba_unmultiplied(251, 113, 133, 85));
    painter.circle_filled(Pos2::new(op_x, op_y), 3.6, Color32::from_rgb(251, 146, 60));

    // ------------------------------------------------------------------------
    // Z3-C: 8-Bar Harmonic Overtone Spectrum (Bottom-Right)
    // ------------------------------------------------------------------------
    painter.rect_filled(right_bot, 8.0, panel_bg);
    painter.rect_stroke(right_bot, 8.0, Stroke::new(1.0_f32, tokens.card_border), egui::StrokeKind::Inside);
    let rb_in = right_bot.shrink2(Vec2::new(10.0, 10.0));
    painter.text(
        Pos2::new(rb_in.left(), rb_in.top() + 5.0),
        Align2::LEFT_CENTER,
        "Harmonic Overtone Spectrum",
        FontId::proportional(10.0),
        tokens.text_primary,
    );
    let labels = ["2nd", "3rd", "4th", "5th", "6th", "7th", "Air", "Sub"];
    let pulse = 0.85 + 0.15 * (anim_phase * 4.0).sin().abs() + live_peak * 0.45;
    let heights = [
        (0.22 + harm_even * 0.72) * pulse,
        (0.18 + harm_odd * 0.75) * pulse,
        (0.12 + harm_even * 0.52) * pulse,
        (0.10 + harm_odd * 0.48) * pulse,
        (0.08 + harm_even * 0.40) * pulse,
        (0.08 + harm_odd * 0.34) * pulse,
        (0.10 + harm_air * 0.78) * pulse,
        (0.15 + harm_sub * 0.76) * pulse,
    ];
    let bar_area = Rect::from_min_max(
        Pos2::new(rb_in.left(), rb_in.top() + 20.0),
        Pos2::new(rb_in.right(), rb_in.bottom() - 14.0),
    );
    let col_w = bar_area.width() / 8.0;
    for i in 0..8 {
        let bx = bar_area.left() + i as f32 * col_w + col_w * 0.22;
        let bw = (col_w * 0.56).max(6.0);
        let h_norm = heights[i].clamp(0.06, 0.96);
        let bg_r = Rect::from_min_max(Pos2::new(bx, bar_area.top()), Pos2::new(bx + bw, bar_area.bottom()));
        painter.rect_filled(bg_r, 3.0, Color32::from_rgb(30, 33, 42));
        let bar_top = bar_area.bottom() - h_norm * bar_area.height();
        let bar_col = match i {
            0..=1 => Color32::from_rgb(245, 166, 62),
            2..=5 => Color32::from_rgb(244, 114, 128),
            6 => Color32::from_rgb(167, 120, 250),
            _ => Color32::from_rgb(138, 124, 248),
        };
        // Soft outer luminous glow halo + smooth 4-band vertical gradient fill (Reference A/B)
        let bar_h = (bar_area.bottom() - bar_top).max(2.0);
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(bx - 2.0, bar_top - 2.0), Pos2::new(bx + bw + 2.0, bar_area.bottom())),
            4.0,
            Color32::from_rgba_unmultiplied(bar_col.r(), bar_col.g(), bar_col.b(), 28),
        );
        for band in 0..4 {
            let f0 = band as f32 / 4.0;
            let f1 = (band + 1) as f32 / 4.0;
            let y0 = bar_top + f0 * bar_h;
            let y1 = bar_top + f1 * bar_h;
            let alpha = (235.0 - f0 * 125.0) as u8;
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(bx, y0), Pos2::new(bx + bw, y1)),
                if band == 0 { 3.0 } else { 1.0 },
                Color32::from_rgba_unmultiplied(bar_col.r(), bar_col.g(), bar_col.b(), alpha),
            );
        }
        // Subtle glowing peak-hold cap
        let cap_y = (bar_top - 4.0).max(bar_area.top());
        painter.line_segment(
            [Pos2::new(bx + 1.0, cap_y), Pos2::new(bx + bw - 1.0, cap_y)],
            Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(255, 224, 178, 195)),
        );
        painter.text(
            Pos2::new(bx + bw * 0.5, rb_in.bottom() - 5.0),
            Align2::CENTER_CENTER,
            labels[i],
            FontId::monospace(8.5),
            tokens.text_muted,
        );
    }
}

/// Zone 5-A: Interactive Capacitive PITCH & MOD Touch Strips backed by `pitch_mod_panel.png`.
/// Returns `(new_pitch_opt, new_mod_opt, pitch_jack_center, mod_jack_center)`.
pub fn paint_pitch_mod_panel_raster(
    ui: &mut Ui,
    rect: Rect,
    pitch_val: f32, // -1.0..=1.0
    mod_val: f32,   //  0.0..=1.0
    atlas: &crate::ui_assets::UiRasterAtlas,
) -> (Option<f32>, Option<f32>, Pos2, Pos2) {
    let painter = ui.painter_at(rect);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(atlas.pitch_mod_panel.id(), rect, uv, Color32::WHITE);

    // Exact relative geometry matching `pitch_mod_panel.png`
    let pitch_track = Rect::from_min_max(
        Pos2::new(rect.left() + rect.width() * 0.19, rect.top() + rect.height() * 0.22),
        Pos2::new(rect.left() + rect.width() * 0.42, rect.top() + rect.height() * 0.84),
    );
    let mod_track = Rect::from_min_max(
        Pos2::new(rect.left() + rect.width() * 0.58, rect.top() + rect.height() * 0.22),
        Pos2::new(rect.left() + rect.width() * 0.81, rect.top() + rect.height() * 0.84),
    );
    let pitch_jack = Pos2::new(pitch_track.center().x, rect.top() + rect.height() * 0.12);
    let mod_jack = Pos2::new(mod_track.center().x, rect.top() + rect.height() * 0.12);

    let p_resp = ui.interact(pitch_track, ui.id().with("omnifx_pitch_strip"), Sense::click_and_drag());
    let m_resp = ui.interact(mod_track, ui.id().with("omnifx_mod_strip"), Sense::click_and_drag());

    let mut new_pitch = None;
    if p_resp.dragged() || p_resp.clicked() {
        if let Some(pos) = p_resp.interact_pointer_pos() {
            let ny = (1.0 - (pos.y - pitch_track.top()) / pitch_track.height().max(1.0)).clamp(0.0, 1.0);
            new_pitch = Some((ny * 2.0 - 1.0).clamp(-1.0, 1.0));
        }
    } else if p_resp.drag_stopped() {
        // Spring return to center zero
        new_pitch = Some(0.0);
    }

    let mut new_mod = None;
    if m_resp.dragged() || m_resp.clicked() {
        if let Some(pos) = m_resp.interact_pointer_pos() {
            let ny = (1.0 - (pos.y - mod_track.top()) / mod_track.height().max(1.0)).clamp(0.0, 1.0);
            new_mod = Some(ny);
        }
    }

    // Dynamic cyan PITCH glowing thumb + halo (Reference A/B)
    let pv = new_pitch.unwrap_or(pitch_val).clamp(-1.0, 1.0);
    let p_cy = pitch_track.center().y;
    let p_y = p_cy - pv * (pitch_track.height() * 0.42);
    painter.circle_filled(
        Pos2::new(pitch_track.center().x, p_y),
        14.0,
        Color32::from_rgba_unmultiplied(56, 189, 248, 42),
    );
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(pitch_track.center().x, p_y), Vec2::new(pitch_track.width() - 6.0, 5.0)),
        2.5,
        Color32::from_rgb(86, 208, 255),
    );

    // Dynamic amber MOD glowing thumb + soft level fill (Reference A/B)
    let mv = new_mod.unwrap_or(mod_val).clamp(0.0, 1.0);
    let m_y = mod_track.bottom() - mv * mod_track.height();
    let m_fill = Rect::from_min_max(
        Pos2::new(mod_track.left() + 3.0, m_y),
        Pos2::new(mod_track.right() - 3.0, mod_track.bottom() - 2.0),
    );
    painter.rect_filled(m_fill, 2.0, Color32::from_rgba_unmultiplied(245, 158, 11, 38));
    painter.circle_filled(
        Pos2::new(mod_track.center().x, m_y),
        14.0,
        Color32::from_rgba_unmultiplied(245, 158, 11, 52),
    );
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(mod_track.center().x, m_y), Vec2::new(mod_track.width() - 6.0, 5.0)),
        2.5,
        Color32::from_rgb(251, 191, 36),
    );

    (new_pitch, new_mod, pitch_jack, mod_jack)
}

/// Zone 5-B: Authentic 2-Octave MicroFreak Capacitive PCB Keyboard backed by
/// `microfreak_keyboard.png` with 60 FPS dynamic X/Y/Z cyan & amber multi-touch glow halos.
#[allow(clippy::too_many_arguments)]
pub fn paint_microfreak_keyboard_raster(
    painter: &egui::Painter,
    rect: Rect,
    touch_active: bool,
    touch_x: f32,
    touch_y: f32,
    touch_z: f32,
    held_keys: &std::collections::HashSet<u8>,
    base_octave: i32,
    atlas: &crate::ui_assets::UiRasterAtlas,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(atlas.microfreak_keyboard.id(), rect, uv, Color32::WHITE);

    // Live X/Y/Z glow halo for pointer touch
    if touch_active {
        let px = rect.left() + touch_x.clamp(0.0, 1.0) * rect.width();
        let py = rect.top() + (1.0 - touch_y.clamp(0.0, 1.0)) * rect.height();
        let r = 14.0 + touch_z.clamp(0.0, 1.0) * 18.0;
        let col = Color32::from_rgb(56, 189, 248);
        painter.circle_filled(Pos2::new(px, py), r * 1.45, Color32::from_rgba_unmultiplied(56, 189, 248, 35));
        painter.circle_filled(Pos2::new(px, py), r * 0.85, Color32::from_rgba_unmultiplied(56, 189, 248, 95));
        painter.circle_filled(Pos2::new(px, py), r * 0.35, col);
    }

    // Live glowing halos for all held computer-keyboard / MIDI notes
    let base_midi = ((base_octave + 1) * 12) as i32;
    for &midi in held_keys {
        let rel = (midi as i32 - base_midi).clamp(0, 24) as f32 / 24.0;
        let px = rect.left() + (0.04 + rel * 0.92) * rect.width();
        let py = rect.center().y + 10.0;
        painter.circle_filled(Pos2::new(px, py), 24.0, Color32::from_rgba_unmultiplied(245, 158, 11, 45));
        painter.circle_filled(Pos2::new(px, py), 12.0, Color32::from_rgba_unmultiplied(251, 191, 36, 120));
        painter.circle_filled(Pos2::new(px, py), 5.0, Color32::from_rgb(255, 230, 150));
    }
}

/// Interactive OmniFX Unleashed Stage A `ModalResonator` card overlay:
/// Live 24-bar emerald-cyan eigenfrequency spectrum (directly from `opensynth_core::dsp::modal_mode_spectrum`)
/// + 4 clickable Nano Banana RGBA physical-body buttons (`STRING`, `AIR COL`, `MEMBRANE`, `SOLID`).
pub fn paint_modal_resonator_stage(
    ui: &mut Ui,
    rect: Rect,
    body_type: u8,
    material: f32,
    brightness: f32,
    position: f32,
    atlas: Option<&crate::ui_assets::UiRasterAtlas>,
    tokens: &ThemeTokens,
) -> Option<u8> {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, Color32::from_rgb(16, 20, 26));
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.2_f32, Color32::from_rgb(31, 209, 165)),
        egui::StrokeKind::Inside,
    );

    // Header
    painter.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 14.0),
        egui::Align2::LEFT_CENTER,
        "MODAL RESONATOR  •  24-MODE MULTI-PHYSICS",
        egui::FontId::proportional(11.0),
        Color32::from_rgb(31, 209, 165),
    );

    // Live 24-bar eigenfrequency spectrum directly from core DSP
    let spec = opensynth_core::dsp::modal_mode_spectrum(body_type, material, brightness, position);
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 12.0, rect.top() + 28.0),
        Pos2::new(rect.right() - 12.0, rect.bottom() - 48.0),
    );
    painter.rect_filled(plot, 5.0, Color32::from_rgb(12, 15, 20));
    let n = spec.len();
    let step = plot.width() / (n as f32);
    let bar_w = (step * 0.68).max(3.0);
    for (k, &amp) in spec.iter().enumerate() {
        let bx = plot.left() + (k as f32) * step + (step - bar_w) * 0.5;
        let bh = (plot.height() - 8.0) * amp.clamp(0.05, 1.0);
        let br = Rect::from_min_max(
            Pos2::new(bx, plot.bottom() - 4.0 - bh),
            Pos2::new(bx + bar_w, plot.bottom() - 4.0),
        );
        let t = (k as f32) / (n as f32);
        let col = Color32::from_rgb(
            (31.0 + t * 25.0) as u8,
            (209.0 - t * 20.0) as u8,
            (165.0 + t * 83.0) as u8,
        );
        painter.rect_filled(br, 2.0, col);
    }

    // 4 Clickable Physical Body Selector Buttons with Nano Banana RGBA icons
    let labels = ["STRING", "AIR COL", "MEMBRANE", "SOLID"];
    let mut clicked_body: Option<u8> = None;
    let btn_y = rect.bottom() - 40.0;
    let btn_h = 30.0_f32;
    let gap = 8.0_f32;
    let total_w = rect.width() - 24.0;
    let btn_w = (total_w - 3.0 * gap) / 4.0;
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    for (idx, lbl) in labels.iter().enumerate() {
        let bx = rect.left() + 12.0 + (idx as f32) * (btn_w + gap);
        let b_rect = Rect::from_min_size(Pos2::new(bx, btn_y), Vec2::new(btn_w, btn_h));
        let active = body_type as usize == idx;
        let resp = ui.interact(
            b_rect,
            ui.id().with(("modal_body_btn", idx)),
            Sense::click(),
        );
        if resp.clicked() {
            clicked_body = Some(idx as u8);
        }
        let fill = if active {
            Color32::from_rgba_unmultiplied(31, 209, 165, 42)
        } else if resp.hovered() {
            Color32::from_rgb(30, 36, 46)
        } else {
            Color32::from_rgb(20, 24, 31)
        };
        let border = if active {
            Color32::from_rgb(31, 209, 165)
        } else {
            tokens.card_border
        };
        painter.rect_filled(b_rect, 5.0, fill);
        painter.rect_stroke(b_rect, 5.0, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);

        let mut text_x = b_rect.center().x;
        if let Some(a) = atlas {
            let icon_s = 20.0_f32;
            let ir = Rect::from_min_size(
                Pos2::new(b_rect.left() + 6.0, b_rect.center().y - icon_s * 0.5),
                Vec2::splat(icon_s),
            );
            painter.image(a.icon_for_modal_body(idx).id(), ir, uv, Color32::WHITE);
            text_x = ir.right() + (b_rect.right() - ir.right()) * 0.5;
        }
        painter.text(
            Pos2::new(text_x, b_rect.center().y),
            egui::Align2::CENTER_CENTER,
            *lbl,
            egui::FontId::proportional(9.5),
            if active {
                Color32::from_rgb(31, 209, 165)
            } else {
                tokens.text_primary
            },
        );
    }

    clicked_body
}

/// Interactive OmniFX Unleashed Stage A `TubeSaturator8x` card overlay:
/// Live amber nonlinear transfer S-curve (`opensynth_core::dsp::tube_saturator_transfer`),
/// `{48*os} kHz` oversampling badge, and 4 clickable topology pills (`TUBE`, `TRANS`, `TAPE`, `FOLD`).
pub fn paint_tube8x_stage(
    ui: &mut Ui,
    rect: Rect,
    drive: f32,
    bias: f32,
    topology: u8,
    oversampling: u8,
    tokens: &ThemeTokens,
) -> Option<u8> {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 8.0, Color32::from_rgb(18, 20, 26));
    painter.rect_stroke(
        rect,
        8.0,
        Stroke::new(1.2_f32, Color32::from_rgb(245, 158, 11)),
        egui::StrokeKind::Inside,
    );

    // Header + Oversampling kHz badge
    painter.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 14.0),
        egui::Align2::LEFT_CENTER,
        "TUBE SAT 8x  •  PER-VOICE NONLINEAR CORE",
        egui::FontId::proportional(11.0),
        Color32::from_rgb(245, 158, 11),
    );
    let khz = 48u32 * (oversampling.max(1) as u32);
    let badge = Rect::from_min_size(Pos2::new(rect.right() - 78.0, rect.top() + 5.0), Vec2::new(66.0, 18.0));
    painter.rect_filled(badge, 4.0, Color32::from_rgba_unmultiplied(245, 158, 11, 35));
    painter.rect_stroke(badge, 4.0, Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)), egui::StrokeKind::Inside);
    painter.text(
        badge.center(),
        egui::Align2::CENTER_CENTER,
        format!("{khz} kHz"),
        egui::FontId::monospace(9.5),
        Color32::from_rgb(251, 191, 36),
    );

    // Live nonlinear S-curve directly from core DSP
    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 12.0, rect.top() + 28.0),
        Pos2::new(rect.right() - 12.0, rect.bottom() - 48.0),
    );
    painter.rect_filled(plot, 5.0, Color32::from_rgb(12, 14, 19));
    painter.line_segment(
        [Pos2::new(plot.left(), plot.center().y), Pos2::new(plot.right(), plot.center().y)],
        Stroke::new(0.8_f32, Color32::from_rgb(40, 46, 56)),
    );
    painter.line_segment(
        [Pos2::new(plot.center().x, plot.top()), Pos2::new(plot.center().x, plot.bottom())],
        Stroke::new(0.8_f32, Color32::from_rgb(40, 46, 56)),
    );

    let steps = 72usize;
    let mut pts = Vec::with_capacity(steps);
    for i in 0..steps {
        let nx = (i as f32) / ((steps - 1) as f32);
        let x = nx * 2.0 - 1.0;
        let y = opensynth_core::dsp::tube_saturator_transfer(x, drive, bias, topology).clamp(-1.1, 1.1);
        let px = plot.left() + nx * plot.width();
        let py = plot.center().y - y * (plot.height() * 0.42);
        pts.push(Pos2::new(px, py));
    }
    painter.add(egui::Shape::line(
        pts.clone(),
        Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(245, 158, 11, 55)),
    ));
    painter.add(egui::Shape::line(
        pts,
        Stroke::new(2.0_f32, Color32::from_rgb(251, 191, 36)),
    ));

    // 4 Clickable Topology Pills
    let labels = ["TUBE", "TRANS", "TAPE", "FOLD"];
    let mut clicked_topo: Option<u8> = None;
    let btn_y = rect.bottom() - 40.0;
    let btn_h = 28.0_f32;
    let gap = 8.0_f32;
    let btn_w = (rect.width() - 24.0 - 3.0 * gap) / 4.0;
    for (idx, lbl) in labels.iter().enumerate() {
        let bx = rect.left() + 12.0 + (idx as f32) * (btn_w + gap);
        let b_rect = Rect::from_min_size(Pos2::new(bx, btn_y), Vec2::new(btn_w, btn_h));
        let active = topology as usize == idx;
        let resp = ui.interact(
            b_rect,
            ui.id().with(("tube8x_topo_btn", idx)),
            Sense::click(),
        );
        if resp.clicked() {
            clicked_topo = Some(idx as u8);
        }
        let fill = if active {
            Color32::from_rgb(245, 158, 11)
        } else if resp.hovered() {
            Color32::from_rgb(32, 36, 44)
        } else {
            Color32::from_rgb(22, 25, 32)
        };
        painter.rect_filled(b_rect, 5.0, fill);
        painter.rect_stroke(
            b_rect,
            5.0,
            Stroke::new(1.0_f32, if active { Color32::from_rgb(251, 191, 36) } else { tokens.card_border }),
            egui::StrokeKind::Inside,
        );
        painter.text(
            b_rect.center(),
            egui::Align2::CENTER_CENTER,
            *lbl,
            egui::FontId::proportional(10.0),
            if active {
                Color32::from_rgb(16, 18, 22)
            } else {
                tokens.text_primary
            },
        );
    }

    clicked_topo
}
