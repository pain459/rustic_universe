//! Player character: a CharacterBody3D that can walk around.

use godot::prelude::*;
use godot::classes::{CharacterBody3D, ICharacterBody3D, Input};

#[derive(GodotClass)]
#[class(base=CharacterBody3D)]
pub struct Player {
    speed: f64,
    base: Base<CharacterBody3D>,
}

#[godot_api]
impl ICharacterBody3D for Player {
    fn init(base: Base<CharacterBody3D>) -> Self {
        godot_print!("Player initialized!");
        
        Self {
            speed: 400.0,
            base,
        }
    }

    fn physics_process(&mut self, delta: f64) {
        // Get input
        let input = Input::singleton();
        let mut direction = Vector3::new(0.0, 0.0, 0.0);
        
        if input.is_action_pressed("move_forward") {
            direction.z -= 1.0;
        }
        if input.is_action_pressed("move_backward") {
            direction.z += 1.0;
        }
        if input.is_action_pressed("move_left") {
            direction.x -= 1.0;
        }
        if input.is_action_pressed("move_right") {
            direction.x += 1.0;
        }
        
        // Normalize diagonal movement
        if direction.length() > 1.0 {
            direction = direction.normalized();
        }
        
        // Apply movement
        let mut velocity = self.base().get_velocity();
        velocity.x = direction.x * self.speed as f32;
        velocity.z = direction.z * self.speed as f32;
        
        // Apply gravity
        velocity.y -= 980.0 * delta as f32;
        
        self.base_mut().set_velocity(velocity);
        self.base_mut().move_and_slide();
    }
}