use std::collections::VecDeque;

use true_rand::RngExt;
use macroquad::prelude::*;
const NUM_PARTICLE_TYPES: usize = 3;

struct Vector2 {
    x: f32,
    y: f32,
}
impl Vector2 {
    fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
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
fn reverse_lerp(a: f32, b: f32, t: &f32) -> f32 {
    if a == b {
        return 0.0;
    }
    (t - a) / (b - a)
}
#[macroquad::main(window_conf)]
async fn main() {
    let mut particle_type_lookup =vec![];
    let colors = [RED, BLUE, GREEN, YELLOW, MAGENTA];
    let mut rng = true_rand::rng();
    for i in 0..NUM_PARTICLE_TYPES {
        particle_type_lookup.push(ParticleClass {
            color: colors[i],
            size: 5.0,
            attraction_weights: [1.0; NUM_PARTICLE_TYPES],
            repulsion_weights: [60.0; NUM_PARTICLE_TYPES],
        });
    }
    let mut sum = 0.5;//non zero value to enter loop
    while sum > 0.04{
        sum = 0.0;
        let i = rng.random_range(0..NUM_PARTICLE_TYPES);
        let j = rng.random_range(0..NUM_PARTICLE_TYPES);
        if i!= j &&
            (particle_type_lookup[i].attraction_weights[j] > 0.04 || 
            particle_type_lookup[i].attraction_weights[j] < -0.04 
            || rng.random_bool(0.1)){
                // try to keep weights at zero close to zero, but allow some randomness
                particle_type_lookup[i].attraction_weights[j] -= 0.1;
                particle_type_lookup[j].attraction_weights[i] += 0.05;
            
        }
        let i = rng.random_range(0..NUM_PARTICLE_TYPES);
        let j = rng.random_range(0..NUM_PARTICLE_TYPES);
        let k = rng.random_range(0..NUM_PARTICLE_TYPES);
        if i!= j &&
            particle_type_lookup[i].attraction_weights[j] > 0.04 && particle_type_lookup[i].attraction_weights[k] < -0.04{

            particle_type_lookup[i].attraction_weights[j] += 0.1;
            particle_type_lookup[i].attraction_weights[k] -= 0.1;
        }
        let i = rng.random_range(0..NUM_PARTICLE_TYPES);
        let j = rng.random_range(0..NUM_PARTICLE_TYPES);
        let k = rng.random_range(0..NUM_PARTICLE_TYPES);
        if i!= j &&
            particle_type_lookup[i].attraction_weights[j] > 0.04 && particle_type_lookup[k].attraction_weights[j] < -0.04{

            particle_type_lookup[i].attraction_weights[j] += 0.1;
            particle_type_lookup[k].attraction_weights[j] -= 0.1;
        }
        for i in 0..NUM_PARTICLE_TYPES {
            for j in 0..NUM_PARTICLE_TYPES {
                if i != j{
                    sum += particle_type_lookup[i].attraction_weights[j];
                }
            }
        }
    }
    println!("Attraction Weights:");
    // print attraction weights
    for i in 0..NUM_PARTICLE_TYPES {
        print!("Particle Type {}: ", i);
        for j in 0..NUM_PARTICLE_TYPES {
            // print!(" {}", particle_type_lookup[i].attraction_weights[j]);
            let rounded_float = (particle_type_lookup[i].attraction_weights[j] * 1024.0).round() / 1024.0;
            particle_type_lookup[i].attraction_weights[j] = rounded_float;
            print!(" {:<6.2}", particle_type_lookup[i].attraction_weights[j]);
        }
        println!();
    }
    let mut particles = vec![];

    for _i in 0..1100 {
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
    let mut force_buffer: VecDeque<f32> = VecDeque::with_capacity(1600);

    loop {
        let mut average_force = 0.0;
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
                if distance_squared > 640000.0 {
                    continue;
                }
                let distance = distance_squared.sqrt();
                let push = particle_type_lookup[particle.class_id].repulsion_weights[other_particle.class_id] / distance_cubed;
                let pull = particle_type_lookup[particle.class_id].attraction_weights[other_particle.class_id] / distance_squared;
                let force_magnitude = pull - push;
                total_force.x += force_magnitude * dx / distance;
                total_force.y += force_magnitude * dy / distance;
            }
            average_force += total_force.length();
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
        if force_buffer.len() > 1599 {
            force_buffer.pop_front();
        }
        force_buffer.push_back(average_force / particles.len() as f32);
        draw_texture(&texture, 0.0, 0.0, WHITE);
        let mut a = force_buffer.iter().fold(f32::INFINITY, |a, &b| a.min(b));
        let mut b = force_buffer.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        for i in 0..199{
            draw_line(i as f32 *2.0, 400.0, i as f32 *2.0, 400.0 + (reverse_lerp(a,b,force_buffer.get(i * 8).unwrap_or(&0.0)) * -400.0), 1.0, BLUE);
            draw_line(i as f32 *2.0, 400.0, i as f32 *2.0, 400.0 + (reverse_lerp(a,b,force_buffer.get((i*4) + 800).unwrap_or(&0.0)) * -400.0), 1.0, WHITE);
            draw_line(i as f32 *2.0, 400.0, i as f32 *2.0, 400.0 + (reverse_lerp(a,b,force_buffer.get((i*2) + 1200).unwrap_or(&0.0)) * -400.0), 1.0, BLUE);
            draw_line(i as f32 *2.0, 400.0, i as f32 *2.0, 400.0 + (reverse_lerp(a,b,force_buffer.get(i +1400).unwrap_or(&0.0)) * -400.0), 1.0, WHITE);
        }
        next_frame().await
    }
}
      