use horizon_mod_sdk::{Mod, Registration, game, render};

/// quanto tempo cada grao dura, em segundos
const VIDA: f32 = 0.6;

struct Grain {
    pos: [f64; 3],
    speed: [f64; 3],
    age: f32,
}

struct Dust {
    grains: Vec<Grain>,
    seed: u32,
}

impl Dust {
    /// numero sorteado entre -1 e 1
    fn random(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed % 2001) as f64 / 1000.0 - 1.0
    }
}

impl Mod for Dust {
    fn init() -> Result<(Self, Registration), String> {
        let m = Dust { grains: Vec::new(), seed: 12345 };
        Ok((m, Registration::new().on_tick().on_frame()))
    }

    fn tick(&mut self, _tick: u64) {
        let Some(s) = game::status() else { return };
        let Some(p) = game::get_player() else { return };
        if !(s.sprinting && s.on_ground) || s.in_water {
            return;
        }
        for _ in 0..2 {
            let pos = [p.x + self.random() * 0.35, p.y + 0.05, p.z + self.random() * 0.35];
            let speed = [self.random() * 0.4, 0.35 + self.random() * 0.2, self.random() * 0.4];
            self.grains.push(Grain { pos, speed, age: 0.0 });
        }
    }

    fn frame(&mut self, seconds: f32) {
        if self.grains.is_empty() {
            return;
        }
        for g in &mut self.grains {
            g.age += seconds;
            for i in 0..3 {
                g.pos[i] += g.speed[i] * seconds as f64;
            }
        }
        self.grains.retain(|g| g.age < VIDA);
        let shapes: Vec<_> = self
            .grains
            .iter()
            .map(|g| {
                let k = g.age / VIDA;
                let [x, y, z] = g.pos;
                let alpha = ((1.0 - k) * 220.0) as u32;
                render::WorldShape::Point(render::WorldPoint {
                    at: render::WorldPos { x, y, z },
                    color: (alpha << 24) | 0xC8B89A,
                    size: 10.0 + 12.0 * k,
                })
            })
            .collect();
        render::set_world_shapes(&shapes, &[]);
    }
}

horizon_mod_sdk::export_mod!(Dust);
