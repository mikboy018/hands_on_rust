use crate::prelude::*;
const NUM_TILES: usize = (SCREEN_WIDTH * SCREEN_HEIGHT) as usize;

#[derive(Copy,Clone,PartialEq)]
pub enum TileType {
    Wall,
    Floor,
}

pub struct Map {
    pub tiles: Vec<TileType>,
}

/// Gets map index coordinates.
/// 
/// **NOTE: It is recommended to use `try_idx` for error checking**
/// 
/// # Example
/// 
/// ```
/// let &idx = map_idx(Point::new(1,2));
/// ```
pub fn map_idx(x: i32, y: i32) -> usize {
    ((y * SCREEN_WIDTH) + x) as usize
}

impl Map {

/// Build a new map, default tile is floor
/// 
/// # Example
/// 
/// ```
/// map: Map::new()
/// ```
pub fn new() -> Self {
    Self {
        tiles: vec![TileType::Floor; NUM_TILES],
    }
}

/// Render the map to screen
/// 
/// # Example
/// 
/// ```
/// ctx: &mut BTerm
/// map.render(ctx: BTerm);
/// ```
pub fn render(&self, ctx: &mut BTerm, camera: &Camera){
    // Render to layer 0
    ctx.set_active_console(0);
    for y in camera.top_y .. camera.bottom_y {
        for x in camera.left_x .. camera.right_x {
            if self.in_bounds(Point::new(x,y)){
                let idx = map_idx(x,y);
            
                match self.tiles[idx] {
                    TileType::Floor => {
                        ctx.set(
                            x-camera.left_x,
                            y-camera.top_y,
                            WHITE,
                            BLACK,
                            to_cp437('.')
                        );
                    }
                    TileType::Wall => {
                        ctx.set(
                            x-camera.left_x,
                            y-camera.top_y,
                            WHITE,
                            BLACK,
                            to_cp437('#')
                        );
                    }
                }
            }
        }
    }
}

/// Check if a point is in-bounds on the map
/// 
/// # Examples
/// 
/// ```
/// if(map.in_bounds(Point::new(1,2))){
///     println!("In bounds");
/// } else {
///     println!("Out of bounds");
/// }
/// ```
pub fn in_bounds(&self, point : Point) -> bool {
    point.x >= 0 && point.x < SCREEN_WIDTH
        && point.y >=0 && point.y < SCREEN_HEIGHT
}

/// Check if a point is an enter-able tile
/// 
/// # Examples
/// 
/// ```
/// if(map.can_enter_tile(Point::new(1,2))){
///     println!("Can enter");
/// } else {
///     println!("Can not enter")
/// }
/// ```
pub fn can_enter_tile(&self, point : Point) -> bool {
    self.in_bounds(point) &&
        self.tiles[map_idx(point.x,point.y)]==TileType::Floor
}

/// Determines the tile's index coordinates. If OOB, returns None
/// 
/// # Example
/// 
/// ```
/// let &idx = map.try_idx(Point::new(1,2));
/// ```
/// 
pub fn try_idx(&self, point : Point) -> Option<usize> {    
    if !self.in_bounds(point) {
        None
    } else {
        Some(map_idx(point.x,point.y))
    }
}
}