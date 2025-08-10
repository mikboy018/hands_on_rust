// No longer need, added to the prelude - use bracket_lib::prelude::*;
mod map;
//mod player;
mod map_builder;
mod camera;
mod components;
mod spawner;
mod systems;
mod turn_state;

mod prelude {
    pub use bracket_lib::prelude::*;
    pub use legion::*;
    pub use legion::world::SubWorld;
    pub use legion::systems::CommandBuffer;
    pub const SCREEN_WIDTH: i32 = 80;
    pub const SCREEN_HEIGHT: i32 = 50;
    pub const DISPLAY_WIDTH: i32 = SCREEN_WIDTH/2;
    pub const DISPLAY_HEIGHT: i32 = SCREEN_HEIGHT/2;
    pub use crate::map::*;
    pub use crate::map_builder::*;
    pub use crate::camera::*;
    pub use crate::components::*;
    pub use crate::spawner::*;
    pub use crate::systems::*;
    pub use crate::turn_state::*;
}

use prelude::*;

struct State {
    ecs: World,
    resources: Resources,
    input_systems: Schedule,
    player_systems: Schedule,
    monster_systems: Schedule
}

impl State {
    fn new() -> Self {
        let mut ecs = World::default();
        let mut resources = Resources::default();
        let mut rng = RandomNumberGenerator::new();
        let mut map_builder = MapBuilder::new(&mut rng);
        spawn_player(&mut ecs, map_builder.player_start);
        //spawn_amulet_of_yala(&mut ecs, map_builder.amulet_start);
        let exit_idx = map_builder.map.point2d_to_index(map_builder.amulet_start);
        map_builder.map.tiles[exit_idx] = TileType::Exit;
        //let first = map_builder.monster_spawns.iter().nth(0).unwrap();
        //spawn_magic_mapper(&mut ecs, *first);
        //map_builder.monster_spawns.remove(0); // Only spawn 1 map
        //map_builder.monster_spawns
        //    .iter()
        //    .for_each(|pos| spawn_entity_no_map(&mut ecs, &mut rng, *pos));
        spawn_level(&mut ecs, &mut rng, 0, &map_builder.monster_spawns);
        //map_builder.rooms
        //    .iter()
        //    .skip(1)
        //    .map(|r| r.center())
        //    .for_each(|pos| spawn_monster(&mut ecs, &mut rng, pos));
        resources.insert(map_builder.map);
        resources.insert(Camera::new(map_builder.player_start));
        resources.insert(TurnState::AwaitingInput);
        resources.insert(map_builder.theme);
        Self {
            ecs,
            resources,
            //systems: build_scheduler()
            input_systems: build_input_scheduler(),
            player_systems: build_player_scheduler(),
            monster_systems: build_monster_scheduler()
        }
    }
    fn game_over(&mut self, ctx: &mut BTerm){
        ctx.set_active_console(2);
        ctx.print_color_centered(2,RED,BLACK,"And now your quest has ended.");
        ctx.print_color_centered(4, WHITE, BLACK,
            "Slain by a monster, your hero's journey is over."
        );
        ctx.print_color_centered(5, WHITE, BLACK,
            "The Amulet of Yala remains unclaimed & no one is safe."
        );
        ctx.print_color_centered(8, YELLOW, BLACK,
            "Don't worry, you can try again with a new hero."
        );
        ctx.print_color_centered(9, GREEN, BLACK, 
            "Press 1 to Play Again"
        );

        if let Some(VirtualKeyCode::Key1) = ctx.key {
            self.reset_game_state();
        }
    }
    fn victory(&mut self, ctx: &mut BTerm){
        ctx.set_active_console(2);
        ctx.print_color_centered(2,GREEN,BLACK, "YOU HAVE WON!");
        ctx.print_color_centered(4, WHITE, BLACK, 
            "You put on the Amulet of Yala, feeling it's power course through your veins."
        );
        ctx.print_color_centered(5, WHITE, BLACK,
            "The town is saved, and you can return to normal life"
        );
        ctx.print_color_centered(6,YELLOW, BLACK, 
             "-OR-"
        );
        ctx.print_color_centered(7,GREEN,BLACK,
            "Press 1 to play again"
        );

        if let Some(VirtualKeyCode::Key1) = ctx.key {
            self.reset_game_state();
        }
    }
    fn reset_game_state(&mut self){
        self.ecs = World::default();
        self.resources = Resources::default();
        let mut rng = RandomNumberGenerator::new();
        let mut map_builder = MapBuilder::new(&mut rng);
        spawn_player(&mut self.ecs, map_builder.player_start);
        let map_level = 0;
        if map_level == 2 {
            spawn_amulet_of_yala(&mut self.ecs, map_builder.amulet_start);
        } else {
            let exit_idx = map_builder.map.point2d_to_index(map_builder.amulet_start);
            map_builder.map.tiles[exit_idx] = TileType::Exit;
        }
        //let first = map_builder.monster_spawns.iter().nth(0).unwrap();
        //spawn_magic_mapper(&mut self.ecs, *first);
        //map_builder.monster_spawns.remove(0); // Only spawn 1 map
        //map_builder.monster_spawns
        //    .iter()
        //    .for_each(|pos| spawn_entity_no_map(&mut self.ecs, &mut rng, *pos));
        //map_builder.rooms
        //    .iter()
        //    .skip(1)
        //    .map(|r| r.center())
        //    .for_each(|pos| spawn_monster(&mut self.ecs, &mut rng, pos));
        spawn_level(&mut self.ecs, &mut rng, 0, &map_builder.monster_spawns);
        self.resources.insert(map_builder.map);
        self.resources.insert(Camera::new(map_builder.player_start));
        self.resources.insert(TurnState::AwaitingInput);
        self.resources.insert(map_builder.theme);
    }
    fn advance_level(&mut self) {
        //1 - Remove entities from ecs world
        let player_entity = *<Entity>::query()
            .filter(component::<Player>())
            .iter(&mut self.ecs)
            .nth(0)
            .unwrap();

        use std::collections::HashSet;
        let mut entities_to_keep = HashSet::new();
        entities_to_keep.insert(player_entity);
        <(Entity, &Carried)>::query()
            .iter(&self.ecs)
            .filter(|(_e,carry)| carry.0 == player_entity)
            .map(|(e,_carry)| *e)
            .for_each(|e| {entities_to_keep.insert(e);});
        let mut cb = CommandBuffer::new(&mut self.ecs);
        for e in Entity::query().iter(&self.ecs) {
            if !entities_to_keep.contains(e) {
                cb.remove(*e);
            }
        }
        cb.flush(&mut self.ecs);
        //2 - set is_dirty, to force a render update
        <&mut FieldOfView>::query()
            .iter_mut(&mut self.ecs)
            .for_each(|fov| fov.is_dirty = true);
        //3 - generate new level
        let mut rng = RandomNumberGenerator::new();
        let mut map_builder = MapBuilder::new(&mut rng);
        let mut map_level = 0;
        <(&mut Player, &mut Point)>::query()
            .iter_mut(&mut self.ecs)
            .for_each(|(player,pos)| {
                player.map_level += 1;
                map_level = player.map_level;
                pos.x = map_builder.player_start.x;
                pos.y = map_builder.player_start.y;
            }
        );
        //4 - if Level < 2, generate exit, else Amulet
        if map_level == 2 {
            spawn_amulet_of_yala(&mut self.ecs, map_builder.amulet_start);
        } else {
            let exit_idx = map_builder.map.point2d_to_index(map_builder.amulet_start);
            map_builder.map.tiles[exit_idx] = TileType::Exit;
        }
        //5 - spawn monsters/resources
        //let first = map_builder.monster_spawns.iter().nth(0).unwrap();
        //spawn_magic_mapper(&mut self.ecs, *first);
        //map_builder.monster_spawns.remove(0); // Only spawn 1 map
        //map_builder.monster_spawns
        //    .iter()
        //    .for_each(|pos| spawn_entity_no_map(&mut self.ecs, &mut rng, *pos));
        spawn_level(&mut self.ecs, &mut rng, map_level as usize, &map_builder.monster_spawns);
        self.resources.insert(map_builder.map);
        self.resources.insert(Camera::new(map_builder.player_start));
        self.resources.insert(TurnState::AwaitingInput);
        self.resources.insert(map_builder.theme);
    }

}

impl GameState for State {
    fn tick(&mut self, ctx: &mut BTerm) {
        ctx.set_active_console(0);
        ctx.cls();
        ctx.set_active_console(1);
        ctx.cls();
        ctx.set_active_console(2);
        ctx.cls();
        self.resources.insert(ctx.key); // adds contex keyboard to resources, Legion handles replacement of last ctx.key
        ctx.set_active_console(0); // Makes sure we have the right console, for the right resolution
        self.resources.insert(Point::from_tuple(ctx.mouse_pos())); // get mouse position
        //self.systems.execute(&mut self.ecs, &mut self.resources);
        let current_state = self.resources.get::<TurnState>().unwrap().clone();
        match current_state {
            TurnState::AwaitingInput=>self.input_systems.execute(
                &mut self.ecs,
                &mut self.resources
            ),
            TurnState::PlayerTurn => {
                self.player_systems.execute(&mut self.ecs, &mut self.resources);
            },
            TurnState::MonsterTurn => {
                self.monster_systems.execute(&mut self.ecs,&mut self.resources);
            },
            TurnState::GameOver => {
                self.game_over(ctx);
            },
            TurnState::Victory => {
                self.victory(ctx);
            },
            TurnState::NextLevel=> {
                self.advance_level();
            }
        }
        render_draw_buffer(ctx).expect("Render error");
    }
}

fn main() -> BError {
    // println!("Hello, world!");
    let font_path: &'static str = "dungeonfont.png";
    let term_font_path = "terminal8x8.png";
    let context = BTermBuilder::new()
        .with_title("Dungeon Crawler")
        .with_fps_cap(30.0)
        .with_dimensions(DISPLAY_WIDTH,DISPLAY_HEIGHT)
        .with_tile_dimensions(32,32)
        .with_resource_path("resources/")
        .with_font(font_path,32,32)
        .with_font(term_font_path,8,8)
        .with_simple_console(DISPLAY_WIDTH,DISPLAY_HEIGHT,font_path)
        .with_simple_console_no_bg(DISPLAY_WIDTH, DISPLAY_HEIGHT, font_path)
        .with_simple_console_no_bg(SCREEN_WIDTH*2, SCREEN_HEIGHT*2, term_font_path)
        .build()?;
    main_loop(context, State::new())
}
