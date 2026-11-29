//! The plain bob of the first-person arms and view: the movement clips' own bob played
//! by code wherever the clips leave the arms still (issue #4940: with a crippled leg the
//! first-person weapon freezes; issue #4682's rifle and fists case).
//!
//! - **Before**: the arms rig (`characters\_1stperson`) bobs only where its movement
//!   clips move `Bip01 Translate` (the arms carrier node) and `Camera1st` (the view
//!   node) themselves. The unhurt `locomotion\1hp*`/`1hm*` clips carry that bob; the
//!   crippled leg's `locomotion\hurt\1hp*_hurt.kf`/`1hm*_hurt.kf` move only the root, and
//!   the unarmed `locomotion\mt*` fallbacks do too, so limping, unarmed or with a
//!   two-handed weapon the weapon sat still [observed: `fnvtool nif decode` of
//!   `meshes\characters\_1stperson\locomotion\hurt\1hpforward_hurt.kf` (root and a
//!   keyless `Bip01 NonAccum` only) and the folder's clips, `Fallout - Meshes.bsa`,
//!   2026-11-28].
//! - **The plain bob** [hypothesis: the original bobs everything by code, from the
//!   observer checks of its frames; the constants below are `[observed]` or `[design]`]:
//!   with Weapon Inertia off (its sway is the arms' motion then, and the two never
//!   stack), whenever an active movement clip leaves `Bip01 Translate` still, this plays
//!   the authored bob's curve at the movement clips' own phase: a dip at each footfall
//!   (twice a cycle) and one sideways swing a cycle, on the arms node and, its dip in
//!   antiphase, on the camera node. So the hand rides up against the view at the
//!   footfalls and their vertical ranges add up [observed: the unhurt walk's traced
//!   0.40-unit vertical range of the hand against the camera = the arms' 0.19 + the
//!   camera's 0.22]. Family-wide: limping or not, a pistol, melee, fists or a holstered
//!   arm bob; clips that bob the arms themselves (the unhurt `1hp`/`1hm` ones) keep this
//!   out, their own curve showing instead.
//! - **Amplitudes** [observed: `fnvtool nif decode` of the `locomotion` movement clips,
//!   `Fallout - Meshes.bsa`, 2026-11-28; the ranges of the decoded curves]: the walk's
//!   figures up to a walk's pace and the run's at a run's, between by the speed share
//!   ([`WALK_SPEED`] to [`FULL_SPEED`], [`head_bob.rs`]'s), and the side-steps' own
//!   figures while the movement is sideways. No weapon-weight scaling
//!   [design: unobserved]. Full size down the sights [design: unobserved in the
//!   original; the clips' own bob shows through the aim clips the same size]. None in
//!   the air or sneaking, and it fades in and out on [`FADE_SECONDS`]; switched off and
//!   faded the pose is exactly nothing, the clips' alone.
//!
//! The pose is a translation of `Bip01 Translate` and `Camera1st` in the space the clips
//! pose those nodes in (x across the view, y ahead, z up): the nodes' own tracks move
//! them the same way [observed: `mtforward_hurt.kf`'s authored `Bip01 Translate` bob
//! keys, x ±0.43 across and a 0.18 vertical ride on the root motion].

use bevy::math::{Vec2, Vec3};

/// The ground speed (units per second) of a walk: at it and below (any walk, the crippled
/// walk's 74, a sidestep walk) the walk's and the side-steps' figures show in full
/// [observed: actors.md §8.1's 85.3 units/s walk root motion].
const WALK_SPEED: f32 = 85.0;
/// The ground speed (units per second) at which the run's figures show in full: about a
/// run [design: `head_bob.rs`'s FULL_SPEED; the share between the walk's and the run's
/// figures grows with the speed from [`WALK_SPEED`] to this].
const FULL_SPEED: f32 = 300.0;
/// Seconds the bob takes to fade in and out (Weapon Inertia's switch, the stance, the
/// air) [design: `view_sway.rs`'s fade].
const FADE_SECONDS: f32 = 0.15;
/// The arms' sideways swing over a cycle (units, the high above the low): walking,
/// running and side-stepping [observed: `Bip01 Translate`'s decoded ranges, 0.88–0.90,
/// 0.58–0.74 and 0.30; the walk figure is the range's middle]. The run figure is the
/// range's low end [design: measured on the traces of 2026-11-29,
/// `first-person-limp-bob-unhurt.csv` against `first-person-limp-bob.csv`: the unhurt
/// run clip traces 0.580 side at the hand against the mid 0.66's 0.20 over it].
const ARMS_SIDE_WALK: f32 = 0.89;
const ARMS_SIDE_RUN: f32 = 0.58;
const ARMS_SIDE_STRAFE: f32 = 0.30;
/// The arms' dip at each footfall over a cycle (units down from the rest; never above
/// it): walking, running and side-stepping [observed: `Bip01 Translate`'s decoded
/// vertical ranges, 0.19, 0.35–0.61 and 0; the walk figure is the range's own]. The run
/// figure is the range's low end [design: measured on the traces of 2026-11-29: the
/// unhurt run's vertical at the hand, 0.796, is the low ends' sum (0.35 + 0.45), not the
/// mids' (0.48 + 0.52)].
const ARMS_DOWN_WALK: f32 = 0.19;
const ARMS_DOWN_RUN: f32 = 0.35;
const ARMS_DOWN_STRAFE: f32 = 0.0;
/// The view's (`Camera1st`) dip, in antiphase with the arms' (its rise at the footfalls),
/// over a cycle (units) [observed: `Camera1st`'s decoded vertical ranges, 0.22 walking
/// and 0.45–0.58 running]; the run figure is the range's low end [design: measured on the
/// traces of 2026-11-29, with `ARMS_DOWN_RUN`'s].
const VIEW_DOWN_WALK: f32 = 0.22;
const VIEW_DOWN_RUN: f32 = 0.45;
const VIEW_DOWN_STRAFE: f32 = 0.0;
/// The view's sideways swing over a cycle (units), side-stepping [observed: `Camera1st`'s
/// decoded range of 0.22–0.23 sideways; taken as the sidesteps' figure [hypothesis: the
/// reading of the decoded list], and in phase with the arms' swing [hypothesis: the two
/// ride the same sway, the arms a little wider; unobserved], so the hand's side range
/// against the camera is the difference].
const VIEW_SIDE_STRAFE: f32 = 0.225;

/// What one frame's plain bob depends on.
#[derive(Debug, Clone, Copy)]
pub struct PlainBobInput {
    pub dt: f32,
    /// Ground speed, units per second.
    pub speed: f32,
    /// The movement clip's phase in its cycle, 0..1.
    pub phase: f32,
    /// How much of the movement is sideways (0–1): the side-steps' own figures show then.
    pub strafe: f32,
    pub airborne: bool,
    pub sneaking: bool,
    /// The plain bob may run this frame: nothing else drives the arms or the view
    /// (Weapon Inertia off, no idle or Pip-Boy over the rig, standing, the movement
    /// clips leaving `Bip01 Translate` still).
    pub on: bool,
}

/// The plain bob's pose this frame: where to move the arms carrier (`Bip01 Translate`)
/// and the view node (`Camera1st`), in the space the clips pose them in (x across the
/// view, y ahead, z up).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlainBobPose {
    pub arms: Vec3,
    pub view: Vec3,
}

impl PlainBobPose {
    pub const NONE: PlainBobPose = PlainBobPose { arms: Vec3::ZERO, view: Vec3::ZERO };
}

/// The bob's state across frames.
#[derive(Debug, Clone, Default)]
pub struct PlainBob {
    /// How much of the bob shows (follows `on`, the air and the stance on [`FADE_SECONDS`]).
    gain: f32,
    /// The movement clip's phase last frame, to count its wraps (two dips a cycle).
    last_phase: Option<f32>,
    /// For the exit summary: seconds and ground speed while the bob showed, the dips
    /// counted, and the arms' range against the camera (units).
    active: f32,
    pace: f32,
    dips: f32,
    net: Option<(Vec2, Vec2)>,
    /// The pose applied last frame ([`PlainBobPose::NONE`] while it shows nothing).
    pub last: PlainBobPose,
}

impl PlainBob {
    /// The arms' and the view's offsets this frame.
    pub fn first_person(&mut self, i: PlainBobInput) -> PlainBobPose {
        let dt = i.dt.max(0.0);
        let follow = |t: f32| if dt <= 0.0 { 0.0 } else { 1.0 - (-dt / t).exp() };
        // No bob in the air or sneaking; it fades in and out with the gate alike.
        let want = i.on && !i.airborne && !i.sneaking;
        self.gain += (f32::from(u8::from(want)) - self.gain) * follow(FADE_SECONDS);
        // Switched off, the fade ends at nothing, not a hair over it: the arms and the
        // view are then exactly as the clips put them.
        if !want && self.gain < crate::view_sway::GAIN_FLOOR {
            self.gain = 0.0;
        }
        // The walk's figures up to a walk's pace and the run's at a run's, between by the
        // speed share; while the movement is sideways, the side-steps' own.
        let running = ((i.speed - WALK_SPEED) / (FULL_SPEED - WALK_SPEED)).clamp(0.0, 1.0);
        let across = i.strafe.clamp(0.0, 1.0);
        let mix = |walk: f32, run: f32, side: f32| {
            let ahead = walk + (run - walk) * running;
            ahead + (side - ahead) * across
        };
        let (arms_side, arms_down) = (mix(ARMS_SIDE_WALK, ARMS_SIDE_RUN, ARMS_SIDE_STRAFE), mix(ARMS_DOWN_WALK, ARMS_DOWN_RUN, ARMS_DOWN_STRAFE));
        let (view_side, view_down) = (mix(0.0, 0.0, VIEW_SIDE_STRAFE), mix(VIEW_DOWN_WALK, VIEW_DOWN_RUN, VIEW_DOWN_STRAFE));
        // One sideways swing a cycle and a dip at each footfall (twice a cycle), never
        // above the rest (the `head_bob.rs` curve); the view's dip is in antiphase,
        // rising at the footfalls.
        let a = std::f32::consts::TAU * (i.phase - crate::view_sway::FOOTFALL_PHASE);
        let swing = a.sin();
        let dip = 1.0 + (2.0 * a).cos();
        let (arms, view) = (
            Vec3::new(0.5 * arms_side * swing, 0.0, -0.5 * arms_down * dip) * self.gain,
            Vec3::new(0.5 * view_side * swing, 0.0, 0.5 * view_down * dip) * self.gain,
        );
        // While it shows (for the exit summary): two dips per movement cycle and the
        // arms' range against the camera.
        if self.gain > crate::view_sway::GAIN_FLOOR {
            self.active += dt;
            self.pace += i.speed * dt;
            if self.last_phase.is_some_and(|p| i.phase < p) {
                self.dips += 2.0;
            }
            let net = Vec2::new(arms.x - view.x, arms.z - view.z);
            self.net = Some(match self.net {
                Some((lo, hi)) => (lo.min(net), hi.max(net)),
                None => (net, net),
            });
        }
        self.last_phase = Some(i.phase);
        self.last = PlainBobPose { arms, view };
        self.last
    }

    /// The exit summary (smoke tests read it): `off` while it never ran.
    pub fn summary(&self) -> String {
        let Some((lo, hi)) = self.net else {
            return "off".to_string();
        };
        let net = hi - lo;
        let active = self.active.max(1e-3);
        format!(
            "on, {:.1} dips a second at {:.0} u/s, arms {:.2} side and {:.2} vertical against the camera",
            self.dips / active,
            self.pace / active,
            net.x,
            net.y
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn input(speed: f32, phase: f32) -> PlainBobInput {
        PlainBobInput { dt: DT, speed, phase, strafe: 0.0, airborne: false, sneaking: false, on: true }
    }

    #[test]
    fn it_dips_at_each_footfall_and_swings_once_with_the_view_against_it() {
        // At a walk's pace the walk's figures show in full and at a run's the run's
        // (the gait mapping: `WALK_SPEED` to `FULL_SPEED`).
        for (speed, side, down, view_down) in [
            (WALK_SPEED, ARMS_SIDE_WALK, ARMS_DOWN_WALK, VIEW_DOWN_WALK),
            (WALK_SPEED - 11.0, ARMS_SIDE_WALK, ARMS_DOWN_WALK, VIEW_DOWN_WALK), // the crippled walk
            (FULL_SPEED, ARMS_SIDE_RUN, ARMS_DOWN_RUN, VIEW_DOWN_RUN),
        ] {
            let mut b = PlainBob::default();
            let poses: Vec<PlainBobPose> = (0..240).map(|f| b.first_person(input(speed, (f as f32 * DT / 0.8).fract()))).collect();
            let late = &poses[120..];
            let range = |g: fn(&PlainBobPose) -> f32| {
                let xs: Vec<f32> = late.iter().map(g).collect();
                xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min)
            };
            assert!((range(|p| p.arms.x) - side).abs() < 5e-3, "at {speed} u/s the arms swing their range once a cycle");
            assert!((range(|p| p.arms.z) - down).abs() < 5e-3, "at {speed} u/s the arms dip their range twice a cycle");
            // The dips are in antiphase: the hand's vertical range against the view is
            // the sum of the two (the unhurt trace's 0.40 = 0.19 + 0.22 at a walk).
            assert!((range(|p| p.arms.z - p.view.z) - (down + view_down)).abs() < 5e-3, "at {speed} u/s against the camera: the ranges add up");
            // Lowest at the footfalls, the view highest there.
            let mut at = |phase: f32| b.first_person(input(speed, phase));
            let footfall = at(crate::view_sway::FOOTFALL_PHASE);
            let between = at(crate::view_sway::FOOTFALL_PHASE + 0.25);
            assert!(footfall.arms.z < between.arms.z && footfall.view.z > between.view.z, "the footfall dips the arms and raises the view");
        }
    }

    #[test]
    fn switched_off_it_fades_to_exactly_nothing() {
        let mut b = PlainBob::default();
        for f in 0..120 {
            b.first_person(input(WALK_SPEED, (f as f32 * DT / 0.8).fract()));
        }
        let mut exact_from = None;
        for f in 0..120 {
            let p = b.first_person(PlainBobInput { on: false, ..input(WALK_SPEED, (f as f32 * DT / 0.8).fract()) });
            match (p == PlainBobPose::NONE, exact_from) {
                (true, None) => exact_from = Some(f),
                (false, Some(from)) => panic!("exactly nothing from frame {from}, not at {f}: {p:?}"),
                _ => {}
            }
        }
        assert!(exact_from.is_some_and(|f| f < 120), "it ends at nothing");
    }

    #[test]
    fn the_air_and_sneaking_take_it_away() {
        let show = |airborne: bool, sneaking: bool| {
            let mut b = PlainBob::default();
            (0..120).fold(0.0f32, |m, f| {
                let phase = (f as f32 * DT / 0.8).fract();
                m.max(b.first_person(PlainBobInput { airborne, sneaking, ..input(WALK_SPEED, phase) }).arms.length())
            })
        };
        assert!(show(false, false) > 0.3, "walking bobs: {}", show(false, false));
        assert_eq!(show(true, false), 0.0, "in the air: nothing");
        assert_eq!(show(false, true), 0.0, "sneaking: nothing");
    }
}
