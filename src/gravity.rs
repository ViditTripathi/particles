use crate::World;

pub const GRAVITATIONAL_CONSTANT: f64 = 10E-3;

pub fn gravity(a: usize, b: usize, world: &mut World) {
    let pa = &world.particles[a];
    let pb = &world.particles[b];

    let diff = pb.pos - pa.pos;

    let r2 = diff.x*diff.x + diff.y*diff.y;
    let diff_unit = diff/r2.sqrt();
    let f = GRAVITATIONAL_CONSTANT * pa.mass * pb.mass / r2 * diff_unit;

    world.forces[a] = world.forces[a] + f;
    world.forces[b] = world.forces[b] - f;
}
