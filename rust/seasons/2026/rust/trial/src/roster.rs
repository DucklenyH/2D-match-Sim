use sim_core::Random;

/// Fixed hardware. Ranges and reasons are in DESIGN-2026.md.
#[derive(Clone, Debug)]
pub struct Robot {
    pub name: &'static str,
    /// Too tall for the 22.25 in trench.
    pub tall: bool,
    pub speed: f64,
    pub accel: f64,
    pub hopper: usize,
    pub intake: f64,
    pub shoot: f64,
    pub hit: f64,
    /// Aims while driving.
    pub turret: bool,
    /// Seconds to reach L1, L2, L3. Zero means it cannot.
    pub climb_time: [f64; 3],
    pub climb_ok: f64,
}
#[allow(clippy::too_many_arguments)]
const fn bot(
    name: &'static str,
    tall: bool,
    speed: f64,
    accel: f64,
    hopper: usize,
    intake: f64,
    shoot: f64,
    hit: f64,
    turret: bool,
    climb_time: [f64; 3],
    climb_ok: f64,
) -> Robot {
    Robot { name, tall, speed, accel, hopper, intake, shoot, hit, turret, climb_time, climb_ok }
}
pub fn roster() -> Vec<Robot> {
    vec![
        bot("elite big hopper", true, 4.2, 5.5, 50, 12., 10., 0.90, false, [3., 6., 0.], 0.92),
        bot("elite trench runner", false, 4.6, 6.5, 36, 12., 10., 0.90, true, [3., 0., 0.], 0.92),
        bot("elite fast shooter", true, 4.3, 6.0, 42, 11., 14., 0.92, true, [3., 0., 0.], 0.90),
        bot("elite all-round", true, 4.2, 5.8, 38, 11., 10., 0.88, false, [3., 6., 10.], 0.92),
        bot("strong, weak aim", true, 4.2, 5.5, 40, 11., 9., 0.78, false, [3., 6., 0.], 0.9),
        bot("strong, slow intake", false, 4.2, 5.5, 32, 7., 10., 0.88, true, [3., 0., 11.], 0.9),
        bot("mid shooter", true, 3.8, 4.8, 26, 7., 7., 0.80, false, [3.5, 0., 0.], 0.85),
        bot("mid collector", false, 4.0, 5.0, 30, 8., 6., 0.70, false, [0., 0., 0.], 0.),
        bot("mid climber", true, 3.6, 4.5, 22, 6., 5., 0.76, false, [3., 7., 12.], 0.88),
        bot("mid heavy defender", true, 4.2, 5.2, 24, 6., 6., 0.72, false, [3.5, 0., 0.], 0.85),
    ]
}
/// Six different robots, each alliance with two of the first six and one mid robot. Depends on the seed alone.
pub fn trios(seed: u32) -> [usize; 6] {
    let mut rng = Random(seed ^ 0x51ab_77e1);
    let mut strong: Vec<usize> = (0..6).collect();
    let mut mid: Vec<usize> = (6..10).collect();
    let mut take = |v: &mut Vec<usize>| {
        let i = rng.index(v.len());
        v.swap_remove(i)
    };
    let mut out = [0; 6];
    for side in 0..2 {
        out[side * 3] = take(&mut strong);
        out[side * 3 + 1] = take(&mut strong);
        out[side * 3 + 2] = take(&mut mid);
    }
    out
}
