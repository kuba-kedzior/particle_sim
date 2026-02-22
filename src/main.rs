use true_rand::RngExt;
use macroquad::prelude::*;
const NUM_PARTICLE_TYPES: usize = 5;

struct Vector2 {
    x: f32,
    y: f32,
}
struct ParticleClass{
    color: Color,
    size: f32,
    attraction_weights: [f32; NUM_PARTICLE_TYPES],
    repulsion_weights: [f32; NUM_PARTICLE_TYPES],
}
struct Particle {
    position: Vector2,
    speed: Vector2,
    class_id: usize,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Particle Sim".to_owned(),
        fullscreen: true,
        window_resizable: true,
        ..Default::default()
    }
}
fn write_pixel(buffer: &mut [u8], x: usize, y: usize, color: Color, screen_width: usize) {
    let index = (y * screen_width + x) * 4;
    buffer[index] = (color.r * 255.0) as u8;
    buffer[index + 1] = (color.g * 255.0) as u8;
    buffer[index + 2] = (color.b * 255.0) as u8;
    buffer[index + 3] = (color.a * 255.0) as u8;
}
fn clear_bin_buffer(buffer: &mut [u8], color: Color, width: usize, height: usize) {
    for y in 0..height {
        for x in 0..width {
            write_pixel(buffer, x, y, color, width);
        }
    }
}

//draw circle function with aliasing
fn draw_circle(buffer: &mut [u8], x: f32, y: f32, radius: f32, color: Color, width: usize) {
    let x_start = (x - radius).floor().max(0.0) as isize;
    let x_end = (x + radius).ceil().min(width as f32 - 1.0) as isize;
    let y_start = (y - radius).floor().max(0.0) as isize;
    let y_end = (y + radius).ceil().min(screen_height()-1.0) as isize;

    for j in y_start..=y_end {
        for i in x_start..=x_end {
            let dx = i as f32 + 0.5 - x;
            let dy = j as f32 + 0.5 - y;
            if dx * dx + dy * dy <= radius * radius {
                write_pixel(buffer, i as usize, j as usize, color, width);
            }
        }
    }
}
#[macroquad::main(window_conf)]
async fn main() {
    let mut particle_type_lookup =vec![];
    let colors = [RED, BLUE, GREEN, YELLOW, MAGENTA];
    let mut rng = true_rand::rng();
    for i in 0..NUM_PARTICLE_TYPES {
        particle_type_lookup.push(ParticleClass {
            color: colors[i],
            size: 2.0,
            attraction_weights: [0.4; NUM_PARTICLE_TYPES],
            repulsion_weights: [5.0; NUM_PARTICLE_TYPES],
        });
    }
    for i in 0..NUM_PARTICLE_TYPES {
        for j in 0..NUM_PARTICLE_TYPES {
            if i != j {
                println!("{}", rng.random_range(-0.4..=0.4));
                particle_type_lookup[i].attraction_weights[j] = rng.random_range(-0.4..=0.4);
            }
        }
    }

    let mut particles = vec![];

    for _i in 0..2000 {
        particles.push(Particle {
            position: Vector2 {
                x: rng.random_range(0.0..screen_width()),
                y: rng.random_range(0.0..screen_height()),
            },
            speed: Vector2 { x: 0.0, y: 0.0 },
            class_id: rng.random_range(0..NUM_PARTICLE_TYPES),
        });
    }
    let mut buffer: Vec<u8> = vec![0u8; 4 * screen_width() as usize * screen_height() as usize];
    loop {
        let screen_width = screen_width();
        let screen_height = screen_height();
        clear_bin_buffer(&mut buffer, BLACK,screen_width as usize, screen_height as usize);
        for i in 0..particles.len() {
            let mut total_force = Vector2 { x: 0.0, y: 0.0 };
            for j in 0..particles.len() {
                
                if i == j {
                    continue;
                }
                let particle = &particles[i];
                let other_particle = &particles[j];

                let mut dx = (other_particle.position.x) - particle.position.x;
                let mut dy = (other_particle.position.y) - particle.position.y;
                if dx > screen_width / 2.0 {
                    dx -= screen_width;
                } else if dx < -screen_width / 2.0 {
                    dx += screen_width;
                }
                if dy > screen_height / 2.0 {
                    dy -= screen_height;
                } else if dy < -screen_height / 2.0 {
                    dy += screen_height;
                }
                let distance_squared = (dx * dx) + (dy * dy);
                let distance_cubed = distance_squared * distance_squared.sqrt();
                if distance_squared == 0.0 {
                    continue;
                }
                // if distance_squared > 10000.0 {
                //     continue;
                // }
                let distance = distance_squared.sqrt();
                let force_magnitude = (particle_type_lookup[particle.class_id].attraction_weights[other_particle.class_id] / distance_squared) - (particle_type_lookup[particle.class_id].repulsion_weights[other_particle.class_id] / distance_cubed);
                total_force.x += force_magnitude * dx / distance;
                total_force.y += force_magnitude * dy / distance;
            }
            let particle = &mut particles[i];
            particle.speed.x += total_force.x;
            particle.speed.y += total_force.y;

            particle.speed.x *= 0.99;
            particle.speed.y *= 0.99;
            particle.speed.x = particle.speed.x.clamp(-2.0, 2.0);
            particle.speed.y = particle.speed.y.clamp(-2.0, 2.0);
            // Update position
            particle.position.x += particle.speed.x;
            particle.position.y += particle.speed.y;

            //wrap around screen
            if particle.position.x < 0.0 {
                particle.position.x += screen_width;
            } else if particle.position.x > screen_width {
                particle.position.x -= screen_width;
            }
            if particle.position.y < 0.0 {
                particle.position.y += screen_height;
            } else if particle.position.y > screen_height{
                particle.position.y -= screen_height;
            }  
            draw_circle(&mut buffer, particle.position.x, particle.position.y, particle_type_lookup[particle.class_id].size, particle_type_lookup[particle.class_id].color, screen_width as usize);
        }
        let texture = Texture2D::from_rgba8(screen_width as u16, screen_height as u16, &buffer);
        draw_texture(&texture, 0.0, 0.0, WHITE);
        next_frame().await
    }
}
      