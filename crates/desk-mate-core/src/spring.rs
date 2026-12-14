#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
}

impl Spring {
    pub const fn new() -> Self {
        Self { x: 0.0, v: 0.0 }
    }

    /// Semi-implicit Euler step for a 1D damped harmonic oscillator.
    pub fn step(&mut self, dt: f32, k: f32, c: f32) {
        self.v += (-k * self.x - c * self.v) * dt;
        self.x += self.v * dt;
    }

    pub fn is_settled(&self) -> bool {
        self.x.abs() < 1e-4 && self.v.abs() < 1e-3
    }
}
