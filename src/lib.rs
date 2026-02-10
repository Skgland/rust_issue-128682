#![feature(trivial_bounds)]

use bevy::prelude::*;

#[derive(Reflect)]
pub struct MweReflected {
	pub field: MweUnreflected,
}

pub struct MweUnreflected;