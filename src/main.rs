use macroquad::prelude::*;
const NUM_PARTICLE_TYPES: usize = 1;

struct vector2 {
    x: f32,
    y: f32,
}
struct Particle_Class{
    color: Color,
    size: f32,
    attraction_weights: [f32; NUM_PARTICLE_TYPES],
    repulsion_weights: [f32; NUM_PARTICLE_TYPES],
}
struct particle {
    position: vector2,
    speed: vector2,
    classID: usize,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Particle Sim".to_owned(),
        fullscreen: true,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let red_particle= Particle_Class {
        color: RED,
        size: 5.0,
        attraction_weights: [4.0; NUM_PARTICLE_TYPES],
        repulsion_weights: [150.0; NUM_PARTICLE_TYPES],
    };
    let particle_type_lookup = [red_particle];

    let mut particles = vec![];

    for _i in 0..1000 {
        particles.push(particle {
            position: vector2 {
                x: rand::gen_range(0.0, screen_width()),
                y: rand::gen_range(0.0, screen_height()),
            },
            speed: vector2 { x: 0.0, y: 0.0 },
            classID: 0,
        });
    }
    loop {
        clear_background(BLACK);

        for i in 0..particles.len() {
            let mut total_force = vector2 { x: 0.0, y: 0.0 };
            for j in 0..particles.len() {
                if i == j {
                    continue;
                }
                let particle = &particles[i];
                let other_particle = &particles[j];
                let dx = other_particle.position.x - particle.position.x;
                let dy = other_particle.position.y - particle.position.y;
                let distance_squared = (dx * dx) + (dy * dy);
                let distance_cubed = distance_squared * distance_squared.sqrt();
                if distance_squared == 0.0 {
                    continue;
                }
                if distance_squared > 10000.0 {
                    continue;
                }
                let distance = distance_squared.sqrt();
                let force_magnitude = (particle_type_lookup[particle.classID].attraction_weights[other_particle.classID] / distance_squared) - (particle_type_lookup[particle.classID].repulsion_weights[other_particle.classID] / distance_cubed);
                total_force.x += force_magnitude * dx / distance;
                total_force.y += force_magnitude * dy / distance;
            }
            let particle = &mut particles[i];
            particle.speed.x += total_force.x;
            particle.speed.y += total_force.y;

            particle.speed.x *= 0.99;
            particle.speed.y *= 0.99;
            particle.speed.x = particle.speed.x.clamp(-5.0, 5.0);
            particle.speed.y = particle.speed.y.clamp(-5.0, 5.0);
            // Update position
            particle.position.x += particle.speed.x;
            particle.position.y += particle.speed.y;

            //wrap around screen
            if particle.position.x < 0.0 {
                particle.position.x += screen_width();
            } else if particle.position.x > screen_width() {
                particle.position.x -= screen_width();
            }
            if particle.position.y < 0.0 {
                particle.position.y += screen_height();
            } else if particle.position.y > screen_height() {
                particle.position.y -= screen_height();
            }  
            draw_circle(particle.position.x, particle.position.y, particle_type_lookup[particle.classID].size, particle_type_lookup[particle.classID].color);
        }

        next_frame().await
    }
}
      