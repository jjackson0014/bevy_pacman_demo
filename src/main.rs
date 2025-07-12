//// Crates ////
use bevy::prelude::*;
use std::collections::HashMap;
use std::io;
use std::fs::File;
use std::io::BufRead;

//// Constants ////
// Window
pub const TILE_SIZE: f32 = 16.0;
pub const SCREEN_WIDTH: f32 = 464.0;
pub const SCREEN_HEIGHT: f32 = 512.0;
pub const X_OFFSET: f32 = -SCREEN_WIDTH / 2.0 + TILE_SIZE;
pub const Y_OFFSET: f32 = SCREEN_HEIGHT / 2.0 - TILE_SIZE;
pub const LEFT_BOUND: f32 = (-SCREEN_WIDTH / 2.0) + 16.0;
pub const TOP_BOUND: f32 = (SCREEN_HEIGHT / 2.0) - 16.0;
pub const RIGHT_BOUND: f32 = (SCREEN_WIDTH / 2.0) - 16.0;
pub const BOTTOM_BOUND: f32 = (-SCREEN_HEIGHT / 2.0) + 16.0;

// Colors
pub const BLACK: Color = Color::srgb(0.0, 0.0, 0.0);
pub const YELLOW: Color = Color::srgb(1.0, 1.0, 0.0);
pub const WHITE: Color = Color::srgb(1.0, 1.0, 1.0);
pub const RED: Color = Color::srgb(1.0, 0.0, 0.0);
pub const BLUE: Color = Color::srgb(0.0, 0.0, 1.0);
pub const PINK: Color = Color::srgb(1.0, 0.75,0.80);
pub const GRAY: Color = Color::srgb(0.75, 0.75,0.75);
pub const TEAL: Color = Color::srgb(100.0,255.0,255.0);
pub const ORANGE: Color = Color::srgb(230.0,190.0,40.0);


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
    ) -> Self { Pacman {
        node_position,
        speed: 100.0,
        current_node,
        node_direction: PacManDirection::Stop,
        target_node: None,
        queued_direction,
    }}

    // Spawn pacman on the screen
    pub fn spawn_pacman(
        mut commands: Commands,
        node_query: Query<(Entity, &MapNode)>,
    ) {
        let spawn_node_position = Vec2::new(-200.0, 112.0);
        
        if let Some((node_entity, node)) = node_query
            .iter()
            .find(|(_, map_node)| map_node.position == spawn_node_position)
        {
            let spawn_node_position = node.position;
            println!("Pacman spawned on node: {:?}", spawn_node_position);
            commands.spawn((
                Pacman::new(spawn_node_position, node_entity, None),
                Sprite {
                        color: YELLOW,
                        custom_size: Some(Vec2::splat(TILE_SIZE * 0.8)),
                        ..Default::default()
                },
                Transform::from_translation(Vec3::new(spawn_node_position.x, spawn_node_position.y, 1.0)),
            ));
        } else {
            println!("Couldn't find spawn node for pacman");
        }
    }

    // Check if a given direction is valid (i.e., there's a neighbor in that direction)
    pub fn valid_direction(&self, direction: PacManDirection, node_query: &Query<&MapNode>) -> bool {
        if let Ok(node) = node_query.get(self.current_node) {
            // Check if there is a neighbor for the direction and it is not None
            if let Some(neighbor) = node.neighbors.get(&direction) {
                return neighbor.is_some();
            }
        }
        false
    }

    // Get the new target node in a specified direction, or return the current node if invalid
    pub fn get_new_target(&self, direction: PacManDirection, node_query: &Query<&MapNode>) -> Entity {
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
            if let Some(target) = self.target_node{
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
        if let Ok(target_node) = node_query.get(self.get_new_target(self.node_direction, node_query)) {
            if let Ok(current_node) = node_query.get(self.current_node) {
                // Vector from current node to target node and from current node to Pac-Man
                let vec_to_target = target_node.position - current_node.position;
                let vec_to_pacman = Vec2::new(transform.translation.x, transform.translation.y) - current_node.position;
                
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

        let base_points = if is_power {50} else {10};

        let flash_time = if is_power {0.2} else {0.0};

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

#[derive(Component)]
pub struct Ghost{
    pub spawn_node_position: Vec2,
    pub node_position: Vec2,
    pub speed: f32,
    pub node_direction: PacManDirection,  // Up Right Down Left for Node Movement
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
}

/// Resources ////

// MazeCell - Cell Types for the maze
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MazeCell {
    Empty,
    Node,
    Path {has_pellet: bool},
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
    pub fn new() -> io::Result<Self> {
        Self::read_map("assets/mazes/maze1.txt")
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
                    "+" => MazeCell::Node,
                    "n" => MazeCell::Node,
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

    pub fn setup_nodes(
        &mut self, 
        mut commands: Commands, 
        maze: Res<Maze>
    ) {

        // let mut nodes = HashMap::new(); // Store nodes by (x, y) positions

        // Create nodes for each `MazeCell::Node` or `MazeCell::PowerPellet`
        for (&(x, y), &cell) in maze.grid.iter() {
            if matches!(cell, MazeCell::Node | MazeCell::PowerPellet) {
                let x_position = x as f32 * TILE_SIZE + X_OFFSET;
                let y_position = -(y as f32 * TILE_SIZE) + Y_OFFSET;
                
                let node_entity = commands.spawn(MapNode::new(x_position, y_position)).id();
                self.node_list.insert((x, y), node_entity);
                println!("Node ({x_position},{y_position}): {:?})", node_entity);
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

/// Systems ////

// System to spawn a default camera
pub fn camera_setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
    ));
}

// System to load the maze text file and store is as a hashmap of maze cells
pub fn load_maze(mut commands: Commands) {
    match Maze::new() {
        Ok(maze) => commands.insert_resource(maze),
        Err(e) => eprintln!("Failed to load maze: {}", e),
    }
}

// System to create traversal Nodes
pub fn maze_to_nodes(
    mut commands: Commands,
    mut node_group: ResMut<NodeGroup>,
    maze: Res<Maze>,
) {
    node_group.setup_nodes(commands, maze);
}

// System to assign neighbors to MapNodes
pub fn find_next_node(
    start_x: usize,
    start_y: usize,
    dx: isize,
    dy: isize,
    maze: &Maze,
    nodes: &HashMap<(usize, usize), Entity>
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
            Some(MazeCell::Node) | Some(MazeCell::Path { has_pellet: _ }) | 
            Some(MazeCell::PowerPellet) | Some(MazeCell::GhostHomeNode) |
            Some(MazeCell::GhostHomeGate) | Some(MazeCell::GhostHomePath) => {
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
                node.neighbors.insert(PacManDirection::Up, Some(up_neighbor));
            }
            if let Some(down_neighbor) = find_next_node(x, y, 0, 1, &maze, &map_nodes.node_list) {
                node.neighbors.insert(PacManDirection::Down, Some(down_neighbor));
            }
            if let Some(left_neighbor) = find_next_node(x, y, -1, 0, &maze, &map_nodes.node_list) {
                node.neighbors.insert(PacManDirection::Left, Some(left_neighbor));
            }
            if let Some(right_neighbor) = find_next_node(x, y, 1, 0, &maze, &map_nodes.node_list) {
                node.neighbors.insert(PacManDirection::Right, Some(right_neighbor));
            }
        }
    }
}

pub fn identify_portal_nodes (
    map_nodes: Res<NodeGroup>,
    mut query: Query<&mut MapNode>,
) {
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

pub fn render_nodes_as_quads(
    mut commands: Commands,
    query: Query<(Entity, &MapNode)>,
) {
    for (entity, node) in query.iter() {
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
    mut pacman_query: Query<&mut Pacman>,
    node_query: Query<&MapNode>,
) {
    for mut pacman in pacman_query.iter_mut() {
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
            // If Pac-Man is currently stopped, start moving in the new direction
            if pacman.node_direction == PacManDirection::Stop {
                pacman.set_direction_and_target(direction, &node_query, false);
                pacman.queued_direction = None; // Clear the queue since we're starting immediately
                // println!("New Direction: {:?}", pacman.node_direction);
            // Reverse
            } else if pacman.node_direction.opposite() == direction {
                pacman.set_direction_and_target(direction, &node_query, true);
                pacman.queued_direction = None;
                // println!("Reverse Input Detected{:?}", pacman.node_direction);
            } else {
                // Otherwise, queue the new direction to apply at the next node
                pacman.queued_direction = Some(direction);
            }
        } else {
            let old_direction = pacman.node_direction;
            pacman.set_direction_and_target(old_direction, &node_query, false);
        }
    }
}

// Pac-Man Node Movement System
pub fn pacman_node_based_movement_system(
    time: Res<Time>, 
    mut pacman_query: Query<(&mut Pacman, &mut Transform)>,
    node_query: Query<&MapNode>,
    node_group: Res<NodeGroup>, // Adding NodeGroup here to access `node_list`
) {
    for (mut pacman, mut transform) in pacman_query.iter_mut() {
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
        let new_position = Vec2::new(transform.translation.x, transform.translation.y) + delta_movement;
        transform.translation = Vec3::new(new_position.x, new_position.y, transform.translation.z);
        
        // Check if Pac-Man has overshot or reached the target node
        if pacman.overshot_target(&transform, &node_query) {
            // println!("overshot target");
            if let Some(target_node) = pacman.target_node {
                // Align Pac-Man exactly to the node's position
                if let Ok(node) = node_query.get(target_node) {
                    transform.translation = Vec3::new(node.position.x, node.position.y, transform.translation.z);
                    pacman.current_node = target_node;
                    // println!("Current Node Neighbors {:?}", node.neighbors);
                    pacman.node_position = node.position;

                    // Check if the node is a portal
                    if node.is_portal {
                        
                        println!("Arrived at Portal");
                        let grid_x = ((node.position.x + X_OFFSET) / TILE_SIZE) as usize;
                        let grid_y = ((node.position.y - Y_OFFSET) / TILE_SIZE) as usize;

                        println!("Current Node: {:?}", pacman.node_position);
                        
                        if let Some(opposite_position) = find_opposite_portal(&node) {

                            println!("Ran exit finding function");
                            
                            let opp_grid_x = ((opposite_position.x - X_OFFSET) / TILE_SIZE) as usize;
                            let opp_grid_y = ((opposite_position.y - Y_OFFSET) / -TILE_SIZE) as usize;
                            println!("Came up with Opposite Node x, y: {},{}",opp_grid_x,opp_grid_y);
                            println!("Opposite Node Found: {:?}", node_group.node_list.get(&(opp_grid_x as usize, opp_grid_y as usize)));
                            
                            if let Some(&opposite_entity) = node_group.node_list.get(&(opp_grid_x as usize, opp_grid_y as usize)) {
                                println!("Found opposite portal");
                                // Transport Pac-Man to the opposite portal node
                                if let Ok(opposite_node) = node_query.get(opposite_entity) {
                                    transform.translation = Vec3::new(opposite_node.position.x, opposite_node.position.y, transform.translation.z);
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
                            pacman.set_direction_and_target(queued_direction, &node_query, false);
                            pacman.queued_direction = None;
                        }
                    }
                }
            }
        }/* else {
            println!("Pacman has not overshot target");
        }*/
    }
}

pub fn render_pellets(
    mut commands: Commands,
    maze: Res<Maze>,
) {
    for (&(x, y), &cell) in maze.grid.iter() {
        if let Some(pellet) = match cell {
            MazeCell::Path { has_pellet: true } => Some(Pellet::new(false)),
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
                    2.0,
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
    // mut ghost_query: Query<&mut Ghost>,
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
                score.0 += pellet.base_points;
                println!("Pellet collected! New score: {}", score.0);

                // Start Freight Mode if the pellet was a power pellet
                // if pellet.is_power {
                //     for mut ghost in ghost_query.iter_mut() {
                //         ghost.set_freight_mode();
                //     }
                // }
            }
        }
    }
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

pub fn find_opposite_portal(
    current_node: &MapNode,
) -> Option<Vec2> {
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


//// Application ////
pub fn main() {
    App::new()
        // Default Plugins and Config
        .add_plugins((
            DefaultPlugins
                .set(
                    WindowPlugin {
                        primary_window: Some(Window {
                            resolution: (SCREEN_WIDTH, SCREEN_HEIGHT).into(),
                            title: "PacMan".into(),
                            ..default()
                        }),
                        ..default()
                    },
                )
                .set(ImagePlugin::default_nearest()),
        ))
        // Resources
        // .insert_resource(Map::new())
        .insert_resource(NodeGroup::new())
        .insert_resource(Score::default())
        // States
        // Systems - Startup
        .add_systems(Startup, (
            camera_setup,
            // Setup the map
            load_maze,
            maze_to_nodes,
            assign_neighbors,
            identify_portal_nodes,
            render_nodes_as_quads,
            // Spawn Sprites
            render_pellets,
            Pacman::spawn_pacman,
        ).chain())
        // Systems - Update
        .add_systems(Update, (
            pacman_input_system,
            pacman_node_based_movement_system,
            pellet_collision_system,
            power_pellet_flash_system,
        ))
        .run();
}