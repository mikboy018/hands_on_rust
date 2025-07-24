use crate::prelude::*;

pub struct Player {
    pub position : Point
}

impl Player {
    /// Set new player at a position
    /// 
    /// # Example
    /// 
    /// ```
    /// player: Player::new(Point::new(1,2));
    /// ```
    pub fn new(position : Point) -> Self {
        Self {
            position
        }
    }

    /// Render the player at their current position
    /// 
    /// # Example
    /// 
    /// ```
    /// ctx: &mut BTerm
    /// player.render(ctx);
    /// ```
    pub fn render(&self, ctx: &mut BTerm) {
        ctx.set(
            self.position.x,
            self.position.y,
            WHITE,
            BLACK,
            to_cp437('@')
        );
    }

    /// Move the player based on input
    /// 
    /// # Example
    /// 
    /// ```
    /// ctx: &mut BTerm;
    /// map: Map::new();
    /// player.update(ctx,map);
    /// ```
    pub fn update(&mut self, ctx: &mut BTerm, map : &Map){
        if let Some(key) = ctx.key {
            let delta  = match key {
                VirtualKeyCode::Left => Point::new(-1,0),
                VirtualKeyCode::Right => Point::new(1,0),
                VirtualKeyCode::Up => Point::new(0,-1),
                VirtualKeyCode::Down => Point::new(0,1),
                _ => Point::zero()
            };
            let new_position = self.position + delta;
            if map.can_enter_tile(new_position) {
                self.position = new_position;
            }
        }
    }
}