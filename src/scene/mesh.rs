<<<<<<< Updated upstream
use glam::{self, Mat4};
use crate::math::vertex::Vertex;
=======
use std::rc::Rc;

use glam::{self, EulerRot, Mat4, Quat, Vec3};
use glium::{IndexBuffer, VertexBuffer, implement_vertex};
>>>>>>> Stashed changes

use crate::{math::vertex::Vertex, scene::object::Object};

implement_vertex!(Vertex, position, normal, tex_coords);
implement_vertex!(InstanceAttr, model_0, model_1, model_2, model_3, color);

#[derive(Copy, Clone)]
pub struct InstanceAttr {
    pub model_0: [f32; 4],
    pub model_1: [f32; 4],
    pub model_2: [f32; 4],
    pub model_3: [f32; 4],
    pub color: [f32; 4],
}

impl InstanceAttr {
    pub fn from_object(obj: &Object) -> Self {
        let position = obj.position;
        let rotation = obj.rotation;
        let scale = obj.scale;

        let m = Mat4::from_scale_rotation_translation(
            scale,
            Quat::from_euler(EulerRot::XYZ, rotation.x, rotation.y, rotation.z),
            position,
        );
        let c = m.to_cols_array_2d();
        Self {
            model_0: c[0],
            model_1: c[1],
            model_2: c[2],
            model_3: c[3],
            color: (obj.get_color() / 255.0).to_array(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Option<Rc<IndexBuffer<u32>>>,
    pub shape: Option<Rc<VertexBuffer<Vertex>>>,
    transformation: Mat4,
}

impl Mesh {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: None,
            shape: None,
            transformation: Mat4::IDENTITY,
        }
    }

    pub fn from_vertices<F: glium::backend::Facade>(
        display: &F,
        vertices: Vec<Vertex>,
    ) -> Result<Self, glium::vertex::BufferCreationError> {
        let shape = Rc::new(glium::vertex::VertexBuffer::new(display, &vertices)?);

        Ok(Self {
            vertices,
            indices: None,
            shape: Some(shape),
            transformation: Mat4::IDENTITY,
        })
    }

    pub fn cube_with_buffer<F: glium::backend::Facade>(
        display: &F,
    ) -> Result<Self, glium::vertex::BufferCreationError> {
        let cube = Self::Cube();
        Self::from_vertices(display, cube.vertices)
    }

    pub fn Cube() -> Self {
        Self {
            indices: None,
            vertices: [
                // Back: z = 1
                Vertex {
                    position: [-1.0, -1.0, 1.0],
                    normal: [0.0, 0.0, 1.0],
                    tex_coords: [0.0, 0.0],
                },
                Vertex {
                    position: [1.0, 1.0, 1.0],
                    normal: [0.0, 0.0, 1.0],
                    tex_coords: [1.0, 1.0],
                },
                Vertex {
                    position: [-1.0, 1.0, 1.0],
                    normal: [0.0, 0.0, 1.0],
                    tex_coords: [0.0, 1.0],
                },
                Vertex {
                    position: [1.0, -1.0, 1.0],
                    normal: [0.0, 0.0, 1.0],
                    tex_coords: [1.0, 0.0],
                },
                Vertex {
                    position: [1.0, 1.0, 1.0],
                    normal: [0.0, 0.0, 1.0],
                    tex_coords: [1.0, 1.0],
                },
                Vertex {
                    position: [-1.0, -1.0, 1.0],
                    normal: [0.0, 0.0, 1.0],
                    tex_coords: [0.0, 0.0],
                },
                // Front: z = -1
                Vertex {
                    position: [-1.0, 1.0, -1.0],
                    normal: [0.0, 0.0, -1.0],
                    tex_coords: [0.0, 1.0],
                },
                Vertex {
                    position: [1.0, 1.0, -1.0],
                    normal: [0.0, 0.0, -1.0],
                    tex_coords: [1.0, 1.0],
                },
                Vertex {
                    position: [-1.0, -1.0, -1.0],
                    normal: [0.0, 0.0, -1.0],
                    tex_coords: [0.0, 0.0],
                },
                Vertex {
                    position: [-1.0, -1.0, -1.0],
                    normal: [0.0, 0.0, -1.0],
                    tex_coords: [0.0, 0.0],
                },
                Vertex {
                    position: [1.0, 1.0, -1.0],
                    normal: [0.0, 0.0, -1.0],
                    tex_coords: [1.0, 1.0],
                },
                Vertex {
                    position: [1.0, -1.0, -1.0],
                    normal: [0.0, 0.0, -1.0],
                    tex_coords: [1.0, 0.0],
                },
                // Down: y = -1
                Vertex {
                    position: [-1.0, -1.0, 1.0],
                    normal: [0.0, -1.0, 0.0],
                    tex_coords: [0.0, 1.0],
                },
                Vertex {
                    position: [-1.0, -1.0, -1.0],
                    normal: [0.0, -1.0, 0.0],
                    tex_coords: [0.0, 0.0],
                },
                Vertex {
                    position: [1.0, -1.0, 1.0],
                    normal: [0.0, -1.0, 0.0],
                    tex_coords: [1.0, 1.0],
                },
                Vertex {
                    position: [1.0, -1.0, 1.0],
                    normal: [0.0, -1.0, 0.0],
                    tex_coords: [1.0, 1.0],
                },
                Vertex {
                    position: [-1.0, -1.0, -1.0],
                    normal: [0.0, -1.0, 0.0],
                    tex_coords: [0.0, 0.0],
                },
                Vertex {
                    position: [1.0, -1.0, -1.0],
                    normal: [0.0, -1.0, 0.0],
                    tex_coords: [1.0, 0.0],
                },
                // Up: y = 1
                Vertex {
                    position: [1.0, 1.0, 1.0],
                    normal: [0.0, 1.0, 0.0],
                    tex_coords: [1.0, 0.0],
                },
                Vertex {
                    position: [-1.0, 1.0, -1.0],
                    normal: [0.0, 1.0, 0.0],
                    tex_coords: [0.0, 1.0],
                },
                Vertex {
                    position: [-1.0, 1.0, 1.0],
                    normal: [0.0, 1.0, 0.0],
                    tex_coords: [0.0, 0.0],
                },
                Vertex {
                    position: [1.0, 1.0, 1.0],
                    normal: [0.0, 1.0, 0.0],
                    tex_coords: [1.0, 0.0],
                },
                Vertex {
                    position: [1.0, 1.0, -1.0],
                    normal: [0.0, 1.0, 0.0],
                    tex_coords: [1.0, 1.0],
                },
                Vertex {
                    position: [-1.0, 1.0, -1.0],
                    normal: [0.0, 1.0, 0.0],
                    tex_coords: [0.0, 1.0],
                },
                // Right: x = 1
                Vertex {
                    position: [1.0, -1.0, 1.0],
                    normal: [1.0, 0.0, 0.0],
                    tex_coords: [0.0, 0.0],
                },
                Vertex {
                    position: [1.0, -1.0, -1.0],
                    normal: [1.0, 0.0, 0.0],
                    tex_coords: [1.0, 0.0],
                },
                Vertex {
                    position: [1.0, 1.0, -1.0],
                    normal: [1.0, 0.0, 0.0],
                    tex_coords: [1.0, 1.0],
                },
                Vertex {
                    position: [1.0, 1.0, -1.0],
                    normal: [1.0, 0.0, 0.0],
                    tex_coords: [1.0, 1.0],
                },
                Vertex {
                    position: [1.0, 1.0, 1.0],
                    normal: [1.0, 0.0, 0.0],
                    tex_coords: [0.0, 1.0],
                },
                Vertex {
                    position: [1.0, -1.0, 1.0],
                    normal: [1.0, 0.0, 0.0],
                    tex_coords: [0.0, 0.0],
                },
                // Left: x = -1
                Vertex {
                    position: [-1.0, -1.0, 1.0],
                    normal: [-1.0, 0.0, 0.0],
                    tex_coords: [1.0, 0.0],
                },
                Vertex {
                    position: [-1.0, 1.0, -1.0],
                    normal: [-1.0, 0.0, 0.0],
                    tex_coords: [0.0, 1.0],
                },
                Vertex {
                    position: [-1.0, -1.0, -1.0],
                    normal: [-1.0, 0.0, 0.0],
                    tex_coords: [0.0, 0.0],
                },
                Vertex {
                    position: [-1.0, 1.0, -1.0],
                    normal: [-1.0, 0.0, 0.0],
                    tex_coords: [0.0, 1.0],
                },
                Vertex {
                    position: [-1.0, -1.0, 1.0],
                    normal: [-1.0, 0.0, 0.0],
                    tex_coords: [1.0, 0.0],
                },
                Vertex {
                    position: [-1.0, 1.0, 1.0],
                    normal: [-1.0, 0.0, 0.0],
                    tex_coords: [1.0, 1.0],
                },
            ]
            .to_vec(),
            shape: None,
            transformation: Mat4::IDENTITY,
        }
    }
<<<<<<< Updated upstream

    pub fn Sphere() -> Self {
        const LATITUDE_SEGMENTS: usize = 16;
        const LONGITUDE_SEGMENTS: usize = 32;

        let mut vertices = Vec::with_capacity(LONGITUDE_SEGMENTS * LATITUDE_SEGMENTS * 6);

        let vertex = |latitude: usize, longitude: usize| {
            let theta = std::f32::consts::PI * latitude as f32 / LATITUDE_SEGMENTS as f32;
            let phi = 2.0 * std::f32::consts::PI * longitude as f32
                / LONGITUDE_SEGMENTS as f32;
            let (sin_theta, cos_theta) = theta.sin_cos();
            let (sin_phi, cos_phi) = phi.sin_cos();
            let position = [sin_theta * cos_phi, cos_theta, sin_theta * sin_phi];

            Vertex {
                position,
                normal: position,
                tex_coords: [
                    longitude as f32 / LONGITUDE_SEGMENTS as f32,
                    1.0 - latitude as f32 / LATITUDE_SEGMENTS as f32,
                ],
            }
        };

        for longitude in 0..LONGITUDE_SEGMENTS {
            let next_longitude = longitude + 1;

            // Top cap.
            vertices.extend([
                vertex(0, longitude),
                vertex(1, longitude),
                vertex(1, next_longitude),
            ]);

            // Triangulated latitude bands, with outward-facing winding.
            for latitude in 1..LATITUDE_SEGMENTS - 1 {
                let upper_left = vertex(latitude, longitude);
                let upper_right = vertex(latitude, next_longitude);
                let lower_left = vertex(latitude + 1, longitude);
                let lower_right = vertex(latitude + 1, next_longitude);

                vertices.extend([
                    upper_left,
                    upper_right,
                    lower_left,
                    upper_right,
                    lower_right,
                    lower_left,
                ]);
            }

            // Bottom cap.
            vertices.extend([
                vertex(LATITUDE_SEGMENTS, longitude),
                vertex(LATITUDE_SEGMENTS - 1, longitude),
                vertex(LATITUDE_SEGMENTS - 1, next_longitude),
            ]);
        }

        Self {
            vertices,
            shape: None,
            transformation: Mat4::IDENTITY,
        }
    }

    pub fn set_transformation(&mut self, position: [f32; 3], rotation: [f32; 3], scale: [f32; 3],) -> [[f32; 4]; 4] {
=======
    pub fn set_transformation(
        &mut self,
        position: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> [[f32; 4]; 4] {
>>>>>>> Stashed changes
        let (sx, cx) = rotation[0].sin_cos();
        let (sy, cy) = rotation[1].sin_cos();
        let (sz, cz) = rotation[2].sin_cos();

        let r00 = cz * cy;
        let r01 = cz * sy * sx - sz * cx;
        let r02 = cz * sy * cx + sz * sx;

        let r10 = sz * cy;
        let r11 = sz * sy * sx + cz * cx;
        let r12 = sz * sy * cx - cz * sx;

        let r20 = -sy;
        let r21 = cy * sx;
        let r22 = cy * cx;

        let transformation = [
            [r00 * scale[0], r01 * scale[1], r02 * scale[2], 0.0],
            [r10 * scale[0], r11 * scale[1], r12 * scale[2], 0.0],
            [r20 * scale[0], r21 * scale[1], r22 * scale[2], 0.0],
            [position[0], position[1], position[2], 1.0],
        ];

        self.transformation = Mat4::from_cols_array(&[
            transformation[0][0],
            transformation[1][0],
            transformation[2][0],
            transformation[3][0],
            transformation[0][1],
            transformation[1][1],
            transformation[2][1],
            transformation[3][1],
            transformation[0][2],
            transformation[1][2],
            transformation[2][2],
            transformation[3][2],
            transformation[0][3],
            transformation[1][3],
            transformation[2][3],
            transformation[3][3],
        ]);

        transformation
    }

    pub fn get_transformation(&self) -> Mat4 {
        self.transformation
    }
}
