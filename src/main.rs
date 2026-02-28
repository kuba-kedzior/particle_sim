mod sim;

use macroquad::prelude::*;
use std::time::{Duration, Instant};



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
    if index + 3 >= buffer.len() {
        return; // Avoid out-of-bounds access
    }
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

#[macroquad::main(window_conf)]
async fn main() {
    let mut buffer: Vec<u8> = vec![0u8; 4 * screen_width() as usize * screen_height() as usize];

    let mut iterations: u64 = 0;
    let mut last_report = Instant::now();
    let report_interval = Duration::from_secs(20);
    let mut sim = Box::new(sim::ParticleSystem::new());
    loop {
        let screen_width = screen_width();
        let screen_height = screen_height();
        clear_bin_buffer(&mut buffer, BLACK,screen_width as usize, screen_height as usize);
        sim.update();
        for par in sim.particles.iter() {
            let color = sim.particle_colors[par.class_idx];
            write_pixel(&mut buffer, par.position.x as usize, par.position.y as usize, color, screen_width as usize);
        }
        let texture = Texture2D::from_rgba8(screen_width as u16, screen_height as u16, &buffer);
        draw_texture(&texture, 0.0, 0.0, WHITE);

        iterations += 1;

        if last_report.elapsed() >= report_interval {
            let elapsed_secs = last_report.elapsed().as_secs_f64();
            let ips = iterations as f64 / elapsed_secs;

            println!("Iterations per second: {:.2} IPS", ips);

            iterations = 0;
            last_report = Instant::now();
        }

        next_frame().await
    }
}
      