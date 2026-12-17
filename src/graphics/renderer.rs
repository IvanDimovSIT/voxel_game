use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

use macroquad::{
    camera::{Camera3D, set_camera},
    math::Vec3,
    models::{Mesh, draw_mesh},
    prelude::debug,
};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use crate::{
    graphics::{
        height_map::HeightMap,
        shader_manager::SHADER_MANAGER_INSTANCE,
        special_object_mesh_generator::generate_mesh_for_special_object,
        voxel_culling::{calculate_area_render_distance, is_area_visible, is_voxel_visible},
        voxel_shader::VoxelUniformParams,
    },
    model::{
        area::{AREA_HEIGHT, AREA_SIZE, Area},
        inventory::ItemType,
        location::{AreaLocation, InternalLocation, Location},
        player_info::{PlayerInfo, PlayerWaterStatus},
        user_settings::UserSettings,
        voxel::Voxel,
        world::{SpecialObjectRenderInformation, World},
    },
    service::{
        asset_manager::AssetManager, camera_controller::CameraController, world_time::WorldTime,
    },
    utils::StackVec,
};

use super::mesh_generator::{FaceDirection, MeshGenerator};

const BACKLOG_THRESHOLD: usize = 100;
const AREAS_TO_LOAD_PER_FRAME: usize = 2;
const INCREASED_AREAS_TO_LOAD_PER_FRAME: usize = 5;

/// stores the face count, voxel type and mesh data
type MeshInfo = (u8, Voxel, Mesh);
type Meshes = HashMap<AreaLocation, RenderArea>;

pub struct RenderArea {
    mesh_map: HashMap<InternalLocation, MeshInfo>,
    special_objects: HashMap<InternalLocation, Mesh>,
    lights: HashSet<InternalLocation>,
}
impl RenderArea {
    pub fn new_empty() -> Self {
        Self {
            mesh_map: HashMap::new(),
            lights: HashSet::new(),
            special_objects: HashMap::new(),
        }
    }

    pub fn insert(&mut self, location: InternalLocation, mesh_info: MeshInfo) {
        if mesh_info.1 == Voxel::Lamp {
            self.lights.insert(location);
        } else {
            self.lights.remove(&location);
        }
        self.mesh_map.insert(location, mesh_info);
    }

    pub fn remove(&mut self, location: &InternalLocation) {
        self.lights.remove(location);
        self.mesh_map.remove(location);
    }
}

struct GeneratedMeshResult {
    pub mesh: Option<Mesh>,
    pub area_location: AreaLocation,
    pub face_count: usize,
}
impl GeneratedMeshResult {
    pub fn new_empty(area_location: AreaLocation) -> Self {
        Self {
            mesh: None,
            area_location,
            face_count: 0,
        }
    }
}

#[derive(Debug)]
pub struct RendererParams {
    pub world_light_level: f32,
    pub should_show_map: bool,
    pub explosion_positions: Vec<Vec3>,
    pub held_light_position: Option<Vec3>,
}

pub struct Renderer {
    meshes: Meshes,
    asset_manager: Rc<AssetManager>,
    mesh_generator: MeshGenerator,
    render_set: HashSet<AreaLocation>,
}
impl Renderer {
    pub fn new(asset_manager: Rc<AssetManager>) -> Self {
        Self {
            meshes: Meshes::new(),
            mesh_generator: MeshGenerator::new(asset_manager.clone()),
            render_set: HashSet::new(),
            asset_manager: asset_manager,
        }
    }

    pub fn unload_area(&mut self, area_location: AreaLocation) {
        let remove_result = self.meshes.remove(&area_location);
        if remove_result.is_none() {
            debug!("Area {:?} is already unloaded", area_location);
        }
        self.render_set.remove(&area_location);
    }

    fn add_area_to_load_queue(&mut self, area_location: AreaLocation) {
        if self.meshes.contains_key(&area_location) {
            return;
        }
        self.render_set.insert(area_location);
    }

    fn generate_mesh_for_voxel(
        &mut self,
        world: &mut World,
        global_location: InternalLocation,
        voxel: Voxel,
        cached_area: Option<&Area>,
    ) -> GeneratedMeshResult {
        let area_location = World::convert_global_to_area_location(global_location);

        if voxel == Voxel::None || voxel == Voxel::SpecialObject {
            return GeneratedMeshResult::new_empty(area_location);
        }

        let mut face_directions = StackVec::<FaceDirection, 6>::new();

        if MeshGenerator::should_generate_face(
            voxel,
            world.get_with_cache(global_location.offset_x(1), cached_area),
        ) {
            face_directions.push(FaceDirection::Left);
        }
        if MeshGenerator::should_generate_face(
            voxel,
            world.get_with_cache(global_location.offset_x(-1), cached_area),
        ) {
            face_directions.push(FaceDirection::Right);
        }
        if MeshGenerator::should_generate_face(
            voxel,
            world.get_with_cache(global_location.offset_y(1), cached_area),
        ) {
            face_directions.push(FaceDirection::Front);
        }
        if MeshGenerator::should_generate_face(
            voxel,
            world.get_with_cache(global_location.offset_y(-1), cached_area),
        ) {
            face_directions.push(FaceDirection::Back);
        }
        if global_location.z + 1 < AREA_HEIGHT
            && MeshGenerator::should_generate_face(
                voxel,
                world.get_with_cache(global_location.offset_z(1), cached_area),
            )
        {
            face_directions.push(FaceDirection::Down);
        }
        if global_location.z > 0
            && MeshGenerator::should_generate_top_face(
                voxel,
                world.get_with_cache(global_location.offset_z(-1), cached_area),
            )
        {
            face_directions.push(FaceDirection::Up);
        }

        if face_directions.is_empty() {
            return GeneratedMeshResult::new_empty(area_location);
        }

        let mesh = self
            .mesh_generator
            .generate_mesh(voxel, global_location, &face_directions);

        GeneratedMeshResult {
            mesh: Some(mesh),
            area_location,
            face_count: face_directions.len(),
        }
    }

    fn set_voxel_mesh(
        &mut self,
        area_location: AreaLocation,
        location: InternalLocation,
        mesh: Option<Mesh>,
        face_count: usize,
        voxel: Voxel,
    ) {
        debug_assert!((mesh.is_none() && face_count == 0) || (mesh.is_some() && face_count >= 1));

        let area = self
            .meshes
            .entry(area_location)
            .or_insert_with(RenderArea::new_empty);

        if let Some(some_mesh) = mesh {
            area.insert(location, (face_count as u8, voxel, some_mesh));
        } else {
            area.remove(&location);
        }
    }

    fn update_meshes_for_voxel(
        &mut self,
        world: &mut World,
        global_location: InternalLocation,
        voxel: Voxel,
        cached_area: Option<&Area>,
    ) {
        let meshing_result =
            self.generate_mesh_for_voxel(world, global_location, voxel, cached_area);
        self.set_voxel_mesh(
            meshing_result.area_location,
            global_location,
            meshing_result.mesh,
            meshing_result.face_count,
            voxel,
        );
    }

    fn update_meshes_for_special_object(&mut self, so_render_info: SpecialObjectRenderInformation) {
        let meshing_result = generate_mesh_for_special_object(&self.asset_manager, &so_render_info);
        let area_location = World::convert_global_to_area_location(so_render_info.base_location);
        let area = self
            .meshes
            .entry(area_location)
            .or_insert_with(RenderArea::new_empty);

        area.special_objects
            .insert(so_render_info.base_location, meshing_result);
    }

    fn remove_so(&mut self, location: InternalLocation) {
        if let Some(area) = self
            .meshes
            .get_mut(&World::convert_global_to_area_location(location))
        {
            area.special_objects.remove(&location);
        }
    }

    pub fn update_special_object(
        &mut self,
        world: &mut World,
        location: impl Into<InternalLocation>,
    ) {
        let location = location.into();
        let area_location = World::convert_global_to_area_location(location);
        if let Some(render_area) = self.meshes.get_mut(&area_location) {
            render_area.special_objects.remove(&location);
            if let Some(special_object) = world.get_special_object(location) {
                let mesh = generate_mesh_for_special_object(
                    &self.asset_manager,
                    &SpecialObjectRenderInformation {
                        base_location: location,
                        special_object: special_object.clone(),
                    },
                );
                render_area.special_objects.insert(location, mesh);
            }
        }
    }

    pub fn update_location(&mut self, world: &mut World, location: impl Into<InternalLocation>) {
        let internal_location = location.into();
        let (voxel, so_info) = world.get_render_information(internal_location);
        if let Some(voxel) = voxel {
            self.update_meshes_for_voxel(world, internal_location, voxel, None);
        }
        if let Some(so_info) = so_info {
            self.update_meshes_for_special_object(so_info);
        } else {
            self.remove_so(internal_location);
        }

        let mut neighbors = StackVec::<InternalLocation, 6>::new();
        neighbors.push(internal_location.offset_x(1));
        neighbors.push(internal_location.offset_x(-1));
        neighbors.push(internal_location.offset_y(1));
        neighbors.push(internal_location.offset_y(-1));
        if internal_location.z > 0 {
            neighbors.push(internal_location.offset_z(-1));
        }
        if internal_location.z < (AREA_HEIGHT - 1) {
            neighbors.push(internal_location.offset_z(1));
        }

        for neighbor in neighbors {
            let (voxel, so_info) = world.get_render_information(neighbor);
            if let Some(neighbour_voxel) = voxel {
                self.update_meshes_for_voxel(world, neighbor, neighbour_voxel, None);
            }
            if let Some(so_info) = so_info {
                self.update_meshes_for_special_object(so_info);
            } else {
                self.remove_so(neighbor);
            }
        }
    }

    /// loads the next areas in the load queue
    pub fn load_areas_in_queue(&mut self, world: &mut World, player_location: Location) {
        let player_area_location = AreaLocation::from(player_location);
        let number_of_areas_to_load = if self.render_set.len() >= BACKLOG_THRESHOLD {
            INCREASED_AREAS_TO_LOAD_PER_FRAME
        } else {
            AREAS_TO_LOAD_PER_FRAME
        };

        let compare_area_locations_by_manhattan_distance =
            |area_location1: &AreaLocation, area_location2: &AreaLocation| {
                let dist1 = player_area_location.manhattan_distance(*area_location1);
                let dist2 = player_area_location.manhattan_distance(*area_location2);
                dist1.cmp(&dist2)
            };

        let mut render_vec: Vec<_> = self.render_set.iter().copied().collect();
        render_vec.sort_unstable_by(compare_area_locations_by_manhattan_distance);
        let to_load = render_vec.into_iter().take(number_of_areas_to_load);

        for area_location in to_load {
            self.render_set.remove(&area_location);
            self.load_full_area(world, area_location);
        }
    }

    /// generates all the meshes for the area
    fn load_full_area(&mut self, world: &mut World, area_location: AreaLocation) {
        if self.meshes.contains_key(&area_location) {
            return;
        }

        let voxels = world.get_renderable_voxels_for_area(area_location);

        world.with_cached_area(area_location, |world, area| {
            for (location, voxel) in voxels {
                self.update_meshes_for_voxel(world, location, voxel, Some(area));
            }
            for so in area.get_special_objects() {
                let so_render_info = SpecialObjectRenderInformation {
                    base_location: World::convert_local_to_global_location(
                        so.get_base_local_location(),
                        area_location,
                    ),
                    special_object: so.clone(),
                };
                self.update_meshes_for_special_object(so_render_info);
            }
        });
    }

    /// returns an iterator of the voxel meshes to be rendered in an optimised order
    fn optimise_render_order<'a>(
        mesh_infos: &'a [(&'a InternalLocation, &'a MeshInfo)],
    ) -> impl Iterator<Item = (&'a InternalLocation, &'a MeshInfo)> {
        let mut groups: Vec<Vec<(&'a InternalLocation, &'a MeshInfo)>> =
            vec![vec![]; Voxel::MAX_VARIANTS];
        for pair in mesh_infos {
            let (_location, (_faces, voxel, _mesh)) = pair;
            let index = voxel.index();
            groups[index].push(*pair);
        }

        groups.into_iter().flatten()
    }

    /// determies the visible areas and sets the default world shader,
    /// normalises camera and sets it as the current one
    pub fn set_voxel_shader_and_find_visible_areas(
        &self,
        camera: &Camera3D,
        user_settings: &UserSettings,
        world: &World,
        height_map: &mut HeightMap,
        renderer_params: RendererParams,
    ) -> Vec<(&AreaLocation, &RenderArea)> {
        const MAX_RENDER_SIZE: u32 = 100;
        let render_size = if renderer_params.should_show_map {
            MAX_RENDER_SIZE
        } else {
            user_settings.get_render_distance()
        };
        let normalised_camera = CameraController::normalize_camera_3d(camera);
        set_camera(&normalised_camera);
        let look = (camera.target - camera.position).normalize_or_zero();

        let visible_areas = if renderer_params.should_show_map {
            self.meshes.iter().collect()
        } else {
            self.prepare_visible_areas(camera, look, render_size)
        };
        let height_map = if user_settings.has_dynamic_lighting() {
            let visible_areas_iter = visible_areas.iter().map(|(l, _)| **l);
            height_map.generate_height_map(world, visible_areas_iter, camera, user_settings)
        } else {
            height_map.get_empty_height_map()
        };
        debug_assert!(
            !renderer_params.should_show_map || renderer_params.held_light_position.is_none()
        );
        let lights = Self::prepare_lights(&visible_areas, renderer_params.held_light_position);
        let light_level = if renderer_params.should_show_map {
            WorldTime::MAX_LIGHT_LEVEL
        } else {
            renderer_params.world_light_level
        };

        SHADER_MANAGER_INSTANCE
            .voxel_shader
            .set_voxel_material(VoxelUniformParams {
                camera,
                render_size,
                light_level,
                lights: &lights,
                height_map,
                has_dynamic_lighting: user_settings.has_dynamic_lighting(),
                show_map: renderer_params.should_show_map,
                explosions: renderer_params.explosion_positions,
            });

        visible_areas
    }

    /// returns the number of rendered areas and faces
    pub fn render_voxels(
        &self,
        camera: &Camera3D,
        player_info: &PlayerInfo,
        user_settings: &UserSettings,
        visible_areas: &Vec<(&AreaLocation, &RenderArea)>,
        should_show_map: bool,
    ) -> (usize, usize) {
        let render_size = user_settings.get_render_distance();
        let look = (camera.target - camera.position).normalize_or_zero();

        for (_, render_area) in visible_areas.iter() {
            for so_mesh in render_area.special_objects.values() {
                draw_mesh(so_mesh);
            }
        }

        let visible_voxels = if should_show_map {
            visible_areas
                .iter()
                .flat_map(|(_, y)| &y.mesh_map)
                .collect()
        } else {
            Self::filter_visible_voxels(
                camera.position,
                look,
                visible_areas,
                render_size,
                player_info,
            )
        };
        let optimised_voxel_meshes = Self::optimise_render_order(&visible_voxels);

        let mut faces_visible: usize = 0;
        for (_location, (face_count, _, mesh)) in optimised_voxel_meshes {
            debug_assert!(*face_count > 0, "Meshes map is storing empty voxels");
            faces_visible += *face_count as usize;
            draw_mesh(mesh);
        }

        if !should_show_map {
            self.draw_held_voxel(player_info, look);
        }

        (visible_areas.len(), faces_visible)
    }

    fn draw_held_voxel(&self, player_info: &PlayerInfo, look: Vec3) {
        if let Some(item) = player_info.get_held_item() {
            let mesh = match item.item_type {
                ItemType::Voxel(voxel) => {
                    self.mesh_generator
                        .generate_mesh_for_held_voxel(voxel, player_info, look)
                }
                ItemType::Item(item_id) => {
                    self.mesh_generator
                        .generate_mesh_for_held_item(item_id, player_info, look)
                }
            };

            draw_mesh(&mesh);
        }
    }

    pub fn get_voxel_face_count(&self) -> usize {
        self.meshes
            .values()
            .flat_map(|areas| areas.mesh_map.values())
            .map(|voxel_meshes| voxel_meshes.0 as usize)
            .sum()
    }

    pub fn get_areas_waiting_to_be_rendered(&self) -> usize {
        self.render_set.len()
    }

    /// performs a blocking area loading operation
    pub fn load_all_blocking(&mut self, world: &mut World, areas: &[AreaLocation]) {
        for area_location in areas {
            self.load_full_area(world, *area_location);
        }
    }

    pub fn update_loaded_areas(&mut self, areas: &[AreaLocation]) {
        for area_location in areas {
            self.add_area_to_load_queue(*area_location);
        }

        let areas_to_unload: Vec<_> = self
            .meshes
            .keys()
            .filter(|loaded| !areas.contains(loaded))
            .copied()
            .collect();

        for area_location in areas_to_unload {
            self.render_set.remove(&area_location);
            self.unload_area(area_location);
        }
    }

    pub fn get_mesh_generator(&self) -> &MeshGenerator {
        &self.mesh_generator
    }

    fn prepare_lights(
        render_areas: &[(&AreaLocation, &RenderArea)],
        held_light_position: Option<Vec3>,
    ) -> Vec<Vec3> {
        held_light_position
            .into_iter()
            .chain(
                render_areas
                    .iter()
                    .flat_map(|(_, area)| area.lights.iter().copied())
                    .map(Vec3::from),
            )
            .collect()
    }

    /// prepares the areas that are visible to the camera
    fn prepare_visible_areas(
        &self,
        camera: &Camera3D,
        look: Vec3,
        render_size: u32,
    ) -> Vec<(&AreaLocation, &RenderArea)> {
        let area_render_distance = calculate_area_render_distance(look, render_size);

        self.meshes
            .iter()
            .filter(|(area, _meshes)| is_area_visible(**area, camera, look, area_render_distance))
            .collect()
    }

    /// filters the visible voxels based on the camera position and look direction
    fn filter_visible_voxels<'a>(
        camera_position: Vec3,
        look: Vec3,
        visible_areas: &'a Vec<(&'a AreaLocation, &'a RenderArea)>,
        render_size: u32,
        player_info: &PlayerInfo,
    ) -> Vec<(&'a InternalLocation, &'a MeshInfo)> {
        let render_distance = (render_size * AREA_SIZE) as f32;

        visible_areas
            .par_iter()
            .flat_map(|(_, y)| &y.mesh_map)
            .filter(|(location, (_face_count, voxel, _mesh))| {
                !(player_info.water_status == PlayerWaterStatus::FullyInWater
                    && Voxel::WATER.contains(voxel))
                    && is_voxel_visible(location, look, camera_position, render_distance)
            })
            .collect()
    }
}
