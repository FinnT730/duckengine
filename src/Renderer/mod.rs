use bevy::ecs::entity::Entities;
use bevy::prelude::*;

#[derive(Asset, TypePath, Debug)]
pub struct RenderCtx {
    pub scene: Scene,
    // pub entities: Entities
}

