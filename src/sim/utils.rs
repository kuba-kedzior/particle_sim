use macroquad::prelude::*;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Particle {
    pub position: Vector2,
    pub speed: Vector2,
    pub class_idx: usize,
}

impl Particle {
    pub fn distance_to(&self, other: &Particle, screen: Vector2) -> Vector2{
        let mut dx = (other.position.x) - self.position.x;
        let mut dy = (other.position.y) - self.position.y;
        if dx > screen.x / 2.0 {
            dx -= screen.x;
        } else if dx < -screen.x / 2.0 {
            dx += screen.x;
        }
        if dy > screen.y / 2.0 {
            dy -= screen.y;
        } else if dy < -screen.y / 2.0 {
            dy += screen.y;
        }
        Vector2 { x: dx, y: dy }
    }

    pub fn update(&mut self, screen: Vector2) {

        self.speed.x = self.speed.x.clamp(-5.0, 5.0);
        self.speed.y = self.speed.y.clamp(-5.0, 5.0);
        // Update position
        self.position.x += self.speed.x;
        self.position.y += self.speed.y;

        self.speed.x *= 0.3;
        self.speed.y *= 0.3;

        //wrap around screen
        if self.position.x < 0.0 {
            self.position.x += screen.x;
        } else if self.position.x > screen.x {
            self.position.x -= screen.x;
        }
        if self.position.y < 0.0 {
            self.position.y += screen.y;
        } else if self.position.y > screen.y{
            self.position.y -= screen.y;
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}
