//! Physics Engine
//! 
//! Collision detection and physics simulation.

/// Check if two rectangles overlap
pub fn rects_overlap(
    x1: f32, y1: f32, w1: f32, h1: f32,
    x2: f32, y2: f32, w2: f32, h2: f32,
) -> bool {
    x1 < x2 + w2 && x1 + w1 > x2 && y1 < y2 + h2 && y1 + h1 > y2
}

/// Resolve collision between player and solid tile
pub fn resolve_collision(
    player_x: &mut f32,
    player_y: &mut f32,
    player_vx: &mut f32,
    player_vy: &mut f32,
    tile_x: f32,
    tile_y: f32,
    tile_width: f32,
    tile_height: f32,
) {
    // Simple collision resolution
    // This is a basic implementation - real SMB3 has more complex physics
    
    let player_width = 16.0;
    let player_height = 16.0;
    
    // Check horizontal collision
    if *player_y + player_height > tile_y && *player_y < tile_y + tile_height {
        if *player_x + player_width > tile_x && *player_x < tile_x + tile_width {
            // Horizontal collision
            if *player_vx > 0.0 {
                *player_x = tile_x - player_width;
            } else {
                *player_x = tile_x + tile_width;
            }
            *player_vx = 0.0;
        }
    }
    
    // Check vertical collision
    if *player_x + player_width > tile_x && *player_x < tile_x + tile_width {
        if *player_y + player_height > tile_y && *player_y < tile_y + tile_height {
            // Vertical collision
            if *player_vy > 0.0 {
                // Landing on top
                *player_y = tile_y - player_height;
                *player_vy = 0.0;
            } else {
                // Hitting from below
                *player_y = tile_y + tile_height;
                *player_vy = 0.0;
            }
        }
    }
}