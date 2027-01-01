use std::f32::{self, consts::PI, consts::TAU};

use macroquad::{
    math::{Vec3, vec3},
    models::Mesh,
};

use crate::utils::mix;

const WORLD_UP: Vec3 = vec3(0.0, 0.0, -1.0);

pub fn interpolate_meshes(result: &mut Mesh, start: &Mesh, end: &Mesh, coef: f32) {
    debug_assert_eq!(start.vertices.len(), end.vertices.len());
    debug_assert_eq!(start.vertices.len(), result.vertices.len());

    let iter = result
        .vertices
        .iter_mut()
        .zip(start.vertices.iter())
        .zip(end.vertices.iter());
    for ((result, start), end) in iter {
        result.normal = mix(start.normal, end.normal, coef);
        result.position = mix(start.position, end.position, coef);
    }
}

pub fn clone_mesh(mesh: &Mesh) -> Mesh {
    Mesh {
        vertices: mesh.vertices.clone(),
        indices: mesh.indices.clone(),
        texture: mesh.texture.clone(),
    }
}

/// rotates a mesh and it's direction around z, angle must be in range (0.0 .. TAU)
pub fn rotate_around_z_with_direction(
    mesh: &mut Mesh,
    direction: &mut Vec3,
    origin: Vec3,
    angle: f32,
) {
    debug_assert!(angle >= 0.0);
    debug_assert!(angle <= TAU);
    if angle <= f32::EPSILON {
        return;
    }

    let (sin_a, cos_a) = angle.sin_cos();
    rotate_mesh(mesh, origin, sin_a, cos_a);
    rotate_direction(direction, sin_a, cos_a);
}

/// rotates a mesh around y, angle must be in range (0.0 .. TAU)
pub fn rotate_around_y(mesh: &mut Mesh, origin: Vec3, angle: f32) {
    debug_assert!(angle >= 0.0);
    debug_assert!(angle <= TAU);
    if angle <= f32::EPSILON {
        return;
    }

    let (sin_a, cos_a) = angle.sin_cos();

    for v in &mut mesh.vertices {
        let p = &mut v.position;

        let dx = p.x - origin.x;
        let dz = p.z - origin.z;

        let new_x = dx * cos_a + dz * sin_a;
        let new_z = -dx * sin_a + dz * cos_a;

        p.x = origin.x + new_x;
        p.z = origin.z + new_z;

        let n = &mut v.normal;
        let (nx, nz) = (n.x, n.z);
        n.x = nx * cos_a + nz * sin_a;
        n.z = -nx * sin_a + nz * cos_a;
    }
}

/// rotates a mesh around z, angle must be in range (0.0 .. TAU)
pub fn rotate_around_z(mesh: &mut Mesh, origin: Vec3, angle: f32) {
    debug_assert!(angle >= 0.0);
    debug_assert!(angle <= TAU);
    if angle <= f32::EPSILON {
        return;
    }

    let (sin_a, cos_a) = angle.sin_cos();
    rotate_mesh(mesh, origin, sin_a, cos_a);
}

fn rotate_mesh(mesh: &mut Mesh, origin: Vec3, sin: f32, cos: f32) {
    for v in &mut mesh.vertices {
        let p = &mut v.position;

        let dx = p.x - origin.x;
        let dy = p.y - origin.y;

        let new_x = dx * cos - dy * sin;
        let new_y = dx * sin + dy * cos;

        p.x = origin.x + new_x;
        p.y = origin.y + new_y;

        let n = &mut v.normal;
        let (nx, ny) = (n.x, n.y);
        n.x = nx * cos - ny * sin;
        n.y = nx * sin + ny * cos;
    }
}

fn rotate_direction(direction: &mut Vec3, sin: f32, cos: f32) {
    debug_assert!(direction.is_normalized());
    let dir_x = direction.x;
    let dir_y = direction.y;

    direction.x = dir_x * cos - dir_y * sin;
    direction.y = dir_x * sin + dir_y * cos;
    *direction = direction.normalize_or_zero();
}

pub fn move_mesh(mesh: &mut Mesh, by: Vec3) {
    for v in &mut mesh.vertices {
        v.position += by;
    }
}

/// rotates a mesh to face `towards`, uses Rodrigues' rotation formula
pub fn rotate_mesh_towards(
    mesh: &mut Mesh,
    mesh_direction: Vec3,
    mesh_origin: Vec3,
    towards: Vec3,
) {
    let source = mesh_direction.normalize_or_zero();
    let destination = (towards - mesh_origin).normalize_or_zero();

    if source.length() <= f32::EPSILON || destination.length() <= f32::EPSILON {
        return;
    }

    let dot = source.dot(destination).clamp(-1.0, 1.0);

    if (dot - 1.0).abs() <= f32::EPSILON {
        return;
    }

    let cross = source.cross(destination);
    let cross_len = cross.length();

    let (axis, angle) = if cross_len <= 1e-6 {
        if dot < 0.0 {
            let arbitrary = if source.x.abs() < 0.9 {
                Vec3::new(1.0, 0.0, 0.0)
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            };
            let perp = source.cross(arbitrary).normalize_or_zero();
            (perp, PI)
        } else {
            return;
        }
    } else {
        (cross / cross_len, cross_len.atan2(dot))
    };

    let (sin_a, cos_a) = angle.sin_cos();

    let rotate = |r: Vec3| r * cos_a + axis.cross(r) * sin_a + axis * (axis.dot(r) * (1.0 - cos_a));

    for v in &mut mesh.vertices {
        v.position = mesh_origin + rotate(v.position - mesh_origin);

        let n = rotate(vec3(v.normal.x, v.normal.y, v.normal.z));
        v.normal.x = n.x;
        v.normal.y = n.y;
        v.normal.z = n.z;
    }
}

pub fn scale_mesh(mesh: &mut Mesh, mesh_origin: Vec3, amount: f32) {
    debug_assert!(amount >= 0.0);
    for v in &mut mesh.vertices {
        v.position -= mesh_origin;
        v.position *= amount;
        v.position += mesh_origin;
    }
}

pub fn rotate_towards_keep_up(mesh: &mut Mesh, mesh_origin: Vec3, towards: Vec3) {
    let forward = (towards - mesh_origin).normalize_or_zero();
    if forward.length_squared() <= f32::EPSILON {
        return;
    }

    let mut right = WORLD_UP.cross(forward);
    if right.length_squared() <= f32::EPSILON {
        right = Vec3::X;
    }
    let right = right.normalize();

    let up = forward.cross(right);

    for v in &mut mesh.vertices {
        let r = v.position - mesh_origin;
        v.position = mesh_origin + right * r.x + up * r.y + forward * r.z;

        let n = right * v.normal.x + up * v.normal.y + forward * v.normal.z;
        v.normal.x = n.x;
        v.normal.y = n.y;
        v.normal.z = n.z;
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{PI, TAU};

    use macroquad::{math::vec3, models::Vertex};

    use crate::graphics::mesh_generator::MeshGenerator;

    use super::*;

    const LIMIT: f32 = 0.0001;

    #[test]
    fn test_interpolate_meshes() {
        let start = quad_with_normal(vec3(1.0, 0.0, 0.0));
        let mut end = quad_with_normal(vec3(0.0, 1.0, 0.0));
        move_mesh(&mut end, vec3(4.0, -8.0, 2.0));

        for coef in [0.0, 0.25, 0.5, 1.0] {
            let mut result = clone_mesh(&start);
            interpolate_meshes(&mut result, &start, &end, coef);

            assert_eq!(result.vertices.len(), start.vertices.len());
            assert_eq!(result.indices, start.indices);

            let vertices = start.vertices.iter().zip(end.vertices.iter());
            for (res, (s, e)) in result.vertices.iter().zip(vertices) {
                assert_vec_equals(res.position, e.position.lerp(s.position, coef));
                assert_vec_equals(normal_of(res), normal_of(e).lerp(normal_of(s), coef));
                assert_eq!(res.color, s.color);
                assert_eq!(res.uv, s.uv);
            }
        }
    }

    #[test]
    fn test_move_mesh() {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);
        let mesh_copy = MeshGenerator::generate_quad_mesh(1.0);

        move_mesh(&mut mesh, vec3(1.0, 2.0, 3.0));

        for (new, original) in mesh.vertices.iter().zip(mesh_copy.vertices.iter()) {
            assert_eq!(new.normal, original.normal);
            assert_eq!(new.color, original.color);
            assert_eq!(new.uv, original.uv);
            assert_eq!(new.position.x, original.position.x + 1.0);
            assert_eq!(new.position.y, original.position.y + 2.0);
            assert_eq!(new.position.z, original.position.z + 3.0);
        }

        assert_eq!(mesh.indices, mesh_copy.indices);
    }

    #[test]
    fn test_move_mesh_zero() {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);
        let mesh_copy = MeshGenerator::generate_quad_mesh(1.0);

        move_mesh(&mut mesh, Vec3::ZERO);

        assert_mesh_eq(&mesh, &mesh_copy);
    }

    #[test]
    fn test_rotate_around_z_with_direction_no_rotation() {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);
        let mut direction = vec3(1.0, 1.0, 1.0).normalize_or_zero();
        let mesh_copy = MeshGenerator::generate_quad_mesh(1.0);
        let direction_copy = direction.clone();

        rotate_around_z_with_direction(&mut mesh, &mut direction, vec3(0.0, 0.0, 0.0), 0.0);

        assert_mesh_eq(&mesh, &mesh_copy);
        assert_vec_equals(direction, direction_copy);
    }

    #[test]
    fn test_rotate_around_z_with_direction_full_rotation() {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);
        let mut direction = vec3(1.0, 1.0, 1.0).normalize_or_zero();
        let mesh_copy = MeshGenerator::generate_quad_mesh(1.0);
        let direction_copy = direction.clone();

        rotate_around_z_with_direction(&mut mesh, &mut direction, vec3(0.0, 0.0, 0.0), TAU);

        assert_mesh_eq(&mesh, &mesh_copy);
        assert_vec_equals(direction, direction_copy);
    }

    #[test]
    fn test_rotate_around_z_with_direction_pi() {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);
        let mut direction = vec3(1.0, 1.0, 1.0).normalize_or_zero();
        let mesh_copy = MeshGenerator::generate_quad_mesh(1.0);
        let direction_copy = direction.clone();

        rotate_around_z_with_direction(&mut mesh, &mut direction, vec3(0.0, 0.0, 0.0), PI);

        for (v1, v2) in mesh.vertices.iter().zip(mesh_copy.vertices.iter()) {
            assert_eq!(v1.color, v2.color);
            assert_eq!(v1.uv, v2.uv);
            assert!((v1.position.x + v2.position.x).abs() < LIMIT);
            assert!((v1.position.y + v2.position.y).abs() < LIMIT);
            assert!((v1.position.z - v2.position.z).abs() < LIMIT);

            assert!((v1.normal.x + v2.normal.x).abs() < LIMIT);
            assert!((v1.normal.y + v2.normal.y).abs() < LIMIT);
            assert!((v1.normal.z - v2.normal.z).abs() < LIMIT);
        }

        assert_eq!(mesh.indices, mesh_copy.indices);

        assert!((direction.x + direction_copy.x).abs() < LIMIT);
        assert!((direction.y + direction_copy.y).abs() < LIMIT);
        assert!((direction.z - direction_copy.z).abs() < LIMIT);
    }

    #[test]
    fn test_rotate_around_z_rotates_normals() {
        let mut mesh = quad_with_normal(vec3(1.0, 0.0, 0.0));

        rotate_around_z(&mut mesh, vec3(5.0, 5.0, 0.0), PI / 2.0);

        for v in &mesh.vertices {
            assert_vec_equals(normal_of(v), vec3(0.0, 1.0, 0.0));
        }
    }

    #[test]
    fn test_rotate_around_z_keeps_vertical_normals() {
        let mut mesh = quad_with_normal(vec3(0.0, 0.0, -1.0));

        rotate_around_z(&mut mesh, Vec3::ZERO, 1.234);

        for v in &mesh.vertices {
            assert_vec_equals(normal_of(v), vec3(0.0, 0.0, -1.0));
        }
    }

    #[test]
    fn test_rotate_around_z_normals_follow_positions() {
        let original = quad_with_normal(vec3(1.0, 2.0, 3.0).normalize());
        let mut mesh = quad_with_normal(vec3(1.0, 2.0, 3.0).normalize());

        rotate_around_z(&mut mesh, vec3(3.0, -2.0, 1.0), 1.0);

        assert_normals_follow_positions(&original, &mesh);
    }

    #[test]
    fn test_rotate_around_z_with_direction_normals_follow_positions() {
        let original = quad_with_normal(vec3(1.0, 2.0, 3.0).normalize());
        let mut mesh = quad_with_normal(vec3(1.0, 2.0, 3.0).normalize());
        let mut direction = vec3(1.0, 0.0, 0.0);

        rotate_around_z_with_direction(&mut mesh, &mut direction, vec3(3.0, -2.0, 1.0), 2.5);

        assert_normals_follow_positions(&original, &mesh);
    }

    #[test]
    fn test_rotate_mesh_towards_rotates_normals() {
        let mut mesh = quad_with_normal(vec3(1.0, 0.0, 0.0));

        rotate_mesh_towards(
            &mut mesh,
            vec3(1.0, 0.0, 0.0),
            Vec3::ZERO,
            vec3(0.0, 5.0, 0.0),
        );

        for v in &mesh.vertices {
            assert_vec_equals(normal_of(v), vec3(0.0, 1.0, 0.0));
        }
    }

    #[test]
    fn test_rotate_mesh_towards_opposite_direction_flips_normals() {
        let mut mesh = quad_with_normal(vec3(1.0, 0.0, 0.0));

        rotate_mesh_towards(
            &mut mesh,
            vec3(1.0, 0.0, 0.0),
            Vec3::ZERO,
            vec3(-5.0, 0.0, 0.0),
        );

        for v in &mesh.vertices {
            assert_vec_equals(normal_of(v), vec3(-1.0, 0.0, 0.0));
        }
    }

    #[test]
    fn test_rotate_mesh_towards_normals_follow_positions() {
        let original = quad_with_normal(vec3(1.0, 2.0, 3.0).normalize());
        let mut mesh = quad_with_normal(vec3(1.0, 2.0, 3.0).normalize());

        rotate_mesh_towards(
            &mut mesh,
            vec3(1.0, 0.0, 0.0),
            vec3(0.5, 0.5, 0.0),
            vec3(0.5, 3.0, 2.0),
        );

        assert_normals_follow_positions(&original, &mesh);
    }

    #[test]
    fn test_rotate_towards_keep_up_rotates_normals() {
        let mut mesh = quad_with_normal(vec3(0.0, 0.0, 1.0));

        rotate_towards_keep_up(&mut mesh, vec3(2.0, 2.0, 0.0), vec3(3.0, 3.0, 0.0));

        for v in &mesh.vertices {
            assert_vec_equals(normal_of(v), vec3(1.0, 1.0, 0.0).normalize());
        }
    }

    #[test]
    fn test_rotate_towards_keep_up_normals_follow_positions() {
        let original = quad_with_normal(vec3(1.0, 2.0, 3.0).normalize());
        let mut mesh = quad_with_normal(vec3(1.0, 2.0, 3.0).normalize());

        rotate_towards_keep_up(&mut mesh, vec3(0.5, 0.5, 0.0), vec3(2.0, -1.0, 1.0));

        assert_normals_follow_positions(&original, &mesh);
    }

    #[test]
    fn test_move_mesh_keeps_normals_of_rotated_mesh() {
        let mut mesh = quad_with_normal(vec3(1.0, 0.0, 0.0));

        rotate_around_z(&mut mesh, Vec3::ZERO, PI / 2.0);
        move_mesh(&mut mesh, vec3(10.0, -4.0, 2.0));

        for v in &mesh.vertices {
            assert_vec_equals(normal_of(v), vec3(0.0, 1.0, 0.0));
        }
    }

    #[test]
    #[should_panic]
    fn test_rotate_around_z_angle_less_than_zero() {
        test_rotate_around_z_invalid_angle(-0.1);
    }

    #[test]
    #[should_panic]
    fn test_rotate_around_z_angle_more_than_tau() {
        test_rotate_around_z_invalid_angle(TAU + 0.1);
    }

    #[test]
    fn test_scale_mesh_no_change() {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);
        let mesh_copy = MeshGenerator::generate_quad_mesh(1.0);

        scale_mesh(&mut mesh, Vec3::ZERO, 1.0);

        assert_mesh_eq(&mesh, &mesh_copy);
    }

    #[test]
    fn test_scale_mesh_greater() {
        let mesh = MeshGenerator::generate_quad_mesh(1.0);
        let mesh_copy = MeshGenerator::generate_quad_mesh(1.0);

        let scale = 2.5;
        let origin = Vec3::ZERO;

        test_scale(mesh, mesh_copy, scale, origin);
    }

    #[test]
    fn test_scale_mesh_smaller() {
        let mesh = MeshGenerator::generate_quad_mesh(1.0);
        let mesh_copy = MeshGenerator::generate_quad_mesh(1.0);

        let scale = 0.3;
        let origin = Vec3::ZERO;

        test_scale(mesh, mesh_copy, scale, origin);
    }

    #[test]
    fn test_rotate_towards_keep_up() {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);
        let mesh_copy = MeshGenerator::generate_quad_mesh(1.0);
        let origin = Vec3::ZERO;
        let target = vec3(1.0, 1.0, 0.0);

        rotate_towards_keep_up(&mut mesh, origin, target);

        for (scaled, original) in mesh.vertices.iter().zip(mesh_copy.vertices.iter()) {
            assert_eq!(scaled.color, original.color);
            assert_eq!(scaled.uv, original.uv);
            assert_ne!(scaled.position, original.position);
        }

        assert_normals_follow_positions(&mesh_copy, &mesh);
    }

    #[test]
    #[should_panic]
    fn test_scale_mesh_negative() {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);

        scale_mesh(&mut mesh, Vec3::ZERO, -1.0);
    }

    fn test_scale(mut mesh: Mesh, mesh_copy: Mesh, scale: f32, origin: Vec3) {
        scale_mesh(&mut mesh, origin, scale);

        for (scaled, original) in mesh.vertices.iter().zip(mesh_copy.vertices.iter()) {
            assert_eq!(scaled.normal, original.normal);
            assert_eq!(scaled.color, original.color);
            assert_eq!(scaled.uv, original.uv);

            assert!((scaled.position.x - original.position.x * scale).abs() < LIMIT);
            assert!((scaled.position.y - original.position.y * scale).abs() < LIMIT);
            assert!((scaled.position.z - original.position.z * scale).abs() < LIMIT);
        }

        assert_eq!(mesh.indices, mesh_copy.indices);
    }

    fn test_rotate_around_z_invalid_angle(angle: f32) {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);
        rotate_around_z(&mut mesh, Vec3::ZERO, angle);
    }

    fn quad_with_normal(normal: Vec3) -> Mesh {
        let mut mesh = MeshGenerator::generate_quad_mesh(1.0);
        for v in &mut mesh.vertices {
            v.normal.x = normal.x;
            v.normal.y = normal.y;
            v.normal.z = normal.z;
        }
        mesh
    }

    fn normal_of(v: &Vertex) -> Vec3 {
        vec3(v.normal.x, v.normal.y, v.normal.z)
    }

    fn assert_normals_follow_positions(before: &Mesh, after: &Mesh) {
        let first_before = before.vertices[0].position;
        let first_after = after.vertices[0].position;

        for (b, a) in before.vertices.iter().zip(after.vertices.iter()) {
            let normal_before = normal_of(b);
            let normal_after = normal_of(a);

            assert!((normal_before.length() - normal_after.length()).abs() < LIMIT);

            let dot_before = normal_before.dot(b.position - first_before);
            let dot_after = normal_after.dot(a.position - first_after);
            assert!((dot_before - dot_after).abs() < LIMIT);
        }
    }

    fn assert_mesh_eq(mesh1: &Mesh, mesh2: &Mesh) {
        for (v1, v2) in mesh1.vertices.iter().zip(mesh2.vertices.iter()) {
            assert_eq!(v1.normal, v2.normal);
            assert_eq!(v1.color, v2.color);
            assert_eq!(v1.uv, v2.uv);
            assert_vec_equals(v1.position, v2.position);
        }

        assert_eq!(mesh1.indices, mesh2.indices);
    }

    fn assert_vec_equals(v1: Vec3, v2: Vec3) {
        assert!((v1.x - v2.x).abs() < LIMIT);
        assert!((v1.y - v2.y).abs() < LIMIT);
        assert!((v1.z - v2.z).abs() < LIMIT);
    }
}
