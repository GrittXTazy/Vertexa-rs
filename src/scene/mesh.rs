use std::rc::Rc;

use glam::{self, EulerRot, Mat4, Quat, Vec3};
use glium::{IndexBuffer, VertexBuffer, implement_vertex};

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
    pub vertices: Rc<[Vertex]>,
    pub indices: Option<Rc<IndexBuffer<u32>>>,
    pub shape: Option<Rc<VertexBuffer<Vertex>>>,
    bounds_radius: f32,
    transformation: Mat4,
}

impl Mesh {
    pub fn new() -> Self {
        Self {
            vertices: Rc::from([]),
            indices: None,
            shape: None,
            bounds_radius: 0.0,
            transformation: Mat4::IDENTITY,
        }
    }

    pub fn from_vertices<F: glium::backend::Facade>(
        display: &F,
        vertices: Vec<Vertex>,
    ) -> Result<Self, glium::vertex::BufferCreationError> {
        let shape = Rc::new(glium::vertex::VertexBuffer::new(display, &vertices)?);
        let bounds_radius = vertices.iter()
            .map(|vertex| Vec3::from_array(vertex.position).length_squared())
            .fold(0.0_f32, f32::max)
            .sqrt();

        Ok(Self {
            vertices: vertices.into(),
            indices: None,
            shape: Some(shape),
            bounds_radius,
            transformation: Mat4::IDENTITY,
        })
    }

    pub fn bounds_radius(&self) -> f32 {
        self.bounds_radius
    }

    pub fn cube_with_buffer<F: glium::backend::Facade>(
        display: &F,
    ) -> Result<Self, glium::vertex::BufferCreationError> {
        let cube = Self::Cube();
        Self::from_vertices(display, cube.vertices.to_vec())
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
            .to_vec()
            .into(),
            shape: None,
            bounds_radius: 3.0_f32.sqrt(),
            transformation: Mat4::IDENTITY,
        }
    }
    pub fn set_transformation(
        &mut self,
        position: [f32; 3],
        rotation: [f32; 3],
        scale: [f32; 3],
    ) -> [[f32; 4]; 4] {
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
