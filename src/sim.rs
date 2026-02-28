mod utils;

use macroquad::{input::KeyCode::L, prelude::*};
use utils::{Particle, Vector2};
use rayon::prelude::*;
use std::cmp::min;
use true_rand::RngExt;

const NUM_PARTICLE_TYPES: usize = 10;
const NUM_PARTICLES: usize = 5000;

pub struct ParticleSystem {
    pub particle_colors: [Color; NUM_PARTICLE_TYPES],
    pub particles_buffer: [Particle; NUM_PARTICLES],
    pub particles: [Particle; NUM_PARTICLES],
    pub attraction_weights: [f32; NUM_PARTICLE_TYPES * NUM_PARTICLE_TYPES],
}
impl ParticleSystem {
    pub fn new() -> Self {
        let mut rng = true_rand::rng();

        let colors = [RED, BLUE, GREEN, YELLOW, MAGENTA, SKYBLUE, ORANGE, PINK, PURPLE, BROWN];
        let mut particle_colors = [RED; NUM_PARTICLE_TYPES];
        particle_colors[..min(NUM_PARTICLE_TYPES,colors.len())].copy_from_slice(&colors[..min(NUM_PARTICLE_TYPES,colors.len())]);

        let particles_buffer = [Particle {
            position: Vector2 { x: 0.0, y: 0.0 },
            speed: Vector2 { x: 0.0, y: 0.0 },
            class_idx: 0,
        }; NUM_PARTICLES];

        let mut particles = [Particle {
            position: Vector2 { x: 0.0, y: 0.0},
            speed: Vector2 { x: 0.0, y: 0.0 },
            class_idx: 0,
        }; NUM_PARTICLES];
        particles.iter_mut().for_each(|par| {
            par.position = Vector2 { x: rng.random_range(0.0..screen_width()), y: rng.random_range(0.0..screen_height())};
            par.class_idx = rng.random_range(0..NUM_PARTICLE_TYPES);
        });

        let mut attraction_weights = [0.0; NUM_PARTICLE_TYPES * NUM_PARTICLE_TYPES];

        attraction_weights.iter_mut().for_each(|w| {
            *w = rng.random_range(-1.0..1.0);
        });
        for i in 0..NUM_PARTICLE_TYPES {
            for j in 0..NUM_PARTICLE_TYPES {
                let formatted = format!("{}", attraction_weights[i * NUM_PARTICLE_TYPES + j]);
                print!("{} ", &formatted[0..5]); 
            }
            print!("\n");
        }

        Self {
            particle_colors,
            particles_buffer,
            particles,
            attraction_weights,
        }
    }

    pub fn update(&mut self) {
        self.particles_buffer = self.particles;
        let screen = Vector2 { x: screen_width(), y: screen_height() };
        self.particles.par_iter_mut()
           .for_each(|par| {
            self.particles_buffer.iter().for_each(|other_par| {
                let difference = par.distance_to(other_par, screen);
                let distance_squared = difference.x * difference.x + difference.y * difference.y;
                let distance = distance_squared.sqrt();
                let distance_cubed = distance_squared * distance;
                let push = 1.0 / distance_cubed;
                let mut pull = 0.0;
                if (2000.0..=6400.0).contains(&distance_squared) {
                    pull = self.attraction_weights[par.class_idx * NUM_PARTICLE_TYPES + other_par.class_idx] / distance;
                }
                let force_magnitude = pull - push;
                par.speed.x += force_magnitude * difference.x / distance;
                par.speed.y += force_magnitude * difference.y / distance;
            });
            par.update(screen);
        });
    }

}