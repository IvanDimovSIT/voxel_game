use std::{
    f32::consts::{FRAC_PI_2, PI, TAU},
    rc::Rc,
};

use macroquad::{
    math::{Vec2, Vec3, Vec4, vec2, vec3},
    models::Mesh,
    rand::rand,
    ui::Vertex,
};

use crate::{
    graphics::mesh_transformer,
    model::{
        item_id::ItemId,
        location::{InternalLocation, Location},
        player_info::PlayerInfo,
        voxel::Voxel,
    },
    service::asset_manager::AssetManager,
};

use super::texture_manager::TextureManager;

#[derive(Debug, Clone, Copy)]
pub enum FaceDirection {
    /// z - 1
    Up,
    /// z + 1
    Down,
    /// x - 1
    Left,
    /// x + 1
    Right,
    /// y + 1
    Front,
    /// y - 1
    Back,
}

pub struct MeshGenerator {
    asset_manager: Rc<AssetManager>,
}
impl MeshGenerator {
    const COLOR: [u8; 4] = [255, 255, 255, 255];
    const INDECIES: [u16; 6] = [0, 1, 2, 0, 2, 3];
    const FRONT_NORMAL: Vec4 = Vec4::new(0.0, 1.0, 0.0, 0.0);
    const BACK_NORMAL: Vec4 = Vec4::new(0.0, -1.0, 0.0, 0.0);
    const RIGHT_NORMAL: Vec4 = Vec4::new(-1.0, 0.0, 0.0, 0.0);
    const LEFT_NORMAL: Vec4 = Vec4::new(1.0, 0.0, 0.0, 0.0);
    const DOWN_NORMAL: Vec4 = Vec4::new(0.0, 0.0, 1.0, 0.0);
    const UP_NORMAL: Vec4 = Vec4::new(0.0, 0.0, -1.0, 0.0);
    const ALL_DIRECTIONS: [FaceDirection; 6] = [
        FaceDirection::Front,
        FaceDirection::Back,
        FaceDirection::Left,
        FaceDirection::Right,
        FaceDirection::Up,
        FaceDirection::Down,
    ];
    const VERTICES_PER_FACE: usize = 4;

    // UVs:
    const UV_REPEATING: [Vec2; 4] = [
        Vec2::new(0.0, 1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 0.0),
    ];
    /// gap size in px between textures
    const GAP_SIZE: f32 = 32.0;
    /// single texture size
    const TEXTURE_SIZE: f32 = 64.0;
    /// whole texture map size
    const TEXTURE_HEIGHT: f32 = Self::TEXTURE_SIZE * 3.0 + Self::GAP_SIZE * 2.0;
    const PIXEL_SIZE: f32 = 1.0 / Self::TEXTURE_HEIGHT;
    const UV_OFFSET1: f32 = Self::TEXTURE_SIZE * Self::PIXEL_SIZE;
    const UV_OFFSET2: f32 =
        Self::TEXTURE_SIZE * Self::PIXEL_SIZE + Self::GAP_SIZE * Self::PIXEL_SIZE;
    const UV_OFFSET3: f32 =
        2.0 * Self::TEXTURE_SIZE * Self::PIXEL_SIZE + Self::GAP_SIZE * Self::PIXEL_SIZE;
    const UV_OFFSET4: f32 =
        2.0 * Self::TEXTURE_SIZE * Self::PIXEL_SIZE + 2.0 * Self::GAP_SIZE * Self::PIXEL_SIZE;
    const TOP_UV: [Vec2; 4] = [
        Vec2::new(0.0, Self::UV_OFFSET3),
        Vec2::new(1.0, Self::UV_OFFSET3),
        Vec2::new(1.0, Self::UV_OFFSET2),
        Vec2::new(0.0, Self::UV_OFFSET2),
    ];
    const SIDE_UV: [Vec2; 4] = [
        Vec2::new(0.0, 1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, Self::UV_OFFSET4),
        Vec2::new(0.0, Self::UV_OFFSET4),
    ];
    const BOTTOM_UV: [Vec2; 4] = [
        Vec2::new(0.0, Self::UV_OFFSET1),
        Vec2::new(1.0, Self::UV_OFFSET1),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 0.0),
    ];

    const PARTICLE_SIZE: f32 = 0.08;

    pub fn new(asset_manager: Rc<AssetManager>) -> Self {
        Self { asset_manager }
    }

    /// generates a mesh for the voxel only with the side faces from the diretions slice
    pub fn generate_mesh(
        &self,
        voxel: Voxel,
        location: InternalLocation,
        directions: &[FaceDirection],
    ) -> Mesh {
        debug_assert!(
            !directions.is_empty(),
            "Need at least one face direction to generate mesh"
        );

        let location: Location = location.into();
        let middle_x = location.x as f32;
        let middle_y = location.y as f32;
        let middle_z = location.z as f32;

        let mut vertices = Vec::with_capacity(Self::VERTICES_PER_FACE);
        let mut indices = Vec::with_capacity(Self::INDECIES.len());
        let mut index_offset = 0;

        for direction in directions {
            let face_verticies =
                Self::get_verticies_for_voxel(voxel, *direction, middle_x, middle_y, middle_z);
            let face_indecies: Vec<_> = Self::INDECIES
                .iter()
                .map(|ind| ind + index_offset)
                .collect();

            index_offset += face_verticies.len() as u16;
            vertices.extend(face_verticies);
            indices.extend(face_indecies);
        }

        Mesh {
            vertices,
            indices,
            texture: Some(self.asset_manager.texture_manager.get(voxel)),
        }
    }

    pub fn generate_mesh_for_falling_voxel(&self, voxel: Voxel, position: Vec3) -> Mesh {
        let vertices = Self::create_vertices_for_all_sides(voxel, position).collect();
        let indices = Self::create_indeicies_for_all_sides();

        Mesh {
            vertices,
            indices,
            texture: Some(self.asset_manager.texture_manager.get(voxel)),
        }
    }

    pub fn generate_mesh_for_held_voxel(
        &self,
        voxel: Voxel,
        player_info: &PlayerInfo,
        player_look: Vec3,
    ) -> Mesh {
        const SCALE_COEF: f32 = 0.2;
        const ROTATION: f32 = PI / 3.0;
        let voxel_pos = player_info.calculate_held_item_position(player_look);
        let vertices = Self::create_vertices_for_all_sides(voxel, voxel_pos).collect();
        let indices = Self::create_indeicies_for_all_sides();

        let mut voxel_mesh = Mesh {
            vertices,
            indices,
            texture: Some(self.asset_manager.texture_manager.get(voxel)),
        };

        mesh_transformer::scale_mesh(&mut voxel_mesh, voxel_pos, SCALE_COEF);
        let angle = (ROTATION + player_info.camera_controller.yaw).rem_euclid(TAU);
        mesh_transformer::rotate_around_z_with_direction(
            &mut voxel_mesh,
            &mut vec3(1.0, 0.0, 0.0),
            voxel_pos,
            angle,
        );

        voxel_mesh
    }

    pub fn generate_mesh_for_held_item(
        &self,
        item_id: ItemId,
        player_info: &PlayerInfo,
        player_look: Vec3,
    ) -> Mesh {
        const SCALE_COEF: f32 = 0.2;
        let held_item_pos = player_info.calculate_held_item_position(player_look);
        let player_pos = player_info.camera_controller.get_position();

        let mut item_mesh = Self::generate_quad_mesh(SCALE_COEF);
        item_mesh.texture = Some(self.asset_manager.texture_manager.get_item_texture(item_id));

        mesh_transformer::move_mesh(&mut item_mesh, held_item_pos);
        mesh_transformer::rotate_towards_keep_up(&mut item_mesh, held_item_pos, player_pos);

        item_mesh
    }

    pub fn generate_mesh_for_particle(&self, voxel: Voxel, position: Vec3) -> Mesh {
        const SAMPLE_SIZE: f32 = 0.25;
        let random_uv_sample = Self::get_random_uv_sample_for_voxel_particles(SAMPLE_SIZE);
        let vertices = Self::create_vertices_for_all_sides(voxel, Vec3::ZERO)
            .map(|vertex| Vertex {
                position: vertex.position * Self::PARTICLE_SIZE + position,
                uv: random_uv_sample.sample_uv(&vertex),
                ..vertex
            })
            .collect();
        let indices = Self::create_indeicies_for_all_sides();

        Mesh {
            vertices,
            indices,
            texture: Some(self.asset_manager.texture_manager.get(voxel)),
        }
    }

    fn get_random_uv_sample_for_voxel_particles(particle_uv_size: f32) -> UvRandomSample {
        debug_assert!((0.0..=1.0).contains(&particle_uv_size));
        let max_uv_start: f32 = 1.0 - particle_uv_size;
        let x_offset = max_uv_start * (rand() % 100) as f32 / 100.0;
        let y_offset = max_uv_start * (rand() % 100) as f32 / 100.0;
        let uv_offset = vec2(x_offset, y_offset);
        let uv_coef: Vec2 = Vec2::splat(particle_uv_size);

        UvRandomSample { uv_offset, uv_coef }
    }

    fn create_vertices_for_all_sides(voxel: Voxel, position: Vec3) -> impl Iterator<Item = Vertex> {
        Self::ALL_DIRECTIONS.iter().flat_map(move |dir| {
            Self::get_verticies_for_voxel(voxel, *dir, position.x, position.y, position.z)
        })
    }

    fn create_indeicies_for_all_sides() -> Vec<u16> {
        (0..Self::ALL_DIRECTIONS.len() as u16)
            .flat_map(|offset| {
                Self::INDECIES
                    .into_iter()
                    .map(move |ind| ind + offset * Self::VERTICES_PER_FACE as u16)
            })
            .collect()
    }

    fn get_verticies_for_voxel(
        voxel: Voxel,
        direction: FaceDirection,
        offset_x: f32,
        offset_y: f32,
        offset_z: f32,
    ) -> Vec<Vertex> {
        let height_offset = Self::get_partial_height_offset(voxel);
        let (top_uv, mut sides_uv, bottom_uv) =
            if TextureManager::VOXELS_WITH_DIFFERENT_FACES.contains(&voxel) {
                (Self::TOP_UV, Self::SIDE_UV, Self::BOTTOM_UV)
            } else {
                (Self::UV_REPEATING, Self::UV_REPEATING, Self::UV_REPEATING)
            };
        if height_offset > 0.0 {
            for side_uv in &mut sides_uv {
                if side_uv.y > 0.0 {
                    side_uv.y -= height_offset;
                }
            }
        }

        match direction {
            FaceDirection::Front => {
                vec![
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: sides_uv[0],
                        color: Self::COLOR,
                        normal: Self::FRONT_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: sides_uv[1],
                        color: Self::COLOR,
                        normal: Self::FRONT_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: sides_uv[2],
                        color: Self::COLOR,
                        normal: Self::FRONT_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: sides_uv[3],
                        color: Self::COLOR,
                        normal: Self::FRONT_NORMAL,
                    },
                ]
            }
            FaceDirection::Back => {
                vec![
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: sides_uv[3],
                        color: Self::COLOR,
                        normal: Self::BACK_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: sides_uv[2],
                        color: Self::COLOR,
                        normal: Self::BACK_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: sides_uv[1],
                        color: Self::COLOR,
                        normal: Self::BACK_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: sides_uv[0],
                        color: Self::COLOR,
                        normal: Self::BACK_NORMAL,
                    },
                ]
            }
            FaceDirection::Right => {
                vec![
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: sides_uv[3],
                        color: Self::COLOR,
                        normal: Self::RIGHT_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: sides_uv[0],
                        color: Self::COLOR,
                        normal: Self::RIGHT_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: sides_uv[1],
                        color: Self::COLOR,
                        normal: Self::RIGHT_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: sides_uv[2],
                        color: Self::COLOR,
                        normal: Self::RIGHT_NORMAL,
                    },
                ]
            }
            FaceDirection::Left => {
                vec![
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: sides_uv[1],
                        color: Self::COLOR,
                        normal: Self::LEFT_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: sides_uv[2],
                        color: Self::COLOR,
                        normal: Self::LEFT_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: sides_uv[3],
                        color: Self::COLOR,
                        normal: Self::LEFT_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: sides_uv[0],
                        color: Self::COLOR,
                        normal: Self::LEFT_NORMAL,
                    },
                ]
            }
            FaceDirection::Down => {
                vec![
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: bottom_uv[0],
                        color: Self::COLOR,
                        normal: Self::DOWN_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: bottom_uv[1],
                        color: Self::COLOR,
                        normal: Self::DOWN_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: bottom_uv[2],
                        color: Self::COLOR,
                        normal: Self::DOWN_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z + Voxel::HALF_SIZE,
                        ),
                        uv: bottom_uv[3],
                        color: Self::COLOR,
                        normal: Self::DOWN_NORMAL,
                    },
                ]
            }
            FaceDirection::Up => {
                vec![
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: top_uv[0],
                        color: Self::COLOR,
                        normal: Self::UP_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y - Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: top_uv[1],
                        color: Self::COLOR,
                        normal: Self::UP_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x - Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: top_uv[2],
                        color: Self::COLOR,
                        normal: Self::UP_NORMAL,
                    },
                    Vertex {
                        position: Vec3::new(
                            offset_x + Voxel::HALF_SIZE,
                            offset_y + Voxel::HALF_SIZE,
                            offset_z - Voxel::HALF_SIZE + height_offset,
                        ),
                        uv: top_uv[3],
                        color: Self::COLOR,
                        normal: Self::UP_NORMAL,
                    },
                ]
            }
        }
    }

    fn get_partial_height_offset(voxel: Voxel) -> f32 {
        match voxel {
            Voxel::WaterSource => 3.0 / 16.0,
            Voxel::Water1 => 5.0 / 16.0,
            Voxel::Water2 => 7.0 / 16.0,
            Voxel::Water3 => 9.0 / 16.0,
            Voxel::Water4 => 11.0 / 16.0,
            Voxel::Water5 => 13.0 / 16.0,
            Voxel::Water6 => 15.0 / 16.0,
            _ => 0.0,
        }
    }

    /// checks if the face should be generated based on the current voxel and its neighbour
    pub fn should_generate_face(current_voxel: Voxel, neighbour_voxel: Voxel) -> bool {
        if current_voxel == neighbour_voxel {
            return false;
        }

        neighbour_voxel == Voxel::None
            || (!Voxel::TRANSPARENT.contains(&current_voxel)
                && Voxel::TRANSPARENT.contains(&neighbour_voxel))
            || (Voxel::TRANSPARENT.contains(&current_voxel)
                && Voxel::TRANSPARENT.contains(&neighbour_voxel)
                && current_voxel != neighbour_voxel)
    }

    /// checks if the top face should be generated based on the current voxel and its neighbour
    pub fn should_generate_top_face(current_voxel: Voxel, neighbour_voxel: Voxel) -> bool {
        Self::should_generate_face(current_voxel, neighbour_voxel)
            || Voxel::PARTIAL_HEIGHT.contains(&current_voxel)
    }

    /// generates plain without a texture looking at the camera, with bottom position at lightning_position
    pub fn generate_lightning_mesh(lightning_position: Vec3, camera_position: Vec3) -> Mesh {
        const LIGTNING_WIDTH: f32 = 6.0;
        const LIGTNING_HEIGHT: f32 = 40.0;
        let vertices = [
            Vertex {
                position: vec3(
                    lightning_position.x - LIGTNING_WIDTH / 2.0,
                    lightning_position.y,
                    lightning_position.z - LIGTNING_HEIGHT,
                ),
                uv: Self::UV_REPEATING[0],
                color: Self::COLOR,
                normal: Self::FRONT_NORMAL,
            },
            Vertex {
                position: vec3(
                    lightning_position.x + LIGTNING_WIDTH / 2.0,
                    lightning_position.y,
                    lightning_position.z - LIGTNING_HEIGHT,
                ),
                uv: Self::UV_REPEATING[1],
                color: Self::COLOR,
                normal: Self::FRONT_NORMAL,
            },
            Vertex {
                position: vec3(
                    lightning_position.x + LIGTNING_WIDTH / 2.0,
                    lightning_position.y,
                    lightning_position.z,
                ),
                uv: Self::UV_REPEATING[2],
                color: Self::COLOR,
                normal: Self::FRONT_NORMAL,
            },
            Vertex {
                position: vec3(
                    lightning_position.x - LIGTNING_WIDTH / 2.0,
                    lightning_position.y,
                    lightning_position.z,
                ),
                uv: Self::UV_REPEATING[3],
                color: Self::COLOR,
                normal: Self::FRONT_NORMAL,
            },
        ]
        .to_vec();

        let dir = camera_position - lightning_position;
        let angle = (dir.y.atan2(dir.x) + FRAC_PI_2).rem_euclid(TAU);

        let mut mesh = Mesh {
            vertices,
            indices: Self::INDECIES.as_slice().to_vec(),
            texture: None,
        };

        mesh_transformer::rotate_around_z(&mut mesh, lightning_position, angle);

        mesh
    }

    /// generates an untextured quad mesh at the origin (0,0,0)
    pub fn generate_quad_mesh(size: f32) -> Mesh {
        let vertices = [
            Vertex {
                position: Vec3::new(-Voxel::HALF_SIZE, -Voxel::HALF_SIZE, 0.0),
                uv: Self::UV_REPEATING[0],
                color: Self::COLOR,
                normal: Self::DOWN_NORMAL,
            },
            Vertex {
                position: Vec3::new(Voxel::HALF_SIZE, -Voxel::HALF_SIZE, 0.0),
                uv: Self::UV_REPEATING[1],
                color: Self::COLOR,
                normal: Self::DOWN_NORMAL,
            },
            Vertex {
                position: Vec3::new(Voxel::HALF_SIZE, Voxel::HALF_SIZE, 0.0),
                uv: Self::UV_REPEATING[2],
                color: Self::COLOR,
                normal: Self::DOWN_NORMAL,
            },
            Vertex {
                position: Vec3::new(-Voxel::HALF_SIZE, Voxel::HALF_SIZE, 0.0),
                uv: Self::UV_REPEATING[3],
                color: Self::COLOR,
                normal: Self::DOWN_NORMAL,
            },
        ]
        .into_iter()
        .map(|v| Vertex {
            position: Vec3::new(
                v.position.x * size,
                v.position.y * size,
                v.position.z * size,
            ),
            ..v
        })
        .collect();

        Mesh {
            vertices,
            indices: Self::INDECIES.as_slice().to_vec(),
            texture: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct UvRandomSample {
    uv_offset: Vec2,
    uv_coef: Vec2,
}
impl UvRandomSample {
    fn sample_uv(&self, vertex: &Vertex) -> Vec2 {
        vertex.uv * self.uv_coef + self.uv_offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_generate_face_solid() {
        assert!(!MeshGenerator::should_generate_face(
            Voxel::Brick,
            Voxel::Brick
        ));
        assert!(!MeshGenerator::should_generate_face(
            Voxel::Brick,
            Voxel::Stone
        ));
        assert!(!MeshGenerator::should_generate_face(
            Voxel::Stone,
            Voxel::Brick
        ));
    }

    #[test]
    fn test_should_generate_face_air() {
        assert!(MeshGenerator::should_generate_face(
            Voxel::Brick,
            Voxel::None
        ));
        assert!(!MeshGenerator::should_generate_face(
            Voxel::None,
            Voxel::Stone
        ));
    }

    #[test]
    fn test_should_generate_face_transparent() {
        assert!(MeshGenerator::should_generate_face(
            Voxel::Brick,
            Voxel::Glass
        ));
        assert!(!MeshGenerator::should_generate_face(
            Voxel::Glass,
            Voxel::Stone
        ));
        assert!(MeshGenerator::should_generate_face(
            Voxel::Ice,
            Voxel::Glass
        ));
        assert!(MeshGenerator::should_generate_face(
            Voxel::Ice,
            Voxel::WaterSource
        ));
        assert!(MeshGenerator::should_generate_face(
            Voxel::Glass,
            Voxel::WaterDown
        ));
        assert!(!MeshGenerator::should_generate_face(
            Voxel::Glass,
            Voxel::Glass
        ));
        assert!(!MeshGenerator::should_generate_face(Voxel::Ice, Voxel::Ice));
        assert!(!MeshGenerator::should_generate_face(
            Voxel::WaterSource,
            Voxel::WaterSource
        ));
    }

    #[test]
    fn test_should_generate_face_water() {
        assert!(MeshGenerator::should_generate_face(
            Voxel::WaterSource,
            Voxel::WaterDown
        ));
        assert!(MeshGenerator::should_generate_face(
            Voxel::WaterDown,
            Voxel::WaterSource
        ));
        assert!(!MeshGenerator::should_generate_face(
            Voxel::WaterSource,
            Voxel::Brick
        ));
        assert!(MeshGenerator::should_generate_face(
            Voxel::Brick,
            Voxel::WaterSource
        ));
    }

    #[test]
    fn test_should_generate_top_face_solid() {
        assert!(!MeshGenerator::should_generate_top_face(
            Voxel::Boards,
            Voxel::Brick
        ));
        assert!(!MeshGenerator::should_generate_top_face(
            Voxel::Boards,
            Voxel::Boards
        ));
    }

    #[test]
    fn test_should_generate_top_face_air() {
        assert!(MeshGenerator::should_generate_top_face(
            Voxel::Boards,
            Voxel::None
        ));
    }

    #[test]
    fn test_should_generate_top_face_water() {
        assert!(MeshGenerator::should_generate_top_face(
            Voxel::Water1,
            Voxel::Brick
        ));
        assert!(!MeshGenerator::should_generate_face(
            Voxel::Water1,
            Voxel::Brick
        ));
    }

    #[test]
    fn test_special_object_marker_faces_match_none() {
        for voxel in [
            Voxel::Dirt,
            Voxel::Grass,
            Voxel::Stone,
            Voxel::Water2,
            Voxel::Glass,
            Voxel::Ice,
        ] {
            assert_eq!(
                MeshGenerator::should_generate_face(voxel, Voxel::None),
                MeshGenerator::should_generate_face(voxel, Voxel::SpecialObject),
            );
            assert_eq!(
                MeshGenerator::should_generate_top_face(voxel, Voxel::None),
                MeshGenerator::should_generate_top_face(voxel, Voxel::SpecialObject),
            );
        }
    }

    #[test]
    fn test_generate_quad_mesh() {
        let size = 10.0;
        let mesh = MeshGenerator::generate_quad_mesh(size);
        assert!(mesh.texture.is_none());

        for v in mesh.vertices {
            assert_eq!(v.position.z, 0.0);
            assert!(v.position.x.abs() <= size / 2.0);
            assert!(v.position.y.abs() <= size / 2.0);
        }
    }
}
