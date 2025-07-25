use crate::prelude::*;

/// Spawn a Player in a world at some position
/// 
/// # Example
/// 
/// ```
/// spawn_player(&mut ecs, Position::new(1,2));
/// ```
pub fn spawn_player(ecs : &mut World, pos : Point){
    ecs.push(
        (
                        Player,
                        pos,
                        Render{
                            color: ColorPair::new(WHITE,BLACK), 
                            glyph : to_cp437('@') 
                        }
                    )
                );
}