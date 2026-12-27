use tiny_skia::Point;

pub const N: usize = 10; // 0 = nail, N-2 = knot, N-1 = charm centre of mass
pub const DT: f32 = 1.0 / 120.0;

pub struct Rope {
    pub p: [Point; N],
    old: [Point; N],
    len: [f32; N - 1],
    pub angle: f32,
    spin: f32,
    calm: u32,
    pub asleep: bool,
}

impl Rope {
    pub fn new(ax: f32, rope: f32, half: f32) -> Self {
        let mut len = [rope / (N - 2) as f32; N - 1];
        len[N - 2] = half;
        let mut y = 0.0;
        let p: [Point; N] = std::array::from_fn(|i| {
            if i > 0 { y += len[i - 1]; }
            Point::from_xy(ax, y)
        });
        let mut r = Self { p, old: p, len, angle: 0.0, spin: 0.0, calm: 0, asleep: false };
        r.impulse(3.0, 0.0); // small hello swing
        r
    }

    pub fn wake(&mut self) { self.asleep = false; self.calm = 0; }

    /// Velocity in logical px per physics step.
    pub fn impulse(&mut self, vx: f32, vy: f32) {
        self.wake();
        for i in 1..N {
            let k = i as f32 / (N - 1) as f32;
            self.old[i].x -= (vx * k).clamp(-9.0, 9.0);
            self.old[i].y -= (vy * k).clamp(-9.0, 9.0);
        }
    }

    pub fn step(&mut self, drag: Option<Point>) {
        let ax = self.p[0].x;
        let mut speed = 0.0f32;
        for i in 1..N {
            let c = self.p[i];
            let (vx, vy) = ((c.x - self.old[i].x) * 0.994, (c.y - self.old[i].y) * 0.994);
            self.old[i] = c;
            self.p[i] = Point::from_xy(c.x + vx, c.y + vy + 1600.0 * DT * DT);
            speed = speed.max(vx.abs() + vy.abs());
        }
        for _ in 0..30 {
            if let Some(d) = drag { self.p[N - 1] = d; }
            for i in 0..N - 1 {
                let (a, b) = (self.p[i], self.p[i + 1]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let d = (dx * dx + dy * dy).sqrt().max(0.001);
                // inverse masses: nail fixed, charm heavy, dragged point pinned
                let wa = if i == 0 { 0.0 } else { 1.0 };
                let wb = if i + 1 == N - 1 { if drag.is_some() { 0.0 } else { 0.25 } } else { 1.0 };
                if wa + wb == 0.0 { continue; }
                let k = (d - self.len[i]) / d / (wa + wb);
                self.p[i] = Point::from_xy(a.x + dx * k * wa, a.y + dy * k * wa);
                self.p[i + 1] = Point::from_xy(b.x - dx * k * wb, b.y - dy * k * wb);
            }
        }
        // keep the charm inside the window
        let last = &mut self.p[N - 1];
        last.x = last.x.clamp(ax - 135.0, ax + 135.0);
        last.y = last.y.max(30.0);
        // rotational inertia: tilt chases the last segment on a damped spring
        let (a, b) = (self.p[N - 2], self.p[N - 1]);
        let target = -(b.x - a.x).atan2(b.y - a.y);
        let diff = (target - self.angle).sin().atan2((target - self.angle).cos());
        self.spin += (diff * 180.0 - self.spin * 9.0) * DT;
        self.angle += self.spin * DT;

        let still = drag.is_none() && speed < 0.03 && (b.x - ax).abs() < 1.0 && self.spin.abs() < 0.05;
        self.calm = if still { self.calm + 1 } else { 0 };
        if self.calm > 60 { self.asleep = true; self.old = self.p; }
    }
}
