use crate::prelude::*;

#[system(for_each)] // Legion provides shorthand ofr systems only running single query, same as query for entity with WantsToMove
#[read_component(Player)]
pub fn movement(
    entity : &Entity,
    want_move: &WantsToMove,
    #[resource] map: &Map,
    #[resource] camera: &mut Camera,
    ecs: &mut SubWorld,
    commands: &mut CommandBuffer
) {
    if map.can_enter_tile(want_move.destination) {
        // instead of directly modifying component, legion can batch updates and perform all at once
        commands.add_component(want_move.entity, want_move.destination);
        
        if ecs.entry_ref(want_move.entity)
            .unwrap()
            .get_component::<Player>().is_ok() { // is_ok() checks if component exists
                camera.on_player_move(want_move.destination);
            }
    }
    commands.remove(*entity); // remove message
}