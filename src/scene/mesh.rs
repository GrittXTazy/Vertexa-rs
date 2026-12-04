use glam::{self, Mat4};

use crate::math::vertex::Vertex;

#[derive(Debug)]
pub struct Mesh{
    pub vertices: Vec<Vertex>,
    pub shape: Option<glium::vertex::VertexBuffer<Vertex>>,
    transformation: Mat4,
}

impl Mesh{
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            shape: None,
            transformation: Mat4::IDENTITY,
        }
    }

    pub fn from_vertices<F: glium::backend::Facade>(display: &F, vertices: Vec<Vertex>) -> Result<Self, glium::vertex::BufferCreationError> {
        let shape = glium::vertex::VertexBuffer::new(display, &vertices)?;

        Ok(Self {
            vertices,
            shape: Some(shape),
            transformation: Mat4::IDENTITY,
        })
    }

    pub fn cube_with_buffer<F: glium::backend::Facade>(display: &F) -> Result<Self, glium::vertex::BufferCreationError> {
        let cube = Self::Cube();
        Self::from_vertices(display, cube.vertices)
    }

    pub fn Cube() -> Self {
        Self {
            vertices: [
                // Back: z = 1
                Vertex { position: [ -1.0, -1.0,  1.0 ], normal: [0.0, 0.0, 1.0], tex_coords: [0.0, 0.0] },
                Vertex { position: [  1.0,  1.0,  1.0 ], normal: [0.0, 0.0, 1.0], tex_coords: [1.0, 1.0] },
                Vertex { position: [ -1.0,  1.0,  1.0 ], normal: [0.0, 0.0, 1.0], tex_coords: [0.0, 1.0] },
 
                Vertex { position: [  1.0, -1.0,  1.0 ], normal: [0.0, 0.0, 1.0], tex_coords: [1.0, 0.0] },
                Vertex { position: [  1.0,  1.0,  1.0 ], normal: [0.0, 0.0, 1.0], tex_coords: [1.0, 1.0] },
                Vertex { position: [ -1.0, -1.0,  1.0 ], normal: [0.0, 0.0, 1.0], tex_coords: [0.0, 0.0] },

                // Front: z = -1
                Vertex { position: [ -1.0,  1.0, -1.0 ], normal: [0.0, 0.0, -1.0], tex_coords: [0.0, 1.0] },
                Vertex { position: [  1.0,  1.0, -1.0 ], normal: [0.0, 0.0, -1.0], tex_coords: [1.0, 1.0] },
                Vertex { position: [ -1.0, -1.0, -1.0 ], normal: [0.0, 0.0, -1.0], tex_coords: [0.0, 0.0] },
 
                Vertex { position: [ -1.0, -1.0, -1.0 ], normal: [0.0, 0.0, -1.0], tex_coords: [0.0, 0.0] },
                Vertex { position: [  1.0,  1.0, -1.0 ], normal: [0.0, 0.0, -1.0], tex_coords: [1.0, 1.0] },
                Vertex { position: [  1.0, -1.0, -1.0 ], normal: [0.0, 0.0, -1.0], tex_coords: [1.0, 0.0] },

                // Down: y = -1
                Vertex { position: [-1.0, -1.0,  1.0], normal: [0.0, -1.0, 0.0], tex_coords: [0.0, 1.0] },
                Vertex { position: [-1.0, -1.0, -1.0], normal: [0.0, -1.0, 0.0], tex_coords: [0.0, 0.0] },
                Vertex { position: [ 1.0, -1.0,  1.0], normal: [0.0, -1.0, 0.0], tex_coords: [1.0, 1.0] },

                Vertex { position: [ 1.0, -1.0,  1.0], normal: [0.0, -1.0, 0.0], tex_coords: [1.0, 1.0] },
                Vertex { position: [-1.0, -1.0, -1.0], normal: [0.0, -1.0, 0.0], tex_coords: [0.0, 0.0] },
                Vertex { position: [ 1.0, -1.0, -1.0], normal: [0.0, -1.0, 0.0], tex_coords: [1.0, 0.0] },

                // Up: y = 1
                Vertex { position: [ 1.0, 1.0,  1.0], normal: [0.0, 1.0, 0.0], tex_coords: [1.0, 0.0] },
                Vertex { position: [-1.0, 1.0, -1.0], normal: [0.0, 1.0, 0.0], tex_coords: [0.0, 1.0] },
                Vertex { position: [-1.0, 1.0,  1.0], normal: [0.0, 1.0, 0.0], tex_coords: [0.0, 0.0] },

                Vertex { position: [ 1.0, 1.0,  1.0], normal: [0.0, 1.0, 0.0], tex_coords: [1.0, 0.0] },
                Vertex { position: [ 1.0, 1.0, -1.0], normal: [0.0, 1.0, 0.0], tex_coords: [1.0, 1.0] },
                Vertex { position: [-1.0, 1.0, -1.0], normal: [0.0, 1.0, 0.0], tex_coords: [0.0, 1.0] },

                // Right: x = 1
                Vertex { position: [1.0, -1.0,  1.0], normal: [1.0, 0.0, 0.0], tex_coords: [0.0, 0.0] },
                Vertex { position: [1.0, -1.0, -1.0], normal: [1.0, 0.0, 0.0], tex_coords: [1.0, 0.0] },
                Vertex { position: [1.0,  1.0, -1.0], normal: [1.0, 0.0, 0.0], tex_coords: [1.0, 1.0] },

                Vertex { position: [1.0,  1.0, -1.0], normal: [1.0, 0.0, 0.0], tex_coords: [1.0, 1.0] },
                Vertex { position: [1.0,  1.0,  1.0], normal: [1.0, 0.0, 0.0], tex_coords: [0.0, 1.0] },
                Vertex { position: [1.0, -1.0,  1.0], normal: [1.0, 0.0, 0.0], tex_coords: [0.0, 0.0] },

                // Left: x = -1
                Vertex { position: [-1.0, -1.0,  1.0], normal: [-1.0, 0.0, 0.0], tex_coords: [1.0, 0.0] },
                Vertex { position: [-1.0,  1.0, -1.0], normal: [-1.0, 0.0, 0.0], tex_coords: [0.0, 1.0] },
                Vertex { position: [-1.0, -1.0, -1.0], normal: [-1.0, 0.0, 0.0], tex_coords: [0.0, 0.0] },

                Vertex { position: [-1.0,  1.0, -1.0], normal: [-1.0, 0.0, 0.0], tex_coords: [0.0, 1.0] },
                Vertex { position: [-1.0, -1.0,  1.0], normal: [-1.0, 0.0, 0.0], tex_coords: [1.0, 0.0] },
                Vertex { position: [-1.0,  1.0,  1.0], normal: [-1.0, 0.0, 0.0], tex_coords: [1.0, 1.0] },

            ].to_vec(),
            shape: None,
            transformation: Mat4::IDENTITY,
        }
    } 
    pub fn set_transformation(&mut self, position: [f32; 3], rotation: [f32; 3], scale: [f32; 3],) -> [[f32; 4]; 4] {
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
            transformation[0][0], transformation[1][0], transformation[2][0], transformation[3][0],
            transformation[0][1], transformation[1][1], transformation[2][1], transformation[3][1],
            transformation[0][2], transformation[1][2], transformation[2][2], transformation[3][2],
            transformation[0][3], transformation[1][3], transformation[2][3], transformation[3][3],
        ]);

        transformation
    }

    pub fn get_transformation(&self) -> Mat4 {
        self.transformation
    }
}