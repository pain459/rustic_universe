//! SMB3 Level Data Structures
//! 
//! Based on SMB3 Foundry documentation and Southbird disassembly.
//! Level data consists of objects stored sequentially in ROM.

/// Level object domain (3 bits)
pub type Domain = u8;

/// Level object (3 or 4 bytes)
#[derive(Debug, Clone, Copy)]
pub struct LevelObject {
    /// Domain (3 bits) - groups objects by functionality
    pub domain: Domain,
    /// Object ID (8 bits)
    pub id: u8,
    /// X position (8 bits)
    pub x: u8,
    /// Y position (5 bits)
    pub y: u8,
    /// Optional 4th byte for length (width/height)
    pub length: Option<u8>,
}

/// Enemy/Item object (3 bytes)
#[derive(Debug, Clone, Copy)]
pub struct EnemyItemObject {
    /// Object ID (8 bits)
    pub id: u8,
    /// X position (8 bits)
    pub x: u8,
    /// Y position (5 bits)
    pub y: u8,
}

/// Jump object (domain 7)
#[derive(Debug, Clone, Copy)]
pub struct JumpObject {
    /// Exit action (4 bits)
    pub action: u8,
    /// Y position index (4 bits)
    pub y_index: u8,
    /// X position (8 bits, nibbles flipped)
    pub x: u8,
}

/// Level header information
#[derive(Debug, Clone)]
pub struct LevelHeader {
    /// Object set (0-11)
    pub object_set: u8,
    /// Mario's starting position
    pub start_position: u8,
    /// Jump destination level
    pub jump_destination: u16,
    /// Object palette group
    pub object_palette: u8,
    /// Enemy palette group
    pub enemy_palette: u8,
}

/// Complete level data
#[derive(Debug, Clone)]
pub struct LevelData {
    /// Level header
    pub header: LevelHeader,
    /// Level objects (scenery, platforms, etc.)
    pub objects: Vec<LevelObject>,
    /// Enemy and item objects
    pub enemies_items: Vec<EnemyItemObject>,
    /// Jump objects (pipes, doors)
    pub jumps: Vec<JumpObject>,
}

/// Parse a level object from ROM data
pub fn parse_level_object(data: &[u8]) -> Option<(LevelObject, usize)> {
    if data.len() < 3 {
        return None;
    }
    
    // First byte contains domain (3 bits) and ID (8 bits)
    // Format: dddy_yyyy xxxx_xxxx iiii_iiii [4444_4444]
    let _byte0 = data[0];
    let byte1 = data[1];
    let byte2 = data[2];
    
    // Extract domain (top 3 bits of byte0)
    let domain = (data[0] >> 5) & 0x07;
    
    // Extract Y position (bottom 5 bits of byte0)
    let y = data[0] & 0x1F;
    
    // X position is byte1
    let x = byte1;
    
    // ID is byte2
    let id = byte2;
    
    // Check if this is a 4-byte object (has length)
    // This is determined by the object set and ID
    // For now, we'll assume 3-byte objects
    let length = None;
    let size = 3;
    
    Some((
        LevelObject {
            domain,
            id,
            x,
            y,
            length,
        },
        size,
    ))
}

/// Parse an enemy/item object from ROM data
pub fn parse_enemy_item_object(data: &[u8]) -> Option<(EnemyItemObject, usize)> {
    if data.len() < 3 {
        return None;
    }
    
    // Format: iiii_iiii xxxx_xxxx yyyy_yyyy
    let id = data[0];
    let x = data[1];
    let y = data[2] & 0x1F;
    
    Some((
        EnemyItemObject { id, x, y },
        3,
    ))
}

/// Parse a jump object from ROM data
pub fn parse_jump_object(data: &[u8]) -> Option<(JumpObject, usize)> {
    if data.len() < 3 {
        return None;
    }
    
    // Format: dddu_ssss aaaa_yyyy xxxx_xxxx
    // Domain is always 7 (111 in binary)
    let byte0 = data[0];
    let byte1 = data[1];
    let byte2 = data[2];
    
    // Extract action (4 bits)
    let action = byte1 & 0x0F;
    
    // Extract Y position index (4 bits)
    let y_index = (byte1 >> 4) & 0x0F;
    
    // Extract X position (8 bits, nibbles flipped)
    let x_low = byte2 & 0x0F;
    let x_high = (byte2 >> 4) & 0x0F;
    let x = (x_high << 4) | x_low;
    
    Some((
        JumpObject { action, y_index, x },
        3,
    ))
}

/// Extract level data from ROM
pub fn extract_level_data(rom_data: &[u8], offset: usize) -> Option<LevelData> {
    if offset >= rom_data.len() {
        return None;
    }
    
    let mut objects = Vec::new();
    let mut enemies_items = Vec::new();
    let mut jumps = Vec::new();
    
    let mut pos = offset;
    
    // Parse objects until we hit the end marker
    while pos < rom_data.len() {
        let remaining = &rom_data[pos..];
        
        // Check for end marker (0xFF 0xFF or similar)
        if remaining.len() >= 2 && remaining[0] == 0xFF && remaining[1] == 0xFF {
            break;
        }
        
        // Try to parse as level object
        if let Some((obj, size)) = parse_level_object(remaining) {
            if obj.domain == 7 {
                // This might be a jump object
                if let Some((jump, _)) = parse_jump_object(remaining) {
                    jumps.push(jump);
                }
            } else {
                objects.push(obj);
            }
            pos += size;
        } else {
            // Try to parse as enemy/item
            if let Some((enemy, size)) = parse_enemy_item_object(remaining) {
                enemies_items.push(enemy);
                pos += size;
            } else {
                // Unknown object, skip
                pos += 1;
            }
        }
    }
    
    // Create default header (would need to be extracted from ROM separately)
    let header = LevelHeader {
        object_set: 0,
        start_position: 0,
        jump_destination: 0,
        object_palette: 0,
        enemy_palette: 0,
    };
    
    Some(LevelData {
        header,
        objects,
        enemies_items,
        jumps,
    })
}