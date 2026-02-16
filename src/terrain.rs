use bevy::prelude::*;

// ---------------------------------------------------------------------------
// World constants
// ---------------------------------------------------------------------------

/// 10,000 km expressed in metres (1 Bevy unit = 1 metre).
/// Note: f32 precision degrades near the world edge (~1m error at ±5_000_000 m).
/// Use origin-rebasing / double-precision when adding streaming/physics.
#[allow(dead_code)]
pub const WORLD_SIZE_METRES: f32 = 10_000_000.0;
pub const TILE_SIZE: f32 = 100.0;
#[allow(dead_code)]
pub const WORLD_HALF: f32 = WORLD_SIZE_METRES / 2.0;

// ---------------------------------------------------------------------------
// Tile coordinate
// ---------------------------------------------------------------------------

/// Integer grid coordinate of a tile.
/// Tile (0, 0) is centred at world origin.
/// Tile world position = (tile_x * TILE_SIZE, 0, tile_z * TILE_SIZE).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TileCoord {
    pub x: i32,
    pub z: i32,
}

impl TileCoord {
    pub fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }
}

impl std::fmt::Display for TileCoord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.z)
    }
}

// ---------------------------------------------------------------------------
// Coordinate helpers
// ---------------------------------------------------------------------------

/// Convert a tile coordinate to its world-space centre position.
pub fn tile_to_world(coord: TileCoord) -> Vec3 {
    Vec3::new(coord.x as f32 * TILE_SIZE, 0.0, coord.z as f32 * TILE_SIZE)
}

/// Convert a world position to the tile that contains it.
pub fn world_to_tile(pos: Vec3) -> TileCoord {
    TileCoord {
        x: (pos.x / TILE_SIZE).floor() as i32,
        z: (pos.z / TILE_SIZE).floor() as i32,
    }
}

// ---------------------------------------------------------------------------
// ECS marker
// ---------------------------------------------------------------------------

/// Marks an entity as a spawned tile.
#[derive(Component)]
#[allow(dead_code)]
pub struct Tile(pub TileCoord);

// ---------------------------------------------------------------------------
// Tile spawning
// ---------------------------------------------------------------------------

/// Spawn a single flat tile at the given coordinate.
pub fn spawn_tile(
    coord: TileCoord,
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
) {
    let pos = tile_to_world(coord);
    commands.spawn((
        Tile(coord),
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(pos),
    ));
}
