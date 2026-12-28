use std::rc::Rc;

use macroquad::{
    math::{Vec3, vec3},
    prelude::error,
};

use crate::{
    graphics::{
        rain_system::RainSystem, renderer::Renderer, sky::Sky,
        voxel_particle_system::VoxelParticleSystem,
    },
    interface::tutorial_messages::TutorialMessages,
    model::{
        area::AREA_HEIGHT,
        item_id::ItemId,
        location::Location,
        player_info::{PlayerInfo, PlayerWaterStatus},
        special_object::SpecialObject,
        voxel::Voxel,
        world::World,
    },
    service::{
        asset_manager::AssetManager,
        creatures::creature_manager::CreatureManager,
        persistence::{
            player_persistence::load_player_info, world_metadata_persistence::load_world_metadata,
        },
        physics::{
            falling_voxel_simulator::FallingVoxelSimulator,
            player_physics::will_new_voxel_cause_collision, voxel_simulator::VoxelSimulator,
            water_simulator::WaterSimulator,
        },
        raycast::RaycastResult,
        world_time::WorldTime,
    },
    utils::vector_to_location,
};

pub fn place_voxel(
    location: Location,
    voxel: Voxel,
    player_info: &mut PlayerInfo,
    world: &mut World,
    renderer: &mut Renderer,
    voxel_simulator: &mut VoxelSimulator,
    creature_manager: &CreatureManager,
) -> bool {
    debug_assert!(voxel != Voxel::None);
    let unable_to_place_voxel = check_unable_to_place_voxel(
        location,
        player_info,
        world,
        voxel_simulator,
        creature_manager,
    );

    if unable_to_place_voxel {
        return false;
    }

    world.set(location, voxel);
    renderer.update_location(world, location);
    voxel_simulator.update_location(location, world, renderer);
    player_info.start_action_animation();

    true
}

fn check_unable_to_place_voxel(
    location: Location,
    player_info: &mut PlayerInfo,
    world: &mut World,
    voxel_simulator: &mut VoxelSimulator,
    creature_manager: &CreatureManager,
) -> bool {
    world.get(location).is_solid()
        || will_new_voxel_cause_collision(player_info, location)
        || voxel_simulator.location_is_empty(location)
        || !creature_manager.check_can_place_voxel(location)
}

pub fn replace_voxel(
    location: Location,
    voxel: Voxel,
    player_info: &mut PlayerInfo,
    world: &mut World,
    renderer: &mut Renderer,
    voxel_simulator: &mut VoxelSimulator,
) -> Option<Voxel> {
    debug_assert!(voxel != Voxel::None);
    let to_be_replaced = world.get(location);
    if !to_be_replaced.is_solid()
        || to_be_replaced == Voxel::SpecialObject
        || location.z == AREA_HEIGHT as i32 - 1
        || to_be_replaced == voxel
    {
        return None;
    }

    world.set(location, voxel);
    renderer.update_location(world, location);
    voxel_simulator.update_location(location, world, renderer);
    player_info.start_action_animation();

    Some(to_be_replaced)
}

pub enum DestroyActionEvent {
    None,
    GainVoxel(Voxel),
    GainItem(ItemId),
    StartBomb(Location),
}

pub fn destroy_voxel(
    location: Location,
    player_info: &mut PlayerInfo,
    world: &mut World,
    renderer: &mut Renderer,
    voxel_simulator: &mut VoxelSimulator,
    voxel_particles: &mut VoxelParticleSystem,
) -> DestroyActionEvent {
    let voxel = world.get(location);
    if voxel == Voxel::None || location.z == AREA_HEIGHT as i32 - 1 {
        return DestroyActionEvent::None;
    }

    if voxel == Voxel::SpecialObject {
        return destroy_special_object(
            location,
            player_info,
            world,
            renderer,
            voxel_simulator,
            voxel_particles,
        );
    }

    world.set(location, Voxel::None);
    renderer.update_location(world, location);
    voxel_simulator.update_location(location, world, renderer);
    player_info.start_action_animation();

    if voxel == Voxel::Bomb {
        DestroyActionEvent::StartBomb(location)
    } else {
        voxel_particles.add_particles_for_destroyed(voxel, location, renderer.get_mesh_generator());
        DestroyActionEvent::GainVoxel(voxel)
    }
}

fn destroy_special_object(
    location: Location,
    player_info: &mut PlayerInfo,
    world: &mut World,
    renderer: &mut Renderer,
    voxel_simulator: &mut VoxelSimulator,
    voxel_particles: &mut VoxelParticleSystem,
) -> DestroyActionEvent {
    let Some(special_object) = world.get_special(location) else {
        error!(
            "Destroying special object voxel without a special object at {:?}",
            location
        );
        world.set(location, Voxel::None);
        renderer.update_location(world, location);
        return DestroyActionEvent::None;
    };
    let voxel_for_particles = special_object.object_type.get_voxel_for_particles();
    let item_id = special_object.object_type.get_item_id();
    let locations = special_object.calculate_global_locations(location.into());
    let base_location = locations[0];

    world.set(location, Voxel::None);
    for internal_location in locations.iter() {
        voxel_simulator.update_location((*internal_location).into(), world, renderer);
    }
    renderer.update_special_object(world, base_location);
    player_info.start_action_animation();
    voxel_particles.add_particles_for_destroyed(
        voxel_for_particles,
        location,
        renderer.get_mesh_generator(),
    );

    DestroyActionEvent::GainItem(item_id)
}

pub fn update_player_in_water(player_info: &mut PlayerInfo, world: &mut World) {
    const DEEP_WATER: [Voxel; 5] = [
        Voxel::WaterSource,
        Voxel::WaterSourceFull,
        Voxel::WaterDown,
        Voxel::Water1,
        Voxel::Water2,
    ];
    let player_location_head = player_info.camera_controller.get_camera_voxel_location();
    let player_location_legs = player_location_head.offset_z(1);

    if Voxel::WATER.contains(&world.get(player_location_head)) {
        player_info.water_status = PlayerWaterStatus::FullyInWater;
    } else if DEEP_WATER.contains(&world.get(player_location_legs)) {
        player_info.water_status = PlayerWaterStatus::PartiallyInWater;
    } else {
        player_info.water_status = PlayerWaterStatus::Dry;
    }
}

/// struct containing the loaded systems for the voxel engine
pub struct WorldSystems {
    pub world_time: WorldTime,
    pub renderer: Renderer,
    pub world: World,
    pub voxel_simulator: VoxelSimulator,
    pub creature_manager: CreatureManager,
    pub player_info: PlayerInfo,
    pub sky: Sky,
    pub tutorial_messages: TutorialMessages,
    pub rain_system: RainSystem,
}

/// loads the saved world data or initialises it if not saved
pub fn initialise_world_systems(
    world_name: impl Into<String>,
    asset_manager: Rc<AssetManager>,
) -> WorldSystems {
    let world_name = world_name.into();
    let (mut player_info, successful_load) = load_player_info(&world_name)
        .map(|info| (info, true))
        .unwrap_or_else(|| (PlayerInfo::new(Vec3::ZERO), false));

    player_info.camera_controller.set_focus(true);
    let (
        world_time,
        simulated_voxels,
        water_simulator,
        creature_manager,
        sky,
        tutorial_messages,
        rain_system,
    ) = if let Some(world_metadata) = load_world_metadata(&world_name) {
        (
            WorldTime::new(world_metadata.delta),
            world_metadata.simulated_voxels,
            world_metadata.water_simulator_dto.into(),
            CreatureManager::from_dto(world_metadata.creature_manager, &asset_manager.mesh_manager),
            Sky::from_dto(&asset_manager.texture_manager, world_metadata.sky_dto),
            world_metadata.tutorial_messages_dto.into(),
            RainSystem::from_dto(world_metadata.rain_system, &asset_manager.texture_manager),
        )
    } else {
        (
            WorldTime::default(),
            vec![],
            WaterSimulator::new(),
            CreatureManager::new(),
            Sky::new(&asset_manager.texture_manager),
            TutorialMessages::new(),
            RainSystem::new(&asset_manager.texture_manager),
        )
    };

    let renderer = Renderer::new(asset_manager.clone());
    let falling_voxel_simulator =
        FallingVoxelSimulator::new(simulated_voxels, renderer.get_mesh_generator());
    let voxel_simulator = VoxelSimulator::new(water_simulator, falling_voxel_simulator);
    let mut world = World::new(world_name);

    if !successful_load {
        put_player_on_ground(&mut player_info, &mut world);
    }

    WorldSystems {
        world_time,
        renderer,
        world,
        voxel_simulator,
        creature_manager,
        sky,
        player_info,
        tutorial_messages,
        rain_system,
    }
}

pub fn put_player_on_ground(player_info: &mut PlayerInfo, world: &mut World) {
    loop {
        let bottom_position = player_info.camera_controller.get_bottom_position();
        let bottom_location = vector_to_location(bottom_position);
        if bottom_location.z + 1 >= AREA_HEIGHT as i32 {
            return;
        }
        let voxel = world.get(bottom_location);

        if voxel != Voxel::None {
            player_info
                .camera_controller
                .set_position(bottom_position - vec3(0.0, 0.0, Voxel::SIZE));

            if Voxel::WATER.contains(&voxel) {
                world.set(bottom_location, Voxel::Stone);
            }
            return;
        } else {
            player_info
                .camera_controller
                .set_position(bottom_position + vec3(0.0, 0.0, Voxel::SIZE));
        }
    }
}

pub fn place_special_object(
    raycast_result: RaycastResult,
    special_object_item: ItemId,
    player_info: &mut PlayerInfo,
    world: &mut World,
    renderer: &mut Renderer,
    voxel_simulator: &mut VoxelSimulator,
    creature_manager: &CreatureManager,
) -> bool {
    if matches!(raycast_result, RaycastResult::NoneHit) {
        return false;
    }

    if let Some(held_item) = player_info.get_held_item()
        && !held_item.is_of_item_id(special_object_item)
    {
        error!("ERROR: Trying to place special object when not matching held item");
        return false;
    } else if player_info.get_held_item().is_none() {
        error!("ERROR: Trying to place special object when not holding anything");
        return false;
    }

    let place_location = match raycast_result {
        RaycastResult::Hit {
            first_non_empty: _,
            last_empty,
        } => last_empty,
        _ => unreachable!(),
    };

    let special_object = if let Some(obj) =
        SpecialObject::create(place_location, world, special_object_item, player_info)
    {
        obj
    } else {
        error!("Failed to created special object");
        return false;
    };

    let area_location = World::convert_global_to_area_location(place_location);
    let special_object_locations = special_object.calculate_global_locations(area_location);
    let unable_to_place_special_object = special_object_locations.iter().any(|location| {
        check_unable_to_place_voxel(
            (*location).into(),
            player_info,
            world,
            voxel_simulator,
            creature_manager,
        )
    });
    if unable_to_place_special_object {
        return false;
    }

    for internal_location in special_object_locations {
        let location: Location = internal_location.into();
        world.set(location, Voxel::SpecialObject);
        voxel_simulator.update_location(location, world, renderer);
        renderer.update_location(world, internal_location);
    }
    let base_location = special_object_locations[0];
    world.add_special_object(special_object, place_location);
    renderer.update_location(world, base_location);

    player_info.start_action_animation();
    player_info
        .inventory
        .reduce_selected_at(player_info.voxel_selector.get_selected_index());

    true
}
