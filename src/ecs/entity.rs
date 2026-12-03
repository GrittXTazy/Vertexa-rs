use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Entity(u32);

#[derive(Debug)]
struct Position { x: f32, y: f32, z: f32 }

#[derive(Debug)]
struct Velocity { x: f32, y: f32, z: f32 }