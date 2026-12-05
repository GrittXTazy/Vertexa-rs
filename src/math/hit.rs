use glam::Vec3;
use uuid::Uuid;

pub struct Hit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Uuid,
}