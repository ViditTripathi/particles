use crate::{Particle, World, gravity, vec2};
use std::f64::consts::PI;
use rand;

const M: f64 = 1E6;

pub fn get_spiral(n: usize) -> World {
    let mut particles = Vec::with_capacity(n);

    particles.push(Particle {
        id: 0,
        pos: vec2::Vec2 { x: 0.0, y: 0.0},
        vel: vec2::Vec2 { x: 0.0, y: 0.0},
        mass: M,
    });

    for idx in 1..n {
        let r = rand::random::<f64>().sqrt()/3.0;
        let theta = rand::random::<f64>()*2.0*PI;

        let pos_xy = vec2::Vec2 { x: r * theta.cos(), y: r * theta.sin() };

        let vel_mag = (gravity::GRAVITATIONAL_CONSTANT * M / r).sqrt();
        let vel_xy = vec2::Vec2{x: -vel_mag * pos_xy.y / r, y: vel_mag * pos_xy.x / r};
        
        particles.push(Particle {
            id: idx as u32,
            pos: pos_xy,
            vel: vel_xy,
            mass: 1.0,
        });
    }

    let forces = vec![vec2::Vec2 { x: 0.0, y: 0.0 }; n];
    World { particles, forces }
}
