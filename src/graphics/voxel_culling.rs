use macroquad::{
    camera::Camera3D,
    math::{Vec3, vec3},
};

use crate::model::{
    area::AREA_SIZE,
    location::{AreaLocation, InternalLocation, LOCATION_OFFSET, Location},
};

const VOXEL_RENDER_THRESHOLD: f32 = 0.71;
const VOXEL_PROXIMITY_THRESHOLD: f32 = 5.5;
const AREA_RENDER_THRESHOLD: f32 = 0.35;
const LOOK_DOWN_RENDER_MULTIPLIER: f32 = 0.5;

/// checks if the voxel is visible from the camera position
pub fn is_voxel_visible(
    internal_location: &InternalLocation,
    look: Vec3,
    camera_position: Vec3,
    max_distance: f32,
) -> bool {
    let voxel_location: Vec3 = Location::from(*internal_location).into();
    let direction_to_voxel = voxel_location - camera_position;

    let is_in_proximiity = direction_to_voxel.x.abs() <= VOXEL_PROXIMITY_THRESHOLD
        && direction_to_voxel.y.abs() <= VOXEL_PROXIMITY_THRESHOLD
        && direction_to_voxel.z.abs() <= VOXEL_PROXIMITY_THRESHOLD;
    if is_in_proximiity {
        return true;
    }

    let distance_to_voxel = direction_to_voxel.length();
    if distance_to_voxel > max_distance {
        return false;
    }

    let dot_product = direction_to_voxel.dot(look);

    // look . direction_to_voxel > VT * |direction_to_voxel|
    dot_product > VOXEL_RENDER_THRESHOLD * distance_to_voxel
}

pub fn is_area_visible(
    area_location: AreaLocation,
    camera: &Camera3D,
    look: Vec3,
    render_distance: f32,
) -> bool {
    let area_middle = [
        (area_location.x * AREA_SIZE + AREA_SIZE / 2) as i32 - LOCATION_OFFSET,
        (area_location.y * AREA_SIZE + AREA_SIZE / 2) as i32 - LOCATION_OFFSET,
    ];
    let area_vec = vec3(
        area_middle[0] as f32,
        area_middle[1] as f32,
        camera.target.z,
    );
    if camera.position.distance(area_vec) <= render_distance {
        return true;
    }

    let area_look = (area_vec - camera.position).normalize_or_zero();

    area_look.dot(look) >= AREA_RENDER_THRESHOLD
}

/// calculates the area render distance based on the camera look direction
pub fn calculate_area_render_distance(look: Vec3, render_size: u32) -> f32 {
    const DOWN: Vec3 = vec3(0.0, 0.0, 1.0);
    let dot_product = look.dot(DOWN).abs();
    // 1 - (1 - dot_product)^2
    let reverse_dot_product = 1.0 - dot_product;
    let dot_product_smooth = 1.0 - reverse_dot_product * reverse_dot_product;
    let render_distance = dot_product_smooth * (AREA_SIZE * render_size) as f32;

    (render_distance * LOOK_DOWN_RENDER_MULTIPLIER).max(AREA_SIZE as f32)
}
