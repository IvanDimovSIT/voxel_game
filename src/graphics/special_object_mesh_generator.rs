use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use macroquad::{
    math::{Vec3, vec3},
    models::Mesh,
};

use crate::{
    graphics::{mesh_manager::MeshId, mesh_transformer},
    model::{
        location::InternalLocation,
        special_object::{DoorSO, SpecialObjectType, TorchSO},
        world::SpecialObjectRenderInformation,
    },
    service::asset_manager::AssetManager,
    utils::mix,
};

pub fn generate_mesh_for_special_object(
    asset_manager: &AssetManager,
    special_object_render_information: &SpecialObjectRenderInformation,
) -> Mesh {
    let base_location = special_object_render_information.base_location;
    match &special_object_render_information.special_object.object_type {
        SpecialObjectType::Door(door_so) => {
            generate_mesh_for_door(base_location, door_so, asset_manager)
        }
        SpecialObjectType::Torch(torch_so) => {
            generate_mesh_for_torch(base_location, torch_so, asset_manager)
        }
    }
}

fn generate_mesh_for_door(
    base_location: InternalLocation,
    door_so: &DoorSO,
    asset_manager: &AssetManager,
) -> Mesh {
    let pos = base_location.into();
    let base_hinge_pos = pos - vec3(0.43, 0.43, 0.0);
    let hinge_pos = rotate_point_around_z(base_hinge_pos, pos, door_so.rotation);
    let open_rotation = TAU - mix(FRAC_PI_2, 0.0, door_so.open_amount);

    let mut mesh = asset_manager.mesh_manager.create_at(MeshId::Door, pos);
    mesh_transformer::rotate_around_z(&mut mesh, pos, door_so.rotation);
    mesh_transformer::rotate_around_z(&mut mesh, hinge_pos, open_rotation);

    mesh
}

fn generate_mesh_for_torch(
    base_location: InternalLocation,
    torch: &TorchSO,
    asset_manager: &AssetManager,
) -> Mesh {
    const OFFSET: Vec3 = vec3(0.13, 0.0, 0.0);
    let voxel_pos = base_location.into();

    if *torch == TorchSO::Vertical {
        return asset_manager
            .mesh_manager
            .create_at(MeshId::Torch, voxel_pos);
    }
    let torch_pos = voxel_pos + OFFSET;
    let mut mesh = asset_manager
        .mesh_manager
        .create_at(MeshId::Torch, torch_pos);
    mesh_transformer::rotate_around_y(&mut mesh, torch_pos, FRAC_PI_4);

    let z_angle = match torch {
        TorchSO::Left => PI,
        TorchSO::Front => FRAC_PI_2,
        TorchSO::Right => 0.0,
        TorchSO::Back => 1.5 * PI,
        TorchSO::Vertical => unreachable!(),
    };
    mesh_transformer::rotate_around_z(&mut mesh, voxel_pos, z_angle);

    mesh
}

fn rotate_point_around_z(point: Vec3, origin: Vec3, angle: f32) -> Vec3 {
    let (sin, cos) = angle.sin_cos();
    let offset = point - origin;

    vec3(
        origin.x + offset.x * cos - offset.y * sin,
        origin.y + offset.x * sin + offset.y * cos,
        point.z,
    )
}
