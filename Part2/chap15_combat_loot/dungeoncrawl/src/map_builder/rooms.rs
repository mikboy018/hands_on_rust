use crate::prelude::*;

use super::MapArchitect;

pub struct RoomArchitect;

impl MapArchitect for RoomArchitect {
    fn new(&mut self, rng: &mut RandomNumberGenerator) -> MapBuilder {
        let mut mb = MapBuilder {
            map: Map::new(),
            rooms: Vec::new(),
            monster_spawns: Vec::new(),
            player_start : Point::zero(),
            amulet_start : Point::zero(),
            theme: super::themes::DungeonTheme::new()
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
        for room in mb.rooms.iter().skip(1) {
            mb.monster_spawns.push(room.center());
        }
        mb
    }

}