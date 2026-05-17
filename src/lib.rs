use macroquad::prelude::*;

pub mod gravity;
pub mod worlds;
pub mod vec2;

const DT: f64 = 10E-7;

#[derive(Clone, Copy)]
pub struct Particle {
    pub id: u32,
    pub pos: vec2::Vec2,
    pub vel: vec2::Vec2,
    pub mass: f64,
}

pub struct World {
    pub particles: Vec<Particle>,
    pub forces: Vec<vec2::Vec2>,
}


pub fn step(world: &mut World) {
    let n = world.particles.len();

    for i in 0..n {
        world.forces[i] = vec2::Vec2 { x: 0.0, y: 0.0 };
    }

    // calculate forces
    for i in 0..n {
        for j in (i + 1)..n {
            gravity::gravity(i, j, world);
        }
    }

    // Complete half-step velocity update with acceleration
    for i in 0..n {
        world.particles[i].vel = world.particles[i].vel + DT*world.forces[i]/world.particles[i].mass;
    }

    // Position update
    for i in 0..n {
        world.particles[i].pos =  world.particles[i].pos + DT*world.particles[i].vel;
    }

    // recalculate forces
    for i in 0..n {
        for j in (i + 1)..n {
            gravity::gravity(i, j, world);
        }
    }

    // Complete half-step velocity update with NEW acceleration
    for i in 0..n {
        world.particles[i].vel = world.particles[i].vel + DT*world.forces[i]/world.particles[i].mass;
    }

}