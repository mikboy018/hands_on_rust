use crate::{map_builder::{automata::CellularAutomataArchitect, drunkard::DrunkardsWalkArchitect, rooms::RoomArchitect, themes::{DungeonTheme, ForestTheme}}, prelude::*};
mod empty;
mod rooms;
mod automata;
mod drunkard;
mod prefab;
mod themes;
use prefab::apply_prefab;

trait MapArchitect {
    fn new(&mut self, rng: &mut RandomNumberGenerator)->MapBuilder;
}

pub trait MapTheme : Sync + Send {
    fn tile_to_render(&self, tile_type: TileType) -> FontCharType;
}

const NUM_ROOMS: usize = 20;

pub struct MapBuilder {
    pub map : Map,
    pub rooms : Vec<Rect>,
    pub monster_spawns : Vec<Point>,
    pub player_start : Point,
    pub amulet_start : Point,
    pub theme : Box<dyn MapTheme>
}

impl MapBuilder {
    /// Make a new Map
    /// 
    /// # Example
    /// 
    /// ```
    /// rng: &mut RandomNumberGenerator;
    /// mapbuilder: MapBuilder::new(rng);
    /// ```
    /*
    pub fn new(rng: &mut RandomNumberGenerator) -> Self {
        let mut mb = MapBuilder {
            map: Map::new(),
            rooms: Vec::new(),
            player_start : Point::zero(),
            amulet_start : Point::zero()
        };
        mb.fill(TileType::Wall);
        mb.build_random_rooms(rng);
        mb.build_corridors(rng);
        mb.player_start = mb.rooms[0].center();
        let dijkstra_map = DijkstraMap::new(
            SCREEN_WIDTH, 
            SCREEN_HEIGHT, 
            &vec![mb.map.point2d_to_index(mb.player_start)], 
            &mb.map, 1024.0);
        const UNREACHABLE : &f32 = &f32::MAX;
        mb.amulet_start = mb.map.index_to_point2d(
            dijkstra_map.map
                .iter()
                .enumerate()
                .filter(|(_,dist)| * dist < UNREACHABLE)
                .max_by(|a,b| a.1.partial_cmp(b.1).unwrap())
                .unwrap().0
        );        
        mb
    }*/
    /*
    pub fn new(rng: &mut RandomNumberGenerator) -> Self {
        //let mut architect = EmptyArchitect{};
        let mut architect = RoomArchitect{};
        architect.new(rng)
    }*/
    /*
    pub fn new(rng: &mut RandomNumberGenerator)->Self {
        let mut architect = CellularAutomataArchitect{};
        architect.new(rng)
    }*/
    /*pub fn new(rng: &mut RandomNumberGenerator)->Self {
        let mut architect = DrunkardsWalkArchitect{};
        architect.new(rng)
    }*/
    pub fn new(rng: &mut RandomNumberGenerator)->Self {
        let mut architect : Box<dyn MapArchitect> = match rng.range(0,3) {
            0 => Box::new(DrunkardsWalkArchitect{}),
            1 => Box::new(RoomArchitect{}),
            _ => Box::new(CellularAutomataArchitect{})
        };
        let mut mb = architect.new(rng);
        apply_prefab(&mut mb, rng);
        mb.theme = match rng.range(0,2){
            0 => DungeonTheme::new(),
            _ => ForestTheme::new()
        };
        mb
    }
    /// Make all tiles the TileType Specified
    /// 
    /// # Example
    /// 
    /// ```
    /// mapbuilder.fill(TileType::wall)
    /// ```
    fn fill(&mut self, tile : TileType) {
        self.map.tiles.iter_mut().for_each(|t| * t = tile);
    }

    fn find_most_distant(&self) -> Point {
        let dijkstra_map = DijkstraMap::new(
            SCREEN_HEIGHT, SCREEN_WIDTH,
            &vec![self.map.point2d_to_index(self.player_start)],
            &self.map,
            1024.0
        );
        const UNREACHABLE : &f32 = &f32::MAX;
        self.map.index_to_point2d(
            dijkstra_map.map
                .iter()
                .enumerate()
                .filter(|(_,dist)| *dist < UNREACHABLE)
                .max_by(|a,b| a.1.partial_cmp(b.1).unwrap())
                .unwrap().0
        )
    }

    /// Build a list of non-overlapping rooms
    /// 
    /// # Example
    /// 
    /// ```
    /// rng: &mut RandomNumberGenerator;
    /// mapbuilder.build_random_rooms(rng);
    /// ```
    fn build_random_rooms(&mut self, rng : &mut RandomNumberGenerator){
        while self.rooms.len() < NUM_ROOMS {
            let room = Rect::with_size(
                rng.range(1,SCREEN_WIDTH-10), 
                rng.range(1, SCREEN_HEIGHT-10),
                rng.range(2,10),
                rng.range(2,10),
            );
            let mut overlap = false;
            for r in self.rooms.iter() {
                if r.intersect(&room) {
                    overlap = true;
                }
            }
            if !overlap {
                room.for_each(|p| {
                    if p.x > 0 && p.x < SCREEN_WIDTH && p.y > 0 && p.y < SCREEN_HEIGHT {
                        let idx = map_idx(p.x,p.y);
                        self.map.tiles[idx] = TileType::Floor;
                    }
                });

                self.rooms.push(room)
            }
        }
    }
    /// Make a vertical tunnel
    /// 
    /// # Example
    /// 
    /// ```
    /// mapbuilder.apply_vertical_tunnel(4,8,4);
    /// ```
    fn apply_vertical_tunnel(&mut self, y1:i32, y2:i32, x:i32){
        use std::cmp::{min,max};
        for y in min(y1,y2) ..=max(y1,y2){
            // If in-bounds
            if let Some(idx) = self.map.try_idx(Point::new(x,y)) {
                // Set tile as Floor
                self.map.tiles[idx as usize] = TileType::Floor;
            }
        }
    }
    /// Make a horizontal tunnel
    /// 
    /// # Example
    /// 
    /// ```
    /// mapbuilder.apply_horizontal_tunnel(4,8,4);
    /// ```
    fn apply_horizontal_tunnel(&mut self, x1:i32, x2:i32, y:i32){
        use std::cmp::{min,max};
        for x in min(x1,x2) ..= max(x1,x2) {
            // If in-bounds
            if let Some(idx) = self.map.try_idx(Point::new(x,y)) {
                // Set tile as floor
                self.map.tiles[idx as usize] = TileType::Floor;
            }
        }
    }
    /// Builds corridors between rooms
    /// 
    /// # Example
    /// 
    /// ```
    /// rng: &mut RandomNumberGenerator;
    /// mapbuilder.build_corridors(rng);
    /// ```
    fn build_corridors(&mut self, rng: &mut RandomNumberGenerator){
        let mut rooms = self.rooms.clone();
        // Using the vector to sort rectangles by center. Frankly, this is nicer looking than it is useful...
        // Sorting by center().x, allows for shorter corridors/corridors that don't overlap
        rooms.sort_by(|a,b| a.center().x.cmp(&b.center().x));
        // Iterators allow for enumerate to count the items in the iterator
        for(i, room) in rooms.iter().enumerate().skip(1) {
            let prev = rooms[i-1].center();
            let new = room.center();
            // Apply some RNG to decide how to draw the tunnel horiz->vert or vert->horiz
            if rng.range(0,2) == 1 {
                self.apply_horizontal_tunnel(prev.x,new.x,prev.y);
                self.apply_vertical_tunnel(prev.y,new.y,new.x);
            } else {
                self.apply_vertical_tunnel(prev.y, new.y, prev.x);
                self.apply_horizontal_tunnel(prev.x, new.x, new.y);
            }
        }
    }

    fn spawn_monsters(
        &self,
        start: &Point,
        rng: &mut RandomNumberGenerator
    ) -> Vec<Point> {
        const NUM_MONSTERS: usize = 50;
        let mut spawnable_tiles : Vec<Point> = self.map.tiles
            .iter()
            .enumerate()
            .filter(|(idx,t)|
                **t == TileType::Floor &&
                    DistanceAlg::Pythagoras.distance2d(*start,self.map.index_to_point2d(*idx)) > 10.0)
            .map(|(idx,_)| self.map.index_to_point2d(idx))
            .collect();

        let mut spawns = Vec::new();
        for _ in 0..NUM_MONSTERS {
            let target_index = rng.random_slice_index(&spawnable_tiles)
                .unwrap();
            spawns.push(spawnable_tiles[target_index].clone());
            spawnable_tiles.remove(target_index);
        }
        spawns    
    }

}

