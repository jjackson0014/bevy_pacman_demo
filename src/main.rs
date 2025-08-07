//// Crates ////
use bevy::prelude::*;
use rand::prelude::*;
use rand::rng;
pub use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::BufRead;

//// Constants ////
// Window
const TILE_SIZE: f32 = 16.0;
const SCREEN_WIDTH: f32 = 464.0;
const SCREEN_HEIGHT: f32 = 512.0;
const X_OFFSET: f32 = -SCREEN_WIDTH / 2.0 + TILE_SIZE;
const Y_OFFSET: f32 = SCREEN_HEIGHT / 2.0 - TILE_SIZE;
const LEFT_BOUND: f32 = (-SCREEN_WIDTH / 2.0) + 16.0;
const TOP_BOUND: f32 = (SCREEN_HEIGHT / 2.0) - 16.0;
const RIGHT_BOUND: f32 = (SCREEN_WIDTH / 2.0) - 16.0;
const BOTTOM_BOUND: f32 = (-SCREEN_HEIGHT / 2.0) + 16.0;

// Colors
const BLACK: Color = Color::srgb(0.0, 0.0, 0.0);
const YELLOW: Color = Color::srgb(1.0, 1.0, 0.0);
const WHITE: Color = Color::srgb(1.0, 1.0, 1.0);
const RED: Color = Color::srgb(1.0, 0.0, 0.0);
const BLUE: Color = Color::srgb(0.0, 0.0, 1.0);
const PINK: Color = Color::srgb(1.0, 0.75, 0.80);
const GRAY: Color = Color::srgb(0.75, 0.75, 0.75);
const TEAL: Color = Color::srgb(100.0, 255.0, 255.0);

//// Components ////

// Pacman Component
// Identifies an entity as "Pacman"
// Contains methods for spawning, moving, etc. the Pacman entity
#[derive(Component)]
pub struct Pacman {
    pub node_position: Vec2, // Stores Pacman's current node position
    pub speed: f32,
    pub current_node: Entity, // Map Node that Pacman is on or just left
    pub node_direction: PacManDirection, // Enum for Up/Right/Down/Left direction currently executing
    pub target_node: Option<Entity>,
    pub queued_direction: Option<PacManDirection>,
}

impl Pacman {
    // Create a new pacman
    pub fn new(
        node_position: Vec2,
        current_node: Entity,
        queued_direction: Option<PacManDirection>,
        speed: f32,
    ) -> Self {
        Pacman {
            node_position,
            speed: speed,
            current_node,
            node_direction: PacManDirection::Stop,
            target_node: None,
            queued_direction,
        }
    }

    // Spawn pacman on the screen
    pub fn spawn_pacman(
        mut commands: Commands,
        node_query: Query<(Entity, &MapNode)>,
        asset_server: Res<AssetServer>,
        mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
        mut animation_library: ResMut<AnimationLibrary>,
        game_level: Res<GameLevel>,
    ) {
        let spawn_node_position = Vec2::new(-200.0, 112.0);
        let sprite_path = format!("sprites/pacman_front_idle_anim.png");
        let texture: Handle<Image> = asset_server.load(sprite_path);
        animation_library
            .images
            .insert(("pacman".to_string(), AnimationClip::Idle), texture.clone());

        let texture_atlas_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2 { x: (16), y: (16) },
            4,
            1,
            None,
            None,
        ));

        animation_library.atlas_layouts.insert(
            ("pacman".to_string(), AnimationClip::Idle),
            texture_atlas_layout.clone(),
        );

        if let Some((node_entity, node)) = node_query
            .iter()
            .find(|(_, map_node)| map_node.position == spawn_node_position)
        {
            let spawn_node_position = node.position;
            // println!("Pacman spawned on node: {:?}", spawn_node_position);
            commands.spawn((
                Pacman::new(spawn_node_position, node_entity, None, 100.0 * (1.0 + ((game_level.0 as f32 - 1 as f32) / 100.0 as f32))),
                Sprite {
                    image: texture.clone(),
                    custom_size: Some(Vec2::splat(TILE_SIZE)),
                    texture_atlas: Some(TextureAtlas {
                        layout: texture_atlas_layout.clone(),
                        index: 0, // Assuming the first frame is the idle frame
                    }),
                    ..Default::default()
                },
                Transform::from_translation(Vec3::new(
                    spawn_node_position.x,
                    spawn_node_position.y,
                    2.0,
                )),
                SpriteAnimation {
                    frames: 4,
                    current_frame: 0,
                    timer: Timer::from_seconds(0.15, TimerMode::Repeating),
                    looping: true,
                    finished: false,
                    next: None,
                },
            ));

            for (clip, suffix) in [
                (AnimationClip::WalkLeft, "walk_left"),
                (AnimationClip::WalkRight, "walk_right"),
                (AnimationClip::WalkUp, "walk_up"),
                (AnimationClip::WalkDown, "walk_down"),
            ] {
                let label = "pacman".to_string();
                let path = format!("sprites/{}_{}.png", label, suffix);
                let texture: Handle<Image> = asset_server.load(path);
                animation_library
                    .images
                    .insert((label.clone(), clip), texture.clone());

                let texture_atlas_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
                    UVec2 { x: (16), y: (16) },
                    4,
                    1,
                    None,
                    None,
                ));
                animation_library
                    .atlas_layouts
                    .insert((label.clone(), clip), texture_atlas_layout);
            }

            // Death Anim
            let path = format!("sprites/pacman_death.png");
            let texture: Handle<Image> = asset_server.load(path);
            animation_library
                .images
                .insert(("pacman_death".to_string(), AnimationClip::Idle), texture.clone());

            let texture_atlas_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
                UVec2 { x: (16), y: (16) },
                8,
                1,
                None,
                None,
            ));
            animation_library
                .atlas_layouts
                .insert(("pacman_death".to_string(), AnimationClip::Idle), texture_atlas_layout);
        } else {
            // println!("Couldn't find spawn node for pacman");
        }
    }

    // Check if a given direction is valid (i.e., there's a neighbor in that direction)
    pub fn valid_direction(
        &self,
        direction: PacManDirection,
        node_query: &Query<&MapNode>,
    ) -> bool {
        if let Ok(node) = node_query.get(self.current_node) {
            // Check if there is a neighbor for the direction and it is not None
            if let Some(neighbor) = node.neighbors.get(&direction) {
                return neighbor.is_some();
            }
        }
        false
    }

    // Get the new target node in a specified direction, or return the current node if invalid
    pub fn get_new_target(
        &self,
        direction: PacManDirection,
        node_query: &Query<&MapNode>,
    ) -> Entity {
        if let Ok(node) = node_query.get(self.current_node) {
            if self.valid_direction(direction, node_query) {
                if let Some(Some(target_node)) = node.neighbors.get(&direction) {
                    return *target_node;
                }
            }
        }
        self.current_node // Return current node if no valid target
    }

    /// Sets Pac-Man's direction and updates the target node to the next node in that direction.
    pub fn set_direction_and_target(
        &mut self,
        new_direction: PacManDirection,
        node_query: &Query<&MapNode>,
        is_reverse: bool,
    ) {
        
        // Update Pac-Man's direction
        self.node_direction = new_direction;

        let origin_node = self.current_node;

        // Reversing
        if is_reverse {
            if let Some(target) = self.target_node {
                self.current_node = target;
            }
            self.target_node = Some(origin_node);
        }

        let next_node = self.get_new_target(new_direction, node_query);

        // If a valid target node exists, set it as the target node
        if next_node != self.current_node {
            self.target_node = Some(next_node);
        } else {
            // If no valid target, stop Pac-Man
            self.node_direction = PacManDirection::Stop;
            self.target_node = None;
        }
    }

    // Determine if Pac-Man is going to move past the target node
    pub fn overshot_target(&self, transform: &Transform, node_query: &Query<&MapNode>) -> bool {
        if let Ok(target_node) =
            node_query.get(self.get_new_target(self.node_direction, node_query))
        {
            if let Ok(current_node) = node_query.get(self.current_node) {
                // Vector from current node to target node and from current node to Pac-Man
                let vec_to_target = target_node.position - current_node.position;
                let vec_to_pacman = Vec2::new(transform.translation.x, transform.translation.y)
                    - current_node.position;

                // Compare distances squared to check if Pac-Man has reached or passed the target node
                vec_to_pacman.length_squared() >= vec_to_target.length_squared() // || vec_to_pacman.dot(vec_to_target) > 0.0
            } else {
                false
            }
        } else {
            false
        }
    }
}

// Individual Map Nodes (intersections)
#[derive(Component)]
pub struct MapNode {
    pub position: Vec2,
    pub neighbors: HashMap<PacManDirection, Option<Entity>>, // Neighboring Nodes
    pub is_portal: bool,
}

impl MapNode {
    pub fn new(x: f32, y: f32) -> Self {
        MapNode {
            position: Vec2::new(x, y), // Window position center
            neighbors: HashMap::from([
                (PacManDirection::Up, None),
                (PacManDirection::Down, None),
                (PacManDirection::Left, None),
                (PacManDirection::Right, None),
            ]),
            is_portal: false,
        }
    }
}

// Pellets
#[derive(Bundle)]
pub struct PelletBundle {
    pub pellet: Pellet,
    pub sprite: Sprite,
}

#[derive(Component)]
pub struct Pellet {
    pub is_power: bool,
    pub color: Color,
    pub pellet_radius: f32,
    pub collide_radius: f32,
    pub base_points: u32,
    pub is_eaten: bool,
    pub flashing_off: bool,
    pub flash_time: f32,
    pub self_timer: f32,
}

impl Pellet {
    pub fn new(is_power: bool) -> Self {
        let size = if is_power {
            8.0 * (TILE_SIZE / 16.0)
        } else {
            4.0 * (TILE_SIZE / 16.0)
        };

        let base_points = if is_power { 50 } else { 10 };

        let flash_time = if is_power { 0.2 } else { 0.0 };

        Pellet {
            is_power,
            color: WHITE,
            pellet_radius: size,
            collide_radius: size,
            base_points: base_points,
            is_eaten: false,
            flashing_off: false,
            flash_time: flash_time,
            self_timer: 0.0,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GhostType {
    Blinky,
    Pinky,
    Inky,
    Clyde,
}

#[derive(Resource, Default)]
pub struct GhostReleaseTimers {
    pub timers: HashMap<GhostType, Timer>,
}


#[derive(Component)]
pub struct Ghost {
    pub spawn_node_position: Vec2,
    pub node_position: Vec2,
    pub speed: f32,
    pub node_direction: PacManDirection, // Up Right Down Left for Node Movement
    pub current_node: Entity,
    pub target_node: Option<Entity>,
    // A* Search
    pub goal: Vec2,
    pub path: Vec<(usize, usize)>,
    pub path_target: Option<(usize, usize)>,
    // Modes
    pub mode: GhostMode,
    pub global_mode: GhostMode,
    pub mode_timer: Timer,
    pub scatter_target: Vec2,
    // Different Ghosts
    pub name: String,
    pub color: Color,
    pub ghost_type: GhostType,
}

// Implementation
impl Ghost {
    pub fn new(
        spawn_node_position: Vec2,
        node_position: Vec2,
        current_node: Entity,
        mode: GhostMode,
        start_mode_timer: f32,
        scatter_target: Vec2,
        name: String,
        color: Color,
        ghost_type: GhostType,
        speed: f32,
    ) -> Self {
        Ghost {
            spawn_node_position,
            node_position,
            speed: speed,
            node_direction: PacManDirection::Stop,
            current_node,
            target_node: None,
            goal: Vec2::new(0.0, 0.0),
            path: Vec::new(),
            path_target: None,
            mode: mode,
            global_mode: mode,
            mode_timer: Timer::from_seconds(start_mode_timer, TimerMode::Repeating), // Start with Scatter's timer
            scatter_target,
            name,
            color,
            ghost_type,
        }
    }

    // Handle Transitions between Ghost Modes
    // Ghosts toggle between Chase for 20 seconds and Scatter to Home Nodes for 7 Seconds
    // If interrupted by respawn or power pellet(freight) then return to chase/scatter timer
    pub fn toggle_mode(&mut self) {
        match self.mode {
            // GhostMode::Ambush => {
            //     println!("Changing From Ambush to Scatter");
            //     self.mode = GhostMode::Scatter;
            //     self.mode_timer = Timer::from_seconds(7.0, TimerMode::Repeating);
            // }
            GhostMode::Scatter => {
                // println!("Changing From Scatter to Chase");
                self.mode = GhostMode::Chase;
                self.mode_timer = Timer::from_seconds(20.0, TimerMode::Repeating);
            }
            GhostMode::Chase => {
                // println!("Changing from Chase to Scatter");
                self.mode = GhostMode::Scatter;
                self.mode_timer = Timer::from_seconds(7.0, TimerMode::Repeating);
            }
            GhostMode::Freight => {
                // println!("Changing from Freight to {:?}", self.global_mode);
                self.mode = self.global_mode;
                self.speed = 100.0;
                self.mode_timer = Timer::from_seconds(7.0, TimerMode::Repeating);
            }
            GhostMode::Spawn => {
                // println!("Changing from Spawn to {:?}", self.global_mode);
                self.mode = self.global_mode;
                self.speed = 100.0;
                self.mode_timer = Timer::from_seconds(7.0, TimerMode::Repeating);
            }
        }
    }

    pub fn set_freight_mode(&mut self) {
        if self.mode != GhostMode::Spawn  {
            self.mode_timer = Timer::from_seconds(7.0, TimerMode::Repeating);
            self.global_mode = if self.mode != GhostMode::Freight { self.mode } else {GhostMode::Chase};
            self.mode = GhostMode::Freight;
            self.speed = 50.0; // Slow down during Freight
        }
    }

    pub fn set_spawn_mode(&mut self) {
        self.mode_timer = Timer::from_seconds(30.0, TimerMode::Repeating);
        // self.global_mode = self.mode;
        self.mode = GhostMode::Spawn;
        self.speed = 150.0; // Speed up during Spawn
    }

    pub fn initialize_ghost_movement(mut query: Query<&mut Ghost>, node_query: Query<&MapNode>) {
        for mut ghost in query.iter_mut() {
            let valid_directions = ghost.valid_directions(&node_query);
            if let Some(new_direction) = ghost.choose_random_direction(&valid_directions) {
                // Update current node to indicate ghost arrived
                // Update the last direction and target node for the ghost
                ghost.set_direction_and_target(new_direction, &node_query, false);
            }
        }
    }

    // Check if a given direction is valid (i.e., there's a neighbor in that direction)
    pub fn valid_directions(&self, node_query: &Query<&MapNode>) -> Vec<PacManDirection> {
        let mut valid_directions = Vec::new();
        let directions = [
            PacManDirection::Up,
            PacManDirection::Down,
            PacManDirection::Left,
            PacManDirection::Right,
        ];

        let last_direction = self.node_direction;
        // println!("Choosing Valid Direction");

        if let Ok(node) = node_query.get(self.current_node) {
            for &direction in directions.iter() {
                // Check if there is a valid neighbor (i.e., `Some(entity)`) in this direction
                if let Some(Some(_neighbor_entity)) = node.neighbors.get(&direction) {
                    // Ensure that the direction is not the one we just came from
                    if direction != last_direction.opposite() {
                        valid_directions.push(direction);
                    }
                }
            }
        }
        // println!("Valid Directions Available: {:?}",valid_directions);

        if valid_directions.is_empty() {
            //if let Some(last_dir) = last_direction {
            valid_directions.push(last_direction);
            // println!("No valid directions, using: {:?} ", last_direction);
            //}
        }

        valid_directions
    }

    pub fn choose_random_direction(
        &self,
        valid_directions: &[PacManDirection],
    ) -> Option<PacManDirection> {
        // Check if the list of valid directions is empty
        if valid_directions.is_empty() {
            return None;
        }

        // Use `thread_rng` to get a random number generator and choose a random element
        let mut rng = rng();
        valid_directions.choose(&mut rng).copied()
    }

    // Get the new target node in a specified direction, or return the current node if invalid
    pub fn get_new_target(
        &self,
        direction: PacManDirection,
        node_query: &Query<&MapNode>,
    ) -> Entity {
        if let Ok(node) = node_query.get(self.current_node) {
            //if self.valid_direction(direction, node_query) {
            if let Some(Some(target_node)) = node.neighbors.get(&direction) {
                return *target_node;
            }
            //}
        }
        self.current_node // Return current node if no valid target
    }

    /// Sets Ghost's direction and updates the target node to the next node in that direction.
    pub fn set_direction_and_target(
        &mut self,
        new_direction: PacManDirection,
        node_query: &Query<&MapNode>,
        is_reverse: bool,
    ) {
        // Update Ghost's direction
        self.node_direction = new_direction;

        let origin_node = self.current_node;

        // Reversing
        if is_reverse {
            if let Some(target) = self.target_node {
                self.current_node = target;
            }
            self.target_node = Some(origin_node);
        }

        let next_node = self.get_new_target(new_direction, node_query);

        // If a valid target node exists, set it as the target node
        if next_node != self.current_node {
            self.target_node = Some(next_node);
        } else {
            // If no valid target, stop Ghost
            self.node_direction = PacManDirection::Stop;
            self.target_node = None;
        }
    }

    // Determine if Ghost is going to move past the target node
    pub fn overshot_target(&self, transform: &Transform, node_query: &Query<&MapNode>) -> bool {
        if let Some(target) = self.target_node {
            if let Ok(target_node) = node_query.get(target) {
                if let Ok(current_node) = node_query.get(self.current_node) {
                    // Vector from current node to target node and from current node to Ghost
                    let vec_to_target = target_node.position - current_node.position;
                    let vec_to_ghost = Vec2::new(transform.translation.x, transform.translation.y)
                        - current_node.position;

                    // Compare distances squared to check if Ghost has reached or passed the target node
                    vec_to_ghost.length_squared() >= vec_to_target.length_squared()
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn get_chase_tile(
        &self,
        pacman: &Pacman,
        blinky: Option<Vec2>, // needed for Inky
    ) -> Vec2 {
        match self.ghost_type {
            GhostType::Blinky => {
                pacman.node_position
            }
            GhostType::Pinky => {
                let offset = match pacman.node_direction {
                    PacManDirection::Up => Vec2::new(0.0, TILE_SIZE * 4.0),
                    PacManDirection::Down => Vec2::new(0.0, -TILE_SIZE * 4.0),
                    PacManDirection::Left => Vec2::new(-TILE_SIZE * 4.0, 0.0),
                    PacManDirection::Right => Vec2::new(TILE_SIZE * 4.0, 0.0),
                    _ => Vec2::ZERO,
                };
                pacman.node_position + offset
            }
            GhostType::Inky => {
                if let Some(blinky) = blinky {
                    let ahead = pacman.node_position
                        + match pacman.node_direction {
                            PacManDirection::Up => Vec2::new(0.0, TILE_SIZE * 2.0),
                            PacManDirection::Down => Vec2::new(0.0, -TILE_SIZE * 2.0),
                            PacManDirection::Left => Vec2::new(-TILE_SIZE * 2.0, 0.0),
                            PacManDirection::Right => Vec2::new(TILE_SIZE * 2.0, 0.0),
                            _ => Vec2::ZERO,
                        };
                    ahead + (ahead - blinky)
                } else {
                    pacman.node_position
                }
                // pacman.node_position
            }
            GhostType::Clyde => {
                let distance = pacman.node_position.distance(self.node_position);
                if distance > TILE_SIZE * 8.0 {
                    pacman.node_position
                } else {
                    self.scatter_target
                }
            }
        }
    }

    pub fn get_ghost_target_node_as_grid_coords(
        &mut self,
        pacman_query: &Query<&Pacman>,
        node_query: &Query<&MapNode>,
        nodes: &NodeGroup,
        blinky_ref: Option<Vec2>,
    ) -> Option<(usize, usize)> {
        // Change Target Based on Ghost Mode
        match self.mode {
            GhostMode::Scatter => {
                // Move towards scatter target
                // println!("Ghost in Scatter Mode: Moving Towards {:?}", self.scatter_target);
                let grid_x = ((self.scatter_target.x - X_OFFSET) / TILE_SIZE) as usize;
                let grid_y = ((self.scatter_target.y - Y_OFFSET) / -TILE_SIZE) as usize;
                // println!("Converted: {:?},{:?}", grid_x, grid_y);
                Some((grid_x, grid_y))
            }
            GhostMode::Chase => {
                if let Ok(pacman) = pacman_query.single() {
                    let target_tile = self.get_chase_tile(pacman, blinky_ref);
                    let grid_x = ((target_tile.x - X_OFFSET) / TILE_SIZE) as usize;
                    let grid_y = ((target_tile.y - Y_OFFSET) / -TILE_SIZE) as usize;
                    let desired = (grid_x, grid_y);
                    let clamped = find_nearest_valid_node(desired, &nodes.node_list);
                    Some(clamped)
                } else {
                    None // Pac-Man is not found in the query
                }
            }
            GhostMode::Freight => {
                let valid_directions = self.valid_directions(&node_query);
                //println!("Valid Freight Directions: {:?}", valid_directions);

                if let Some(new_direction) = self.choose_random_direction(&valid_directions) {
                    // Update current node to indicate ghost arrived
                    // Update the last direction and target node for the ghost
                    self.set_direction_and_target(new_direction, &node_query, false);
                    //println!("random direction: {:?} Target: {:?}",self.node_direction,self.target_node);

                    // If a valid target node exists, return its grid coordinates
                    if let Some(target_node_entity) = self.target_node {
                        if let Ok(target_node) = node_query.get(target_node_entity) {
                            let grid_x = ((target_node.position.x - X_OFFSET) / TILE_SIZE) as usize;
                            let grid_y =
                                ((target_node.position.y - Y_OFFSET) / -TILE_SIZE) as usize;
                            //println!("Freight Mode Target Node Grid Coordinates: {:?},{:?}", grid_x, grid_y);
                            return Some((grid_x, grid_y));
                        }
                    }
                }
                None
            }
            GhostMode::Spawn => {
                // Move towards spawn target
                let spawn_node_position = self.spawn_node_position;
                // println!("Ghost in Spawn Mode: Moving Towards Spawn");
                let grid_x = ((spawn_node_position.x - X_OFFSET) / TILE_SIZE) as usize;
                let grid_y = ((spawn_node_position.y - Y_OFFSET) / -TILE_SIZE) as usize;
                // println!("Converted: {:?},{:?}", grid_x, grid_y);
                Some((grid_x, grid_y))
            }
            // GhostMode::Ambush => {
            //     // Move towards spawn target
            //     let spawn_node_position = self.spawn_node_position;
            //     // println!("Ghost in Ambush Mode: Moving Towards Spawn");
            //     let grid_x = ((spawn_node_position.x - X_OFFSET) / TILE_SIZE) as usize;
            //     let grid_y = ((spawn_node_position.y - Y_OFFSET) / -TILE_SIZE) as usize;
            //     // println!("Converted: {:?},{:?}", grid_x, grid_y);
            //     Some((grid_x, grid_y))
            // }
        }
    }
}

// UI Marker Components
#[derive(Component)]
pub struct OnPauseScreen;

#[derive(Component)]
pub struct AlwaysOnUI;

// Fruit
#[derive(Bundle)]
pub struct FruitBundle {
    pub pellet: Fruit,
    pub sprite: Sprite,
}

#[derive(Component)]
pub struct Fruit {
    // pub level: i32,
    pub color: Color,
    pub fruit_radius: f32,
    pub collide_radius: f32,
    pub base_points: u32,
    pub is_eaten: bool,
    // pub mode: FruitMode,
    // pub mode_time: Timer,
    // pub speed: f32,
    // pub spawn_node_position: Vec2,
    // pub node_position: Vec2,
    // pub node_direction: PacManDirection,  // Up Right Down Left for Node Movement
    // pub current_node: Entity,
    // pub target_node: Option<Entity>,
    // pub goal: Vec2,
    // pub path: Vec<(usize, usize)>,
    // pub path_target: Option<(usize, usize)>,
}

impl Fruit {
    pub fn new(
        // level: i32,
        color: Color,
        base_points: u32,
        // mode: FruitMode,
        // mode_time: f32,
        // spawn_node_position:Vec2,
    ) -> Self {
        Fruit {
            // level: level,
            color: color,
            fruit_radius: 8.0,
            collide_radius: 16.0,
            base_points: base_points,
            is_eaten: false,
            // mode: mode,
            // mode_time: Timer::from_seconds(mode_time, TimerMode::Once),
            // spawn_node_position: spawn_node_position,
        }
    }
}

#[derive(Component)]
pub struct DespawnAfter(Timer);

// Sprite Animation Component
#[derive(Component)]
pub struct SpriteAnimation {
    pub frames: usize,               // Number of frames in the animation
    pub current_frame: usize,        // Current frame index
    pub timer: Timer,                // Timer to control frame updates
    pub looping: bool,               // Whether the animation should loop
    pub finished: bool,              // Whether the animation has finished
    pub next: Option<AnimationClip>, // Optional next animation to play
}

// Enum for Animation Clip types
#[derive(Debug, Hash, Clone, Copy, PartialEq, Eq)]
pub enum AnimationClip {
    Idle,
    WalkLeft,
    WalkRight,
    WalkUp,
    WalkDown,
}

/// Resources ////

// MazeCell - Cell Types for the maze
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MazeCell {
    Empty,
    Node { has_pellet: bool },
    Path { has_pellet: bool },
    PowerPellet,
    GhostHomeGate,
    GhostHomePath,
    GhostHomeNode,
    GhostHomeBlock,
}

#[derive(Debug, Clone, PartialEq, Resource)]
pub struct Maze {
    pub grid: HashMap<(usize, usize), MazeCell>,
}

impl Maze {
    // Create a new map resource by reading a file
    pub fn new(path: &str) -> io::Result<Self> {
        Self::read_map(path)
    }

    // Define how to read/load a map txt file
    pub fn read_map(filename: &str) -> io::Result<Self> {
        let file = File::open(filename)?;
        let reader = io::BufReader::new(file);

        let mut grid = HashMap::new();

        for (y, line) in reader.lines().enumerate() {
            let line = line?.trim().to_string();
            for (x, c) in line.split_whitespace().enumerate() {
                let cell = match c {
                    "X" => MazeCell::Empty,
                    "+" => MazeCell::Node { has_pellet: true },
                    "n" => MazeCell::Node { has_pellet: false },
                    "|" => MazeCell::Path { has_pellet: false },
                    "-" => MazeCell::Path { has_pellet: false },
                    "." => MazeCell::Path { has_pellet: true },
                    "P" => MazeCell::PowerPellet,
                    "<" => MazeCell::GhostHomeGate,
                    "v" => MazeCell::GhostHomePath,
                    "g" => MazeCell::GhostHomeNode,
                    "j" => MazeCell::GhostHomeBlock,
                    _ => MazeCell::Empty,
                };
                grid.insert((x, y), cell);
            }
        }

        Ok(Maze { grid })
    }
}

// Node Group - A collection of entities with the MapNode component
#[derive(Resource)]
pub struct NodeGroup {
    pub node_list: HashMap<(usize, usize), Entity>,
}

impl NodeGroup {
    pub fn new() -> Self {
        NodeGroup {
            node_list: HashMap::new(),
        }
    }

    pub fn setup_nodes(&mut self, mut commands: Commands, maze: Res<Maze>) {
        // let mut nodes = HashMap::new(); // Store nodes by (x, y) positions

        // Create nodes for each `MazeCell::Node` or `MazeCell::PowerPellet`
        for (&(x, y), &cell) in maze.grid.iter() {
            if matches!(cell, MazeCell::Node {has_pellet: _} | MazeCell::PowerPellet) {
                let x_position = x as f32 * TILE_SIZE + X_OFFSET;
                let y_position = -(y as f32 * TILE_SIZE) + Y_OFFSET;

                let node_entity = commands.spawn(MapNode::new(x_position, y_position)).id();
                self.node_list.insert((x, y), node_entity);
                // println!("Node ({x_position},{y_position}): {:?})", node_entity);
            }

            if matches!(cell, MazeCell::GhostHomeGate | MazeCell::GhostHomeNode) {
                let x_position = (x as f32 * TILE_SIZE + X_OFFSET) + 8.0;
                let y_position = -(y as f32 * TILE_SIZE) + Y_OFFSET;

                let node_entity = commands.spawn(MapNode::new(x_position, y_position)).id();
                self.node_list.insert((x, y), node_entity);
                // println!("Spawned Ghost Node ({x_position},{y_position}): {:?})", node_entity);
            }
        }
    }
}

#[derive(Default, Resource)]
pub struct Score(pub u32);

#[derive(Resource)]
pub struct GhostGroup {
    pub ghost_list: Vec<Entity>, // Maybe add in a mode here that gets updated?
}

impl GhostGroup {
    pub fn new() -> Self {
        GhostGroup {
            ghost_list: Vec::new(),
        }
    }

    pub fn setup_ghosts(&mut self, mut commands: Commands, node_query: Query<(Entity, &MapNode)>, game_level: Res<GameLevel>) {
        // Blinky
        // Create new ghost
        let spawn_node_position = Vec2::new(-32.0, 0.0);
        let scatter_target_position = Vec2::new(-200.0, 224.0);
        let name = String::from("BLINKY");
        let color = RED;

        if let Some((node_entity, _node)) = node_query
            .iter()
            .find(|(_, map_node)| map_node.position == spawn_node_position)
        {
            let blinky = Ghost::new(
                spawn_node_position,
                spawn_node_position,
                node_entity,
                GhostMode::Scatter,
                7.0,
                scatter_target_position,
                name,
                color,
                GhostType::Blinky,
                80.0 + (2.0 * game_level.0 as f32)
            );

            // Add that ghost to the list
            let ghost_entity = commands.spawn(blinky).id();
            self.ghost_list.push(ghost_entity);
        }

        // Pinky
        // Create new ghost
        let spawn_node_position = Vec2::new(32.0, 0.0);
        let scatter_target_position = Vec2::new(200.0, 224.0);
        let name = String::from("PINKY");
        let color = PINK;

        if let Some((node_entity, _node)) = node_query
            .iter()
            .find(|(_, map_node)| map_node.position == spawn_node_position)
        {
            let pinky = Ghost::new(
                spawn_node_position,
                spawn_node_position,
                node_entity,
                GhostMode::Scatter,
                7.0,
                scatter_target_position,
                name,
                color,
                GhostType::Pinky,
                80.0 + (2.0 * game_level.0 as f32)
            );

            // Add that ghost to the list
            let ghost_entity = commands.spawn(pinky).id();
            self.ghost_list.push(ghost_entity);
        }

        // Inky
        // Create new ghost
        let spawn_node_position = Vec2::new(-32.0, 32.0);
        let scatter_target_position = Vec2::new(-200.0, -192.0);
        let name = String::from("INKY");
        let color = BLUE;

        if let Some((node_entity, _node)) = node_query
            .iter()
            .find(|(_, map_node)| map_node.position == spawn_node_position)
        {
            let inky = Ghost::new(
                spawn_node_position,
                spawn_node_position,
                node_entity,
                GhostMode::Scatter,
                7.0,
                scatter_target_position,
                name,
                color,
                GhostType::Inky,
                80.0 + (2.0 * game_level.0 as f32)
            );

            // Add that ghost to the list
            let ghost_entity = commands.spawn(inky).id();
            self.ghost_list.push(ghost_entity);
        }

        // Clyde
        // Create new ghost
        let spawn_node_position = Vec2::new(32.0, 32.0);
        let scatter_target_position = Vec2::new(200.0, -192.0);
        let name = String::from("CLYDE");
        let color = YELLOW;

        if let Some((node_entity, _node)) = node_query
            .iter()
            .find(|(_, map_node)| map_node.position == spawn_node_position)
        {
            let clyde = Ghost::new(
                spawn_node_position,
                spawn_node_position,
                node_entity,
                GhostMode::Scatter,
                7.0,
                scatter_target_position,
                name,
                color,
                GhostType::Clyde,
                80.0 + (2.0 * game_level.0 as f32)
            );

            // Add that ghost to the list
            let ghost_entity = commands.spawn(clyde).id();
            self.ghost_list.push(ghost_entity);
        }
    }
}

// UI Resources
#[derive(Resource)]
pub struct PauseMenuText {
    pub tile_size: f32,
}

#[derive(Default, Resource)]
pub struct PacManLives(i32);

#[derive(Default, Resource)]
pub struct GameLevel(i32);

#[derive(Default, Resource)]
pub struct FruitSpawnTimer {
    pub timer: Timer,
}

#[derive(Resource)]
pub struct FruitSpawnLocation(pub Vec2);

#[derive(Resource)]
pub struct TransitionTimer(pub Timer);

// The AnimationLibrary resource holds the animation atlas layouts and images for different animation clips
#[derive(Resource, Default)]
pub struct AnimationLibrary {
    pub atlas_layouts: HashMap<(String, AnimationClip), Handle<TextureAtlasLayout>>,
    pub images: HashMap<(String, AnimationClip), Handle<Image>>,
}

#[derive(Resource, Default)]
pub struct BlinkyPosition(pub Vec2);

/// Systems ////

// System to spawn a default camera
pub fn camera_setup(mut commands: Commands) {
    commands.spawn((Camera2d,));
}

// System to load the maze text file and store is as a hashmap of maze cells
pub fn load_maze(mut commands: Commands, level: Res<GameLevel>) {
    match Maze::new(&format!("assets/mazes/maze{}.txt", level.0.to_string())) {
        Ok(maze) => commands.insert_resource(maze),
        Err(e) => eprintln!("Failed to load maze: {}", e),
    }
}

// System to create traversal Nodes
pub fn maze_to_nodes(commands: Commands, mut node_group: ResMut<NodeGroup>, maze: Res<Maze>) {
    node_group.setup_nodes(commands, maze);
}

// System to assign neighbors to MapNodes
pub fn find_next_node(
    start_x: usize,
    start_y: usize,
    dx: isize,
    dy: isize,
    maze: &Maze,
    nodes: &HashMap<(usize, usize), Entity>,
) -> Option<Entity> {
    let (mut x, mut y) = (start_x as isize, start_y as isize);

    loop {
        x += dx;
        y += dy;

        // Convert (x, y) back to usize for grid lookup
        if x < 0 || y < 0 {
            return None;
        }
        let (ux, uy) = (x as usize, y as usize);

        // Check if the cell exists in the grid
        match maze.grid.get(&(ux, uy)) {
            Some(MazeCell::Node { has_pellet: _ })
            | Some(MazeCell::Path { has_pellet: _ })
            | Some(MazeCell::PowerPellet)
            | Some(MazeCell::GhostHomeNode)
            | Some(MazeCell::GhostHomeGate)
            | Some(MazeCell::GhostHomePath) => {
                // Return the next node if it's a valid path or node
                if let Some(entity) = nodes.get(&(ux, uy)) {
                    return Some(*entity);
                }
            }
            Some(MazeCell::Empty) | None => {
                // Stop if we encounter an empty cell or go out of bounds
                return None;
            }
            _ => {} // Continue if the cell is not a node or path
        }

        // Boundary check in case we move out of bounds
        let max_x = maze.grid.keys().map(|(x, _)| *x).max().unwrap_or(0);
        let max_y = maze.grid.keys().map(|(_, y)| *y).max().unwrap_or(0);

        if ux >= max_x || uy >= max_y {
            return None;
        }
    }
}

pub fn assign_neighbors(
    maze: Res<Maze>,
    map_nodes: Res<NodeGroup>,
    mut query: Query<&mut MapNode>,
) {
    for (&(x, y), &node_entity) in map_nodes.node_list.iter() {
        if let Ok(mut node) = query.get_mut(node_entity) {
            // Check each direction and assign neighbors if found
            if let Some(up_neighbor) = find_next_node(x, y, 0, -1, &maze, &map_nodes.node_list) {
                node.neighbors
                    .insert(PacManDirection::Up, Some(up_neighbor));
            }
            if let Some(down_neighbor) = find_next_node(x, y, 0, 1, &maze, &map_nodes.node_list) {
                node.neighbors
                    .insert(PacManDirection::Down, Some(down_neighbor));
            }
            if let Some(left_neighbor) = find_next_node(x, y, -1, 0, &maze, &map_nodes.node_list) {
                node.neighbors
                    .insert(PacManDirection::Left, Some(left_neighbor));
            }
            if let Some(right_neighbor) = find_next_node(x, y, 1, 0, &maze, &map_nodes.node_list) {
                node.neighbors
                    .insert(PacManDirection::Right, Some(right_neighbor));
            }
        }
    }
}

pub fn identify_portal_nodes(map_nodes: Res<NodeGroup>, mut query: Query<&mut MapNode>) {
    // Maps will always be desined so that valid portals are nodes that are stationed along the wall
    // This is controlled/checked by the map i.e. no portals on corners, etc
    for (&(_x, _y), &node_entity) in map_nodes.node_list.iter() {
        if let Ok(mut node) = query.get_mut(node_entity) {
            if node.position.x == LEFT_BOUND {
                node.is_portal = true;
                // println!("Identified Left-Side Portal");
            }

            if node.position.x == RIGHT_BOUND {
                node.is_portal = true;
                // println!("Identified Right-Side Portal");
            }

            if node.position.y == TOP_BOUND {
                node.is_portal = true;
                // println!("Identified Top-Side Portal");
            }

            if node.position.y == BOTTOM_BOUND {
                node.is_portal = true;
                // println!("Identified Bottom-Side Portal");
            }
        }
    }
}

pub fn render_nodes_as_quads(mut commands: Commands, query: Query<(Entity, &MapNode)>) {
    for (_entity, node) in query.iter() {
        // Draw each node as a circle
        // Debugging output for node positions
        // println!("Rendering Node at Position X: {} Y: {}", node.position.x, node.position.y);
        commands.spawn((
            Sprite {
                color: Color::NONE,
                custom_size: Some(Vec2::splat(16.0)),
                ..default()
            },
            Transform::from_translation(Vec3::new(node.position.x, node.position.y, 0.5)),
        ));

        // Draw lines to each neighbor using a quad
        for neighbor in node.neighbors.values().flatten() {
            if let Ok((_, neighbor_node)) = query.get(*neighbor) {
                let start = Vec2::new(node.position.x, node.position.y);
                let end = Vec2::new(neighbor_node.position.x, neighbor_node.position.y);

                // Calculate the midpoint and rotation for the line
                let midpoint = (start + end) / 2.0;
                let line_direction = end - start;
                let length = line_direction.length();
                let angle = line_direction.y.atan2(line_direction.x);

                commands.spawn((
                    Sprite {
                        color: GRAY,
                        custom_size: Some(Vec2::new(length, 1.0)), // Thin line
                        ..default()
                    },
                    Transform {
                        translation: Vec3::new(midpoint.x, midpoint.y, 0.5),
                        rotation: Quat::from_rotation_z(angle),
                        ..default()
                    },
                ));
            }
        }
    }
}

// Collect Keyboard input and store it in the pacman component
pub fn pacman_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut pacman_query: Query<(Entity, &mut Pacman)>,
    node_query: Query<&MapNode>,
    mut trigger_writer: EventWriter<TriggerAnimationEvent>,
) {
    for (entity, mut pacman) in pacman_query.iter_mut() {
        let new_direction = if keyboard_input.pressed(KeyCode::ArrowUp) {
            Some(PacManDirection::Up)
        } else if keyboard_input.pressed(KeyCode::ArrowDown) {
            Some(PacManDirection::Down)
        } else if keyboard_input.pressed(KeyCode::ArrowLeft) {
            Some(PacManDirection::Left)
        } else if keyboard_input.pressed(KeyCode::ArrowRight) {
            Some(PacManDirection::Right)
        } else {
            None
        };

        if let Some(direction) = new_direction {
            // Animation logic based on movement direction
            let clip = match direction {
                PacManDirection::Left => AnimationClip::WalkLeft,
                PacManDirection::Right => AnimationClip::WalkRight,
                PacManDirection::Up => AnimationClip::WalkUp,
                PacManDirection::Down => AnimationClip::WalkDown,
                _ => AnimationClip::Idle,
            };

            // If Pac-Man is currently stopped, start moving in the new direction
            if pacman.node_direction == PacManDirection::Stop {
                pacman.set_direction_and_target(direction, &node_query, false);

                trigger_writer.write(TriggerAnimationEvent {
                    entity,
                    clip,
                    looping: true,
                    frames: 4,
                    frame_duration: 0.1,
                    revert_to: Some(AnimationClip::Idle),
                });

                pacman.queued_direction = None; // Clear the queue since we're starting immediately
            // println!("New Direction: {:?}", pacman.node_direction);
            // Reverse
            } else if pacman.node_direction.opposite() == direction {
                pacman.set_direction_and_target(direction, &node_query, true);

                // println!("Reverse Input Detected{:?}", pacman.node_direction);
                trigger_writer.write(TriggerAnimationEvent {
                    entity,
                    clip,
                    looping: true,
                    frames: 4,
                    frame_duration: 0.1,
                    revert_to: Some(AnimationClip::Idle),
                });
            } else {
                if pacman.node_direction.opposite() != direction {
                    // Queue only if direction actually changed
                    if Some(direction) != pacman.queued_direction {
                        pacman.queued_direction = Some(direction);
                    }
                }
            }
        }
    }
}

// Pac-Man Node Movement System
pub fn pacman_node_based_movement_system(
    time: Res<Time>,
    mut pacman_query: Query<(Entity, &mut Pacman, &mut Transform)>,
    node_query: Query<&MapNode>,
    node_group: Res<NodeGroup>, // Adding NodeGroup here to access `node_list`
    mut trigger_writer: EventWriter<TriggerAnimationEvent>,
) {
    for (entity, mut pacman, mut transform) in pacman_query.iter_mut() {
        // Calculate incremental movement based on direction and speed
        let movement_distance = pacman.speed * time.delta_secs();
        let delta_movement = match pacman.node_direction {
            PacManDirection::Up => Vec2::new(0.0, movement_distance),
            PacManDirection::Down => Vec2::new(0.0, -movement_distance),
            PacManDirection::Left => Vec2::new(-movement_distance, 0.0),
            PacManDirection::Right => Vec2::new(movement_distance, 0.0),
            PacManDirection::Stop => Vec2::ZERO,
        };

        // Apply incremental movement based on `delta_movement`
        let new_position =
            Vec2::new(transform.translation.x, transform.translation.y) + delta_movement;
        transform.translation = Vec3::new(new_position.x, new_position.y, transform.translation.z);

        // Check if Pac-Man has overshot or reached the target node
        if pacman.overshot_target(&transform, &node_query) {
            // println!("overshot target");
            if let Some(target_node) = pacman.target_node {
                // Align Pac-Man exactly to the node's position
                if let Ok(node) = node_query.get(target_node) {
                    transform.translation =
                        Vec3::new(node.position.x, node.position.y, transform.translation.z);
                    pacman.current_node = target_node;
                    pacman.node_position = node.position;

                    // Check if the node is a portal
                    if node.is_portal {
                        // println!("Arrived at Portal");
                        // let grid_x = ((node.position.x + X_OFFSET) / TILE_SIZE) as usize;
                        // let grid_y = ((node.position.y - Y_OFFSET) / TILE_SIZE) as usize;

                        // println!("Current Node: {:?}", pacman.node_position);

                        if let Some(opposite_position) = find_opposite_portal(&node) {
                            // println!("Ran exit finding function");

                            let opp_grid_x =
                                ((opposite_position.x - X_OFFSET) / TILE_SIZE) as usize;
                            let opp_grid_y =
                                ((opposite_position.y - Y_OFFSET) / -TILE_SIZE) as usize;
                            // println!(
                            //     "Came up with Opposite Node x, y: {},{}",
                            //     opp_grid_x, opp_grid_y
                            // );
                            // println!(
                            //     "Opposite Node Found: {:?}",
                            //     node_group
                            //         .node_list
                            //         .get(&(opp_grid_x as usize, opp_grid_y as usize))
                            // );

                            if let Some(&opposite_entity) = node_group
                                .node_list
                                .get(&(opp_grid_x as usize, opp_grid_y as usize))
                            {
                                //println!("Found opposite portal");
                                // Transport Pac-Man to the opposite portal node
                                if let Ok(opposite_node) = node_query.get(opposite_entity) {
                                    transform.translation = Vec3::new(
                                        opposite_node.position.x,
                                        opposite_node.position.y,
                                        transform.translation.z,
                                    );
                                    pacman.current_node = opposite_entity; // Set to the opposite node's entity
                                    pacman.node_position = opposite_node.position;
                                }
                            }
                        }
                    }

                    // Apply queued direction if valid; otherwise, maintain the current direction or stop
                    if let Some(queued_direction) = pacman.queued_direction {
                        // println!("Attempting to Apply Queued Direction {:?} ", queued_direction);
                        if pacman.valid_direction(queued_direction, &node_query) {
                            //  println!("Queued Direciton is valid");
                            let clip = match queued_direction {
                                PacManDirection::Left => AnimationClip::WalkLeft,
                                PacManDirection::Right => AnimationClip::WalkRight,
                                PacManDirection::Up => AnimationClip::WalkUp,
                                PacManDirection::Down => AnimationClip::WalkDown,
                                _ => AnimationClip::Idle,
                            };

                            trigger_writer.write(TriggerAnimationEvent {
                                entity,
                                clip,
                                looping: true,
                                frames: 4,
                                frame_duration: 0.1,
                                revert_to: Some(AnimationClip::Idle),
                            });

                            pacman.set_direction_and_target(queued_direction, &node_query, false);
                            pacman.queued_direction = None;
                            continue;
                        }
                    }

                    let current_direction = pacman.node_direction;

                    if pacman.valid_direction(current_direction, &node_query) {
                        pacman.set_direction_and_target(current_direction, &node_query, false);
                    } else {
                        pacman.node_direction = PacManDirection::Stop;
                        pacman.target_node = None;
                    }
                }
            }
        } /* else {
        println!("Pacman has not overshot target");
        }*/
    }
}

pub fn render_pellets(mut commands: Commands, maze: Res<Maze>) {
    for (&(x, y), &cell) in maze.grid.iter() {
        if let Some(pellet) = match cell {
            MazeCell::Path { has_pellet: true } => Some(Pellet::new(false)),
            MazeCell::Node { has_pellet: true } => Some(Pellet::new(false)),
            MazeCell::PowerPellet => Some(Pellet::new(true)),
            _ => None,
        } {
            let splat_size = pellet.pellet_radius;

            commands.spawn((
                pellet,
                Sprite {
                    color: WHITE,
                    custom_size: Some(Vec2::splat(splat_size)), // Adjust size as needed
                    ..default()
                },
                Transform::from_translation(Vec3::new(
                    x as f32 * TILE_SIZE + X_OFFSET,
                    -(y as f32 * TILE_SIZE) + Y_OFFSET,
                    1.0,
                )),
            ));
        }
    }
}

pub fn power_pellet_flash_system(
    time: Res<Time>,
    mut query: Query<(&mut Pellet, &mut Sprite), With<Pellet>>,
) {
    for (mut pellet, mut sprite) in query.iter_mut() {
        // Only apply flashing to power pellets
        if pellet.is_power && !pellet.is_eaten {
            // Increment the timer by the elapsed time since the last frame
            pellet.self_timer += time.delta_secs();

            // Check if the timer has reached or exceeded the flash time
            if pellet.self_timer >= pellet.flash_time {
                // Toggle visibility
                pellet.flashing_off = !pellet.flashing_off;

                // Update the sprite's color to match visibility
                sprite.color = if !pellet.flashing_off {
                    pellet.color // Original color when visible
                } else {
                    Color::NONE // Transparent when invisible
                };

                // Reset the self_timer to start counting for the next flash
                pellet.self_timer = 0.0;
            }
        }
    }
}

pub fn pellet_collision_system(
    mut commands: Commands,
    pacman_query: Query<&Transform, With<Pacman>>,
    mut pellet_query: Query<(Entity, &Transform, &Pellet)>,
    mut score: ResMut<Score>,
    mut ghost_query: Query<(Entity, &mut Ghost)>,
    mut trigger_writer: EventWriter<TriggerAnimationEvent>,
    release_timers: Res<GhostReleaseTimers>,
    mut next_menu_state: ResMut<NextState<GameState>>,
    game_level: Res<GameLevel>,
) {
    if let Ok(pacman_transform) = pacman_query.single() {
        for (pellet_entity, pellet_transform, pellet) in pellet_query.iter_mut() {
            // Check if Pac-Man is at the same position as a pellet (simple collision detection)
            let distance = pacman_transform
                .translation
                .distance(pellet_transform.translation);
            if distance < pellet.collide_radius {  
                // Collision detected, remove pellet
                commands.entity(pellet_entity).despawn();

                // Update score based on pellet type
                score.0 += pellet.base_points + ((game_level.0 as u32) * 5 as u32);
                println!("Pellet collected! New score: {}", score.0);

                // Start Freight Mode if the pellet was a power pellet
                if pellet.is_power {
                    for (entity, mut ghost) in ghost_query.iter_mut() {
                        if let Some(timer) = release_timers.timers.get(&ghost.ghost_type) {
                            if !timer.finished() {
                                continue; // Ghost is still inside starting pen
                            }
                        }

                        ghost.set_freight_mode();

                        let clip = match ghost.node_direction {
                            PacManDirection::Left => {AnimationClip::WalkLeft}
                            PacManDirection::Right => {AnimationClip::WalkRight}
                            PacManDirection::Up => {AnimationClip::WalkUp}
                            PacManDirection::Down => {AnimationClip::WalkDown}
                            _ => AnimationClip::Idle
                        };

                        trigger_writer.write(TriggerAnimationEvent {
                            entity,
                            clip,
                            looping: true,
                            frames: 4,
                            frame_duration: 0.1,
                            revert_to: Some(AnimationClip::Idle),
                        });
                    }
                }
            }
        }

        if pellet_query.is_empty() {
            println!("No more pellets left!");
            next_menu_state.set(GameState::WonLevel);
        }
    }
}

pub fn render_ghosts(
    mut commands: Commands,
    query: Query<(Entity, &Ghost)>,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut animation_library: ResMut<AnimationLibrary>,
) {
    for (entity, ghost) in query.iter() {
        println!("Spawning Ghost {:?}", ghost.name);
        let sprite_path = format!("sprites/{}_front_idle_anim.png", ghost.name);
        let texture: Handle<Image> = asset_server.load(sprite_path);
        animation_library.images.insert(
            (ghost.name.to_string(), AnimationClip::Idle),
            texture.clone(),
        );

        let texture_atlas_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2 { x: (16), y: (16) },
            4,
            1,
            None,
            None,
        ));

        animation_library.atlas_layouts.insert(
            (ghost.name.to_string(), AnimationClip::Idle),
            texture_atlas_layout.clone(),
        );

        commands.entity(entity).insert((
            Sprite {
                image: texture.clone(),
                custom_size: Some(Vec2::splat(TILE_SIZE)),
                texture_atlas: Some(TextureAtlas {
                    layout: texture_atlas_layout.clone(),
                    index: 0, // Assuming the first frame is the idle frame
                }),
                ..default()
            },
            Transform::from_translation(Vec3::new(
                ghost.node_position.x,
                ghost.node_position.y,
                2.0,
            )),
            SpriteAnimation {
                frames: 4,
                current_frame: 0,
                timer: Timer::from_seconds(0.15, TimerMode::Repeating),
                looping: true,
                finished: false,
                next: None,
            },
        ));

        for (clip, suffix) in [
            (AnimationClip::WalkLeft, "walk_left"),
            (AnimationClip::WalkRight, "walk_right"),
            (AnimationClip::WalkUp, "walk_up"),
            (AnimationClip::WalkDown, "walk_down"),
        ] {
            let label = ghost.name.to_string();
            let path = format!("sprites/{}_{}.png", label, suffix);
            let texture: Handle<Image> = asset_server.load(path);
            animation_library
                .images
                .insert((label.clone(), clip), texture.clone());

            let texture_atlas_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
                UVec2 { x: (16), y: (16) },
                4,
                1,
                None,
                None,
            ));
            animation_library
                .atlas_layouts
                .insert((label.clone(), clip), texture_atlas_layout);
        }
    }

    for (clip, _suffix) in [
            (AnimationClip::WalkLeft, "walk_left"),
            (AnimationClip::WalkRight, "walk_right"),
            (AnimationClip::WalkUp, "walk_up"),
            (AnimationClip::WalkDown, "walk_down"),
        ] {
            let path = format!("sprites/spawn.png");
            let texture: Handle<Image> = asset_server.load(path);
            animation_library
                .images
                .insert(("spawn".to_string(), clip), texture.clone());

            let texture_atlas_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
                UVec2 { x: (16), y: (16) },
                4,
                1,
                None,
                None,
            ));
            animation_library
                .atlas_layouts
                .insert(("spawn".to_string(), clip), texture_atlas_layout);
        }

        for (clip, _suffix) in [
            (AnimationClip::WalkLeft, "walk_left"),
            (AnimationClip::WalkRight, "walk_right"),
            (AnimationClip::WalkUp, "walk_up"),
            (AnimationClip::WalkDown, "walk_down"),
        ] {
            let path = format!("sprites/freight.png");
            let texture: Handle<Image> = asset_server.load(path);
            animation_library
                .images
                .insert(("freight".to_string(), clip), texture.clone());

            let texture_atlas_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
                UVec2 { x: (16), y: (16) },
                4,
                1,
                None,
                None,
            ));
            animation_library
                .atlas_layouts
                .insert(("freight".to_string(), clip), texture_atlas_layout);
        }

}

pub fn establish_ghost_group(
    commands: Commands,
    mut ghost_group: ResMut<GhostGroup>,
    node_query: Query<(Entity, &MapNode)>,
    game_level: Res<GameLevel>,
) {
    ghost_group.setup_ghosts(commands, node_query, game_level);
}

pub fn get_node_positions(
    node_query: &Query<&MapNode>,
    nodes: &NodeGroup,
) -> HashMap<(usize, usize), Vec<(usize, usize)>> {
    let mut node_positions = HashMap::new();

    for (&grid_pos, &entity) in nodes.node_list.iter() {
        if let Ok(node) = node_query.get(entity) {
            // Collect neighbors as grid positions
            let neighbors = node
                .neighbors
                .values()
                .filter_map(|&maybe_entity| {
                    if let Some(neighbor_entity) = maybe_entity {
                        // Find the grid position of the neighbor
                        nodes
                            .node_list
                            .iter()
                            .find(|(_, e)| **e == neighbor_entity)
                            .map(|(pos, _)| *pos)
                    } else {
                        None
                    }
                })
                .collect();

            node_positions.insert(grid_pos, neighbors);
        }
    }

    node_positions
}

// Ghost Node Movement System
// A* Search
// Ghost Node Movement System
pub fn ghost_movement_system(
    time: Res<Time>,
    mut query: Query<(Entity, &mut Ghost, &mut Transform)>,
    node_query: Query<&MapNode>,
    pacman_query: Query<&Pacman>,
    nodes: Res<NodeGroup>,
    mut trigger_writer: EventWriter<TriggerAnimationEvent>,
    blinky_pos: ResMut<BlinkyPosition>,
    mut release_timers: ResMut<GhostReleaseTimers>,
) {

    for (entity, mut ghost, mut transform) in query.iter_mut() {
        
        if let Some(timer) = release_timers.timers.get_mut(&ghost.ghost_type) {
            timer.tick(time.delta());
            // println!("Ghost Timer Tick {:?}", timer);

            if !timer.finished() {
                ghost.node_direction = PacManDirection::Stop;
                ghost.target_node = None;
                transform.translation = Vec3::new(
                    ghost.spawn_node_position.x,
                    ghost.spawn_node_position.y,
                    transform.translation.z,
                );
                continue;
            } else if timer.just_finished() && ghost.mode == GhostMode::Freight {
                // println!("Resetting {:?} to global mode after delayed release", ghost.name);
                ghost.toggle_mode();
            } else if timer.just_finished() {
                // println!("Timer finished for {:?}",  ghost.name);
                // ghost.toggle_mode(); // [TODO] Not sure if I should keep this
                let valid_directions = ghost.valid_directions(&node_query);
                if let Some(new_direction) = ghost.choose_random_direction(&valid_directions) {
                // Update current node to indicate ghost arrived
                // Update the last direction and target node for the ghost
                ghost.set_direction_and_target(new_direction, &node_query, false);
            }
            }
        }
        
        // println!("Target at beginning of loop {:?}",ghost.target_node);

        // We know that we start with an initial direction and target
        if ghost.overshot_target(&transform, &node_query) {
            // println!("Ghost overshot target");
            if let Some(target_node) = ghost.target_node {
                if let Ok(node) = node_query.get(target_node) {
                    transform.translation =
                        Vec3::new(node.position.x, node.position.y, transform.translation.z);
                    ghost.current_node = target_node;
                    ghost.node_position = node.position;

                    // Check for portal disable [TODO]
                    if node.is_portal {
                        // println!("Arrived at Portal");
                        // let grid_x = ((node.position.x + X_OFFSET) / TILE_SIZE) as usize;
                        // let grid_y = ((node.position.y - Y_OFFSET) / TILE_SIZE) as usize;

                        // println!("Current Node: {:?}", ghost.node_position);

                        if let Some(opposite_position) = find_opposite_portal(&node) {
                            // println!("Ran exit finding function");

                            let opp_grid_x =
                                ((opposite_position.x - X_OFFSET) / TILE_SIZE) as usize;
                            let opp_grid_y =
                                ((opposite_position.y - Y_OFFSET) / -TILE_SIZE) as usize;
                            // println!(
                            //     "Came up with Opposite Node x, y: {},{}",
                            //     opp_grid_x, opp_grid_y
                            // );
                            // println!(
                            //     "Opposite Node Found: {:?}",
                            //     nodes
                            //         .node_list
                            //         .get(&(opp_grid_x as usize, opp_grid_y as usize))
                            // );

                            if let Some(&opposite_entity) = nodes
                                .node_list
                                .get(&(opp_grid_x as usize, opp_grid_y as usize))
                            {
                                // println!("Found opposite portal");
                                // Transport Ghost to the opposite portal node
                                if let Ok(opposite_node) = node_query.get(opposite_entity) {
                                    transform.translation = Vec3::new(
                                        opposite_node.position.x,
                                        opposite_node.position.y,
                                        transform.translation.z,
                                    );
                                    ghost.current_node = opposite_entity; // Set to the opposite node's entity
                                    ghost.node_position = opposite_node.position;
                                }
                            }
                        }
                    }

                    // Arrived, find next direction
                    let blinky_ref = Some(blinky_pos.0); 
                    if let Some(target_position) = ghost.get_ghost_target_node_as_grid_coords(
                        &pacman_query,
                        &node_query,
                        &nodes,
                        blinky_ref,
                    ) {
                        // println!("Current Target after running function: {:?}", target_position);
                        // println!("ghost path: {:?}", ghost.path);
                        // println!("ghost path target: {:?}, new target position: {:?}", ghost.path_target, target_position);
                        // If target_position is same as current, pick a valid neighbor instead
                        let current_grid = (
                            ((ghost.node_position.x - X_OFFSET) / TILE_SIZE) as usize,
                            ((ghost.node_position.y - Y_OFFSET) / -TILE_SIZE) as usize,
                        );
                        // Recalculate path if needed
                        if ghost.path.is_empty() || ghost.path_target != Some(target_position) || current_grid == target_position {
                            // println!("Finished Current Path. Recalculating path...");

                            // // If target_position is same as current, pick a valid neighbor instead
                            // let current_grid = (
                            //     ((ghost.node_position.x - X_OFFSET) / TILE_SIZE) as usize,
                            //     ((ghost.node_position.y - Y_OFFSET) / -TILE_SIZE) as usize,
                            // );

                            let final_target = if current_grid == target_position {
                                let valid_dirs = ghost.valid_directions(&node_query);
                                if let Some(random_dir) = ghost.choose_random_direction(&valid_dirs) {
                                    let neighbor_entity = ghost.get_new_target(random_dir, &node_query);
                                    if let Ok(neighbor_node) = node_query.get(neighbor_entity) {
                                        (
                                            ((neighbor_node.position.x - X_OFFSET) / TILE_SIZE) as usize,
                                            ((neighbor_node.position.y - Y_OFFSET) / -TILE_SIZE) as usize,
                                        )
                                    } else {
                                        target_position
                                    }
                                } else {
                                    target_position
                                }
                            } else {
                                target_position
                            };

                            // Run a new A* Search []
                            let node_positions = get_node_positions(&node_query, &nodes);
                            update_ghost_path(&mut ghost, final_target, &node_positions);
                            // println!("New Path: {:?}", ghost.path);

                            // Find the direction of the first node in path  []
                            // Set the direction and target using this new direction  []
                            if let Some(next_node) = ghost.path.get(1) {
                                // println!("Checking which direction to go");
                                let direction =
                                    calculate_direction(ghost.node_position, next_node, TILE_SIZE);
                                // println!("Ghost will go: {:?}", direction);

                                // Animation logic based on movement direction
                                let clip = match direction {
                                    PacManDirection::Left => AnimationClip::WalkLeft,
                                    PacManDirection::Right => AnimationClip::WalkRight,
                                    PacManDirection::Up => AnimationClip::WalkUp,
                                    PacManDirection::Down => AnimationClip::WalkDown,
                                    _ => AnimationClip::Idle,
                                };

                                trigger_writer.write(TriggerAnimationEvent {
                                    entity,
                                    clip,
                                    looping: true,
                                    frames: 4,
                                    frame_duration: 0.1,
                                    revert_to: Some(AnimationClip::Idle),
                                });

                                ghost.set_direction_and_target(direction, &node_query, false);
                                ghost.path.remove(0);
                            }

                            if ghost.path.is_empty() || ghost.path_target.is_none() {
                                // println!("No path found. Ghost will stop.");
                                ghost.node_direction = PacManDirection::Stop;
                                ghost.path_target = None;
                                continue;
                            }
                        } else if ghost.path_target == Some(target_position) {
                            // Ghost Reached Goal
                            // println!("Ghost Reached Goal");
                            // If the ghost reached its goal AND is in Spawn mode (i.e. it made it back)...
                            // Flip the mode back to global mode
                            if ghost.mode == GhostMode::Spawn {
                                // println!("Reached Spawn Node");
                                ghost.toggle_mode();
                            }
                            continue;
                        } else {
                            // Do something if there is still a node left in path to pursue  []
                            if let Some(next_node) = ghost.path.get(0) {
                                // Find the direction of the next node  []
                                // Set the direction and target using this new direction  []
                                let direction =
                                    calculate_direction(ghost.node_position, next_node, TILE_SIZE);

                                let clip = match direction {
                                    PacManDirection::Left => AnimationClip::WalkLeft,
                                    PacManDirection::Right => AnimationClip::WalkRight,
                                    PacManDirection::Up => AnimationClip::WalkUp,
                                    PacManDirection::Down => AnimationClip::WalkDown,
                                    _ => AnimationClip::Idle,
                                };

                                trigger_writer.write(TriggerAnimationEvent {
                                    entity,
                                    clip,
                                    looping: true,
                                    frames: 4,
                                    frame_duration: 0.1,
                                    revert_to: Some(AnimationClip::Idle),
                                });

                                ghost.set_direction_and_target(direction, &node_query, false);

                                // Remove the reached node
                                ghost.path.remove(0);
                            }
                        }
                    }
                }
            }
        } else {
            // Calculate incremental movement based on direction and speed
            let movement_distance = ghost.speed * time.delta_secs();

            let delta_movement = match ghost.node_direction {
                PacManDirection::Up => Vec2::new(0.0, movement_distance),
                PacManDirection::Down => Vec2::new(0.0, -movement_distance),
                PacManDirection::Left => Vec2::new(-movement_distance, 0.0),
                PacManDirection::Right => Vec2::new(movement_distance, 0.0),
                PacManDirection::Stop => Vec2::ZERO,
            };

            // Apply incremental movement based on `delta_movement`
            let new_position =
                Vec2::new(transform.translation.x, transform.translation.y) + delta_movement;
            // println!("did not overshoot - current pos: {:?}", new_position);
            transform.translation =
                Vec3::new(new_position.x, new_position.y, transform.translation.z);
        }
    }
}

/// Find the direction to move from current position to the next node
pub fn calculate_direction(
    current_position: Vec2,
    next_node: &(usize, usize),
    tile_size: f32,
) -> PacManDirection {
    let target_x = next_node.0 as f32 * tile_size + X_OFFSET;
    let target_y = next_node.1 as f32 * -tile_size + Y_OFFSET;

    if (target_x - current_position.x).abs() > (target_y - current_position.y).abs() {
        if target_x > current_position.x {
            PacManDirection::Right
        } else {
            PacManDirection::Left
        }
    } else {
        if target_y > current_position.y {
            PacManDirection::Up
        } else {
            PacManDirection::Down
        }
    }
}

// Pathfinding
pub fn update_ghost_path(
    ghost: &mut Ghost,
    target_position: (usize, usize),
    nodes: &HashMap<(usize, usize), Vec<(usize, usize)>>,
) {
    /*
    println!("About to run A*. Ghost Start {:?}, {:?}. Ghost Goal: {:?}",
    ghost.node_position.x,
    ghost.node_position.y,
    target_position
    );
    */

    let start_position = (
        ((ghost.node_position.x - X_OFFSET) / TILE_SIZE) as usize,
        ((ghost.node_position.y - Y_OFFSET) / -TILE_SIZE) as usize,
    );

    if start_position == target_position {
        // println!(
        //     "Ghost {:?} already at target {:?}",
        //     ghost.name, target_position
        // );

        if ghost.mode == GhostMode::Spawn {
            // println!(
            //     "Ghost {:?} reached Spawn Node – toggling back to {:?}",
            //     ghost.name, ghost.global_mode
            // );
            ghost.toggle_mode();
        }

        ghost.path.clear();
        ghost.path_target = Some(target_position);
        return;
    }

    let valid_target = if !nodes.contains_key(&target_position) || target_position == start_position {
        //println!("Invalid or Same Target {:?}, recalculating fallback", target_position);

        // Pick a random valid neighbor
        if let Some(neighbors) = nodes.get(&start_position) {
            if let Some(&_neighbor) = neighbors.first() {
                neighbors
                    .iter()
                    .copied()
                    .find(|n| *n != start_position)
                    .unwrap_or(start_position)
            } else {
                start_position // worst-case fallback
            }
        } else {
            start_position
        }
    } else {
        target_position
    };

    // println!("Converted Start Position: {:?}", start_position);

    let (next_node, path) = astar_pathfinding(
        (start_position.0 as usize, start_position.1 as usize),
        valid_target,
        nodes,
    );
    // println!("A* Next Node: {:?}", next_node);

    if let Some(path_node) = next_node {
        // Set the ghost's next node to travel to
        ghost.path_target = Some(path_node);

        if let Some(full_path) = path {
            // Set the ghost's full path to the goal
            ghost.path = full_path;
        }
    } else {
        // If there is no valid next node i.e. ghost has landed on pacman and pacman isnt moving...
        // println!("No Valid Next Node")
        // ghost.path_target = None;
    }
}

pub fn update_all_ghost_paths(
    mut ghost_query: Query<&mut Ghost>,
    target_position: (usize, usize),
    nodes: &HashMap<(usize, usize), Vec<(usize, usize)>>,
) {
    for mut ghost in ghost_query.iter_mut() {
        update_ghost_path(&mut ghost, target_position, nodes);
    }
}

// Node representation for the open set in A*
#[derive(Copy, Clone, Eq, PartialEq)]
struct PathNode {
    position: (usize, usize),
    cost: u32,
}

// Implement `Ord` for PathNode so we can use it in a BinaryHeap
impl Ord for PathNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost) // Reverse order for min-heap behavior
    }
}

impl PartialOrd for PathNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Manhattan distance heuristic function for A*
fn heuristic(start: (usize, usize), goal: (usize, usize)) -> u32 {
    ((start.0 as i32 - goal.0 as i32).abs() + (start.1 as i32 - goal.1 as i32).abs()) as u32
}

// A* pathfinding function
pub fn astar_pathfinding(
    start: (usize, usize),
    goal: (usize, usize),
    nodes: &HashMap<(usize, usize), Vec<(usize, usize)>>,
) -> (Option<(usize, usize)>, Option<Vec<(usize, usize)>>) {
    let mut open_set = BinaryHeap::new();
    let mut came_from: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let mut g_score: HashMap<(usize, usize), u32> = HashMap::new();
    let mut f_score: HashMap<(usize, usize), u32> = HashMap::new();

    // println!("Running A* from {:?} to {:?}", start, goal);

    if !nodes.contains_key(&start) {
        // println!("Start node {:?} not found in nodes graph!", start);
        return (None, None);
    }
    if !nodes.contains_key(&goal) {
        // println!("Goal node {:?} not found in nodes graph!", goal);
        return (None, None);
    }

    open_set.push(PathNode {
        position: start,
        cost: 0,
    });
    g_score.insert(start, 0);
    f_score.insert(start, heuristic(start, goal));

    while let Some(PathNode { position, .. }) = open_set.pop() {
        if position == goal {
            let mut path = Vec::new();
            let mut current = position;
            while let Some(&parent) = came_from.get(&current) {
                path.push(current);
                current = parent;
            }
            path.push(start);
            path.reverse();

            let path_node = path.get(1).copied(); // First node after start, if available
            return (path_node, Some(path));
        }

        if let Some(neighbors) = nodes.get(&position) {
            for &neighbor in neighbors {
                let tentative_g_score = g_score.get(&position).unwrap_or(&u32::MAX) + 1;
                if tentative_g_score < *g_score.get(&neighbor).unwrap_or(&u32::MAX) {
                    came_from.insert(neighbor, position);
                    g_score.insert(neighbor, tentative_g_score);
                    let f_score_neighbor = tentative_g_score + heuristic(neighbor, goal);
                    f_score.insert(neighbor, f_score_neighbor);
                    open_set.push(PathNode {
                        position: neighbor,
                        cost: f_score_neighbor,
                    });
                }
            }
        }
    }

    (None, None)
}

pub fn ghost_mode_transition_system(
    time: Res<Time>, 
    mut query: Query<(Entity, &mut Ghost)>,
    mut trigger_writer: EventWriter<TriggerAnimationEvent>,
) {
    for (entity, mut ghost) in query.iter_mut() {
        ghost.mode_timer.tick(time.delta());
        // println!("Mode: {:?} Timer: {:?}", ghost.mode, ghost.mode_timer);

        if ghost.mode_timer.just_finished() {
            ghost.toggle_mode();

            let clip = match ghost.node_direction {
                PacManDirection::Left => {AnimationClip::WalkLeft}
                PacManDirection::Right => {AnimationClip::WalkRight}
                PacManDirection::Up => {AnimationClip::WalkUp}
                PacManDirection::Down => {AnimationClip::WalkDown}
                _ => AnimationClip::Idle
            };

            trigger_writer.write(TriggerAnimationEvent {
                entity,
                clip,
                looping: true,
                frames: 4,
                frame_duration: 0.1,
                revert_to: Some(AnimationClip::Idle),
            });

            
            // println!("New Mode: {:?} Timer: {:?}", ghost.mode, ghost.mode_timer);

        }
    }
}

pub fn ghost_collision_system(
    // commands: Commands,
    pacman_query: Query<&Transform, With<Pacman>>,
    mut ghost_query: Query<(Entity, &Transform, &mut Ghost)>,
    mut score: ResMut<Score>,
    mut next_menu_state: ResMut<NextState<GameState>>,
    mut lives: ResMut<PacManLives>,
    mut trigger_writer: EventWriter<TriggerAnimationEvent>,
) {
    if let Ok(pacman_transform) = pacman_query.single() {
        for (entity, ghost_transform, mut ghost) in ghost_query.iter_mut() {
            // Check if Pac-Man is at the same position as a ghost (simple collision detection)
            let distance = pacman_transform
                .translation
                .distance(ghost_transform.translation);
            if distance < 8.0 as f32 {
                // println!("Pacman made contact with a ghost");
                // If the Ghost is in Frieght Mode - Give points and set spawn
                if ghost.mode == GhostMode::Freight {
                    // Update score based on pellet type
                    score.0 += 200; // [TODO] UI
                    println!("Ghost eaten! New score: {}", score.0);

                    // Change Ghost to Spawn mode
                    ghost.set_spawn_mode();

                    let clip = match ghost.node_direction {
                        PacManDirection::Left => {AnimationClip::WalkLeft}
                        PacManDirection::Right => {AnimationClip::WalkRight}
                        PacManDirection::Up => {AnimationClip::WalkUp}
                        PacManDirection::Down => {AnimationClip::WalkDown}
                        _ => AnimationClip::Idle
                    };

                    trigger_writer.write(TriggerAnimationEvent {
                    entity,
                    clip,
                    looping: true,
                    frames: 4,
                    frame_duration: 0.1,
                    revert_to: Some(AnimationClip::Idle),
                });
                    

                } else if ghost.mode == GhostMode::Spawn {
                    // println!("Ghost in Spawn mode - ignoring collision");
                } else {
                    // If the Ghost is not in Freight Mode - Pacman dies
                    println!("Ghost in active mode - pacman dies");

                    println!("Current Lives: {:?}", lives.0);
                    lives.0 -= 1;
                    println!("New Lives: {:?}", lives.0);
                    if lives.0 >= 1 {
                        next_menu_state.set(GameState::Death);
                        println!("Keep Going!");
                    } else {
                        next_menu_state.set(GameState::GameOver);
                        println!("Game Over!");
                    };
                }
            }
        }
    }
}

// Define the game states for the application
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    NewGame,
    InGame,
    Pause,
    Death,
    GameOver,
    WonLevel,
}

pub fn setup_pause_menu_instructions(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    current_menu_state: Res<State<GameState>>,
) {
    let text_font = TextFont {
        font: asset_server.load("fonts/PressStart2P-Regular.ttf"),
        font_size: 12.0,
        ..default()
    };

    // let button_icon: Handle<Image> = asset_server.load("sprites/button-icon.png");

    let ui_root_entity = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                position_type: PositionType::Relative,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            OnPauseScreen,
        ))
        .id();

    let center_text_string = match current_menu_state.get() {
        GameState::NewGame => "Press Space to Start a New Game",
        GameState::Pause => "Press Space to Resume Game",
        GameState::GameOver => "Game Over. Press Space to Restart",
        GameState::WonLevel => "Level Complete. Press Space to Proceed",
        _ => "Issue Choosing Text",
    };

    // println!("Text: {:?}", center_text_string);

    let center_text_entity = commands
        .spawn((
            Node {
                // margin: UiRect::all(Val::Px(2.0)),
                height: Val::Percent(20.0),
                width: Val::Percent(80.0),
                border: UiRect::all(Val::Px(10.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(BLACK.into()),
            BorderColor(WHITE.into()),
            OnPauseScreen,
        ))
        .id();

    let pause_text = commands
        .spawn((
            Text::new(center_text_string),
            text_font.clone(),
            TextLayout::new_with_justify(JustifyText::Center),
        ))
        .id();

    // Add UI Text to Root
    commands
        .entity(ui_root_entity)
        .add_child(center_text_entity);

    commands.entity(center_text_entity).add_child(pause_text);
}

pub fn pause_input_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    current_menu_state: Res<State<GameState>>,
    mut next_menu_state: ResMut<NextState<GameState>>,
) {
    // Handle Pause
    if keyboard_input.just_pressed(KeyCode::Space) {
        match current_menu_state.get() {
            GameState::NewGame => {
                next_menu_state.set(GameState::InGame);
                println!("Starting a New Game");
            }
            GameState::Pause => {
                next_menu_state.set(GameState::InGame);
                println!("Resuming Game");
            }
            GameState::InGame => {
                next_menu_state.set(GameState::Pause);
                println!("Pausing Game");
            }
            GameState::GameOver => {
                next_menu_state.set(GameState::NewGame);
                println!("Returning to Start");
            }
            GameState::WonLevel => {
                next_menu_state.set(GameState::InGame);
                println!("Going to next Level");
            }
            _ => {
                println!("No Valid Game State Found: {:?}", current_menu_state.get());
            }
        }
    }
}

// Generic system that takes a component as a parameter, and will despawn all entities with that component
pub fn despawn_menus<T: Component>(to_despawn: Query<Entity, With<T>>, mut commands: Commands) {
    for entity in &to_despawn {
        commands.entity(entity).despawn();
    }
}

pub fn fruit_spawn_system(
    time: Res<Time>,
    mut timer: ResMut<FruitSpawnTimer>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    spawn_location: Res<FruitSpawnLocation>,
    level: Res<GameLevel>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut animation_library: ResMut<AnimationLibrary>,
    game_level: Res<GameLevel>,
) {
    timer.timer.tick(time.delta());

    if timer.timer.just_finished() {
        let sprite_path = format!("sprites/fruit_{}_front_idle_anim.png", level.0.to_string());
        let texture: Handle<Image> = asset_server.load(sprite_path);
        animation_library.images.insert(
            (
                format!("fruit_{}", level.0.to_string()),
                AnimationClip::Idle,
            ),
            texture.clone(),
        );

        let texture_atlas_layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
            UVec2 { x: (16), y: (16) },
            4,
            1,
            None,
            None,
        ));

        animation_library.atlas_layouts.insert(
            (
                format!("fruit_{}", level.0.to_string()),
                AnimationClip::Idle,
            ),
            texture_atlas_layout.clone(),
        );

        commands.spawn((
            Sprite {
                image: texture.clone(),
                custom_size: Some(Vec2::splat(TILE_SIZE)),
                texture_atlas: Some(TextureAtlas {
                    layout: texture_atlas_layout.clone(),
                    index: 0, // Assuming the first frame is the idle frame
                }),
                ..Default::default()
            },
            Fruit {
                // level: 1,
                color: TEAL,
                fruit_radius: 16.0,
                collide_radius: 8.0,
                base_points: 100 * game_level.0 as u32,
                is_eaten: false,
            },
            Transform::from_translation(Vec3::new(spawn_location.0.x, spawn_location.0.y, 1.5)),
            SpriteAnimation {
                frames: 4,
                current_frame: 0,
                timer: Timer::from_seconds(0.15, TimerMode::Repeating),
                looping: true,
                finished: false,
                next: None,
            },
            DespawnAfter(Timer::from_seconds(10.0, TimerMode::Once)),
        ));
    }
}

pub fn fruit_despawn_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut DespawnAfter)>,
) {
    for (entity, mut despawn_timer) in &mut query {
        despawn_timer.0.tick(time.delta());
        if despawn_timer.0.finished() {
            println!("De-Spawning Fruit");
            commands.entity(entity).despawn();
        }
    }
}

pub fn fruit_collision_system(
    mut commands: Commands,
    pacman_query: Query<&Transform, With<Pacman>>,
    mut fruit_query: Query<(Entity, &Transform, &Fruit)>,
    mut score: ResMut<Score>,
    game_level: Res<GameLevel>,
) {
    if let Ok(pacman_transform) = pacman_query.single() {
        for (fruit_entity, fruit_transform, fruit) in fruit_query.iter_mut() {
            // Check if Pac-Man is at the same position as a fruit (simple collision detection)
            let distance = pacman_transform
                .translation
                .distance(fruit_transform.translation);
            if distance < fruit.collide_radius {
                // Collision detected, remove fruit
                commands.entity(fruit_entity).despawn();

                // Update score based on fruit type
                score.0 += fruit.base_points;
                println!("fruit collected! New score: {}", score.0);
            }
        }
    }
}

pub fn setup_death_state(
    mut commands: Commands,
    query: Query<Entity, With<Ghost>>,
    mut ghosts: ResMut<GhostGroup>,
    mut ghost_timers: ResMut<GhostReleaseTimers>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }

    ghosts.ghost_list.clear();
    ghost_timers.timers.clear();
    commands.insert_resource(TransitionTimer(Timer::from_seconds(3.0, TimerMode::Once)));
}

pub fn despawn_pacman(
    mut commands: Commands,
    query: Query<Entity, With<Pacman>>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

pub fn tick_death_timer(
    time: Res<Time>,
    mut timer: ResMut<TransitionTimer>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    timer.0.tick(time.delta());
    if timer.0.finished() {
        next_state.set(GameState::InGame);
    }
}

pub fn initialize_pacman_lives(mut lives: ResMut<PacManLives>) {
    lives.0 = 3;
    println!("Starting a new game with 3 lives")
}

pub fn setup_game_over(
    mut commands: Commands,
    query: Query<
        Entity,
        Or<(
            With<Sprite>,
            With<Ghost>,
            With<MapNode>,
            With<Pellet>,
            With<Fruit>,
        )>,
    >,
    mut node_group: ResMut<NodeGroup>,
    mut score: ResMut<Score>,
    mut ghosts: ResMut<GhostGroup>,
    mut level: ResMut<GameLevel>,
    mut ghost_timers: ResMut<GhostReleaseTimers>,
    mut maze: ResMut<Maze>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }

    node_group.node_list.clear();
    score.0 = 0;
    ghosts.ghost_list.clear();
    level.0 = 1;
    ghost_timers.timers.clear();
    maze.grid.clear();
}

pub fn setup_new_level_state(
    mut commands: Commands,
    query: Query<
        Entity,
        Or<(
            With<Sprite>,
            With<Pacman>,
            With<Ghost>,
            With<MapNode>,
            With<Pellet>,
            With<Fruit>,
        )>,
    >,
    mut node_group: ResMut<NodeGroup>,
    mut ghosts: ResMut<GhostGroup>,
    mut level: ResMut<GameLevel>,
    mut ghost_timers: ResMut<GhostReleaseTimers>,
    mut maze: ResMut<Maze>,
) {
    level.0 += 1;

    for entity in &query {
        commands.entity(entity).despawn();
    }

    node_group.node_list.clear();
    ghosts.ghost_list.clear();
    ghost_timers.timers.clear();
    maze.grid.clear();

}

// This system animates sprites based on their SpriteAnimation component
// It loops through the frames of the animation and updates the sprite's texture atlas index
pub fn animate_sprite_system(
    time: Res<Time>,
    mut query: Query<(&mut Sprite, &mut SpriteAnimation)>,
    // mut trigger_writer: EventWriter<TriggerAnimationEvent>,
) {
    for (mut sprite, mut anim) in &mut query {
        if anim.finished {
            continue;
        }
        anim.timer.tick(time.delta());
        if anim.timer.just_finished() {
            anim.current_frame += 1;
            if anim.current_frame >= anim.frames {
                if anim.looping {
                    anim.current_frame = 0;
                } else {
                    anim.finished = true;
                    // If there's a next animation clip, switch to it
                    // [TODO] Right now, it does it just resets but doesnt change
                    // if let Some(next_clip) = &anim.next {
                    //     // anim.finished = false;
                    //     // anim.current_frame = 0;
                    //     // anim.looping = true;
                    // }
                    continue;
                }
            }
            if let Some(texture_atlas) = sprite.texture_atlas.as_mut() {
                texture_atlas.index = anim.current_frame;
            }
        }
    }
}

// This system transitions to the next animation if the current one is finished
pub fn transition_to_next_animation(
    // mut commands: Commands,
    mut query: Query<(Entity, &mut SpriteAnimation)>,
    mut trigger_writer: EventWriter<TriggerAnimationEvent>,
) {
    for (entity, mut anim) in &mut query {
        if anim.finished {
            if let Some(next_clip) = anim.next.take() {
                anim.finished = false;

                trigger_writer.write(TriggerAnimationEvent {
                    entity,
                    clip: next_clip,
                    looping: true,
                    frames: 4,
                    frame_duration: 0.15,
                    revert_to: None,
                });
            }
        }
    }
}

// This system listens for TriggerAnimationEvent and updates the SpriteAnimation component accordingly
pub fn trigger_animation_event_system(
    // mut commands: Commands,
    mut events: EventReader<TriggerAnimationEvent>,
    mut query: Query<(Entity, &mut SpriteAnimation, &mut Sprite)>,
    ghost_query: Query<&Ghost>,
    fruit_query: Query<&Fruit>,
    animation_library: Res<AnimationLibrary>,
    game_level: Res<GameLevel>,
    game_state: Res<State<GameState>>,
) {
    for event in events.read() {
        
        if let Ok((entity, mut anim, mut sprite)) = query.get_mut(event.entity) {
            let name = if let Ok(ghost) = ghost_query.get(entity) {
                match ghost.mode {
                    GhostMode::Scatter | GhostMode::Chase=> ghost.name.clone(),
                    GhostMode::Spawn => "spawn".to_string(),
                    GhostMode::Freight => "freight".to_string(),
                    // _ => ghost.name.clone()
                }
            } else if let Ok(_fruit) = fruit_query.get(entity) {
                format!("fruit_{}", game_level.0.to_string())
            } else if *game_state.get() == GameState::Death {
                "pacman_death".to_string()
            } else {
                "pacman".to_string()
            };

            if *game_state.get() == GameState::Death {println!("Trying to Trigger Death Anim");}

            let key = (name, event.clip.clone());

            if let Some(new_atlas) = animation_library.atlas_layouts.get(&key) {
                if let Some(new_image) = animation_library.images.get(&key) {
                    sprite.image = new_image.clone();

                    if let Some(texture_atlas) = sprite.texture_atlas.as_mut() {
                        texture_atlas.layout = new_atlas.clone();
                        texture_atlas.index = 0;
                    }

                    *anim = SpriteAnimation {
                        frames: event.frames,
                        current_frame: 0,
                        timer: Timer::from_seconds(event.frame_duration, TimerMode::Repeating),
                        looping: event.looping,
                        finished: false,
                        next: event.revert_to.clone(),
                    };
                }
            }
        } else {
            // println!("No animation found for entity: {:?}", event.entity);
        }
    }
}

pub fn trigger_pacman_death_animation(
    pacman_query: Query<Entity, With<Pacman>>,
    mut trigger_writer: EventWriter<TriggerAnimationEvent>,
) {
    if let Ok(pacman_entity) = pacman_query.single() {
        println!("Triggering Pac-Man death animation...");

        trigger_writer.write(TriggerAnimationEvent {
            entity: pacman_entity,
            clip: AnimationClip::Idle,
            looping: false,
            frames: 8,
            frame_duration: 0.1,
            revert_to: None,
        });
    }
}

pub fn update_blinky_position_system(
    query: Query<&Ghost, With<Ghost>>,
    mut blinky_pos: ResMut<BlinkyPosition>,
) {
    if let Some(blinky) = query.iter().find(|g| g.ghost_type == GhostType::Blinky) {
        blinky_pos.0 = blinky.node_position;
        // println!("BlinkyPos: {:?}", blinky.node_position);
    }
}

pub fn setup_ghost_release_timers(mut commands: Commands) {
    let mut timers = HashMap::new();

    timers.insert(GhostType::Blinky, Timer::from_seconds(0.0, TimerMode::Once));  // Starts immediately
    timers.insert(GhostType::Pinky, Timer::from_seconds(3.0, TimerMode::Once));   // Leaves after 3s
    timers.insert(GhostType::Inky, Timer::from_seconds(7.0, TimerMode::Once));    // Leaves after 7s
    timers.insert(GhostType::Clyde, Timer::from_seconds(12.0, TimerMode::Once));  // Leaves after 12s

    commands.insert_resource(GhostReleaseTimers { timers });
}

//// Utilities - Enums, Structs, etc. ////

// Define directions and their opposites to support node spawning and movement systems
#[derive(Hash, PartialEq, Eq, Clone, Copy, Debug)]
pub enum PacManDirection {
    Up,
    Down,
    Left,
    Right,
    Stop,
}

impl PacManDirection {
    pub fn opposite(&self) -> PacManDirection {
        match *self {
            PacManDirection::Up => PacManDirection::Down,
            PacManDirection::Down => PacManDirection::Up,
            PacManDirection::Left => PacManDirection::Right,
            PacManDirection::Right => PacManDirection::Left,
            PacManDirection::Stop => PacManDirection::Stop,
        }
    }
}

pub fn find_opposite_portal(current_node: &MapNode) -> Option<Vec2> {
    let x = current_node.position.x;
    let y = current_node.position.y;

    // println!("Current Node X,Y {},{}",x,y);

    let opposite_position = if x == LEFT_BOUND {
        Vec2::new(RIGHT_BOUND, y)
    } else if x == RIGHT_BOUND {
        Vec2::new(LEFT_BOUND, y)
    } else if y == TOP_BOUND {
        Vec2::new(x, BOTTOM_BOUND)
    } else if y == BOTTOM_BOUND {
        Vec2::new(x, TOP_BOUND)
    } else {
        return None; // Not a portal node
    };

    Some(opposite_position)
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum GhostMode {
    Scatter,
    Chase,
    Freight,
    Spawn,
    // Ambush,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum FruitMode {
    WaitingToSpawn,
    OnTheRun,
}

// This event is used to trigger an animation on a specific entity
#[derive(Event)]
pub struct TriggerAnimationEvent {
    pub entity: Entity,
    pub clip: AnimationClip,
    pub looping: bool,
    pub frames: usize,
    pub frame_duration: f32,
    pub revert_to: Option<AnimationClip>,
}

pub fn find_nearest_valid_node(
    desired: (usize, usize),
    node_list: &HashMap<(usize, usize), Entity>
) -> (usize, usize) {
    if node_list.contains_key(&desired) {
        return desired;
    }

    node_list
        .keys()
        .min_by_key(|&&(x, y)| {
            ((x as isize - desired.0 as isize).abs()
                + (y as isize - desired.1 as isize).abs()) as i32
        })
        .copied()
        .unwrap_or(desired) // fallback to desired to avoid weird default
}

// Maze Rendering
#[derive(Resource)]
pub struct MazeTextures {
    pub wall_v: Handle<Image>,
}

pub fn load_maze_textures(
    mut commands: Commands, 
    asset_server: Res<AssetServer>
) {
    commands.insert_resource(MazeTextures {
        wall_v: asset_server.load("mazes/wall_v_1.png"),
    });
}

pub fn render_maze_system(
    mut commands: Commands,
    maze: Res<Maze>,
    textures: Res<MazeTextures>,
) {

    for ((x, y), cell) in maze.grid.iter() {
        let world_x = (*x as f32 * TILE_SIZE) + X_OFFSET;
        let world_y = -(*y as f32 * TILE_SIZE) + Y_OFFSET;

        // let grid_x = ((self.scatter_target.x - X_OFFSET) / TILE_SIZE) as usize;
        // let grid_y = ((self.scatter_target.y - Y_OFFSET) / -TILE_SIZE) as usize;

        let texture = match cell {
            MazeCell::Empty => &textures.wall_v,
            | MazeCell::GhostHomeNode
            | MazeCell::GhostHomeBlock => &textures.wall_v,
            _ => continue
        };

        commands.spawn((
            Sprite {
                image: texture.clone(),
                custom_size: Some(Vec2::splat(TILE_SIZE)),
                ..Default::default()
            },
            Transform::from_translation(Vec3::new(world_x, world_y, 0.0)),
        ));
    }
}

//// Application ////
pub fn main() {
    App::new()
        // Default Plugins and Config
        .add_plugins((DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: (SCREEN_WIDTH, SCREEN_HEIGHT).into(),
                    title: "PacMan".into(),
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),))
        // Resources
        .insert_resource(NodeGroup::new())
        .insert_resource(Score::default())
        .insert_resource(GhostGroup::new())
        .insert_resource(FruitSpawnTimer {
            timer: Timer::from_seconds(30.0, TimerMode::Repeating),
        })
        .insert_resource(FruitSpawnLocation(Vec2::new(-184.0, 16.0)))
        .insert_resource(GameLevel(1))
        .insert_resource(PacManLives(1))
        .insert_resource(BlinkyPosition::default())
        .init_resource::<AnimationLibrary>() // Initialize the AnimationLibrary resource
        .add_event::<TriggerAnimationEvent>() // Add the TriggerAnimationEvent
        // States
        .init_state::<GameState>()
        // Systems - Startup
        .add_systems(Startup, camera_setup)
        .add_systems(
            OnEnter(GameState::NewGame),
            (
                // Setup the map
                load_maze,
                maze_to_nodes,
                assign_neighbors,
                identify_portal_nodes,
                load_maze_textures,
                render_maze_system,
                render_nodes_as_quads,
                // Spawn Sprites
                render_pellets,
                Pacman::spawn_pacman,
                // Spawn Ghosts
                setup_ghost_release_timers,
                establish_ghost_group,
                render_ghosts,
                Ghost::initialize_ghost_movement,
            )
                .chain(),
        )
        //
        .add_systems(OnEnter(GameState::Pause), (setup_pause_menu_instructions,))
        .add_systems(
            Update,
            (pause_input_system).run_if(in_state(GameState::Pause)),
        )
        .add_systems(OnExit(GameState::Pause), (despawn_menus::<OnPauseScreen>,))
        //
        .add_systems(
            OnEnter(GameState::NewGame),
            (setup_pause_menu_instructions,),
        )
        .add_systems(
            Update,
            (pause_input_system).run_if(in_state(GameState::NewGame)),
        )
        .add_systems(
            OnExit(GameState::NewGame),
            (despawn_menus::<OnPauseScreen>, initialize_pacman_lives),
        )
        // Death
        .add_systems(OnEnter(GameState::Death), (trigger_pacman_death_animation, setup_death_state).chain())
        .add_systems(Update, animate_sprite_system.run_if(in_state(GameState::Death)))
        .add_systems(Update, trigger_animation_event_system.run_if(in_state(GameState::Death)))
        .add_systems(Update, tick_death_timer.run_if(in_state(GameState::Death)))
        .add_systems(
            OnExit(GameState::Death),
            (
                despawn_pacman,
                Pacman::spawn_pacman,
                // Spawn Ghosts
                setup_ghost_release_timers,
                establish_ghost_group,
                render_ghosts,
                Ghost::initialize_ghost_movement,
            )
                .chain(),
        )
        // New Level
        .add_systems(OnEnter(GameState::WonLevel), (setup_new_level_state, setup_pause_menu_instructions).chain())
        .add_systems(Update,(pause_input_system).run_if(in_state(GameState::WonLevel)))
        .add_systems(
            OnExit(GameState::WonLevel),
            (
                    despawn_menus::<OnPauseScreen>,
                    despawn_pacman,
                    load_maze,
                    maze_to_nodes,
                    assign_neighbors,
                    identify_portal_nodes,
                    // render_nodes_as_quads,
                    render_pellets,
                    //
                    Pacman::spawn_pacman,
                    // Spawn Ghosts
                    setup_ghost_release_timers,
                    establish_ghost_group,
                    render_ghosts,
                    Ghost::initialize_ghost_movement,
            ).chain(),
        )
        // Game Over
        .add_systems(
            OnEnter(GameState::GameOver),
            (setup_pause_menu_instructions,),
        )
        .add_systems(
            Update,
            (pause_input_system).run_if(in_state(GameState::GameOver)),
        )
        .add_systems(OnExit(GameState::GameOver), (despawn_pacman, setup_game_over).chain())
        // Systems - Update
        .add_systems(
            Update,
            (
                pacman_input_system,
                pacman_node_based_movement_system,
                pellet_collision_system,
                power_pellet_flash_system,
                ghost_mode_transition_system,
                update_blinky_position_system,
                ghost_movement_system.after(update_blinky_position_system),
                ghost_collision_system,
                fruit_spawn_system,
                fruit_despawn_system,
                fruit_collision_system,
                pause_input_system,
                animate_sprite_system, // Broader system for animating sprites (i.e. looping through atlas frames)
                transition_to_next_animation, // System to transition to the next animation based on the current state
                trigger_animation_event_system, // System for triggering animation events and (potentially) changing the atlas
            )
                .run_if(in_state(GameState::InGame)),
        )
        .run();
}
