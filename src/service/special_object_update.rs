use macroquad::math::Vec3;

use crate::{
    graphics::renderer::Renderer,
    model::{
        location::{AreaLocation, InternalLocation},
        player_info::PlayerInfo,
        special_object::{SpecialObject, SpecialObjectType},
        user_settings::UserSettings,
        world::World,
    },
    service::{asset_manager::AssetManager, sound_manager::SoundId},
};

#[derive(Debug)]
enum UpdateSOEvent {
    ChangeDoorOpen {
        location: InternalLocation,
        open: f32,
        play_sound: Option<SoundId>,
    },
}

pub fn update_special_objects(
    world: &mut World,
    renderer: &mut Renderer,
    player_info: &PlayerInfo,
    asset_manager: &AssetManager,
    user_settings: &UserSettings,
    delta: f32,
) {
    let mut events = vec![];
    for area in world.get_areas() {
        let area_location = area.get_area_location();
        for so in area.get_special_objects() {
            if let Some(event) = check(area_location, so, player_info, delta) {
                events.push(event);
            };
        }
    }

    apply_events(&events, world, renderer, asset_manager, user_settings);
}

fn apply_events(
    events: &[UpdateSOEvent],
    world: &mut World,
    renderer: &mut Renderer,
    asset_manager: &AssetManager,
    user_settings: &UserSettings,
) {
    for event in events {
        match event {
            UpdateSOEvent::ChangeDoorOpen {
                location,
                open,
                play_sound,
            } => {
                if let Some(special) = world.get_special(*location) {
                    match &mut special.object_type {
                        SpecialObjectType::Door(door_so) => {
                            door_so.open_amount = *open;
                            renderer.update_special_object(world, *location);
                        }
                        SpecialObjectType::Torch(_) => {}
                    }
                }
                if let Some(sound_id) = *play_sound {
                    asset_manager
                        .sound_manager
                        .play_sound(sound_id, user_settings);
                }
            }
        }
    }
}

fn check(
    area_loc: AreaLocation,
    special_object: &SpecialObject,
    player_info: &PlayerInfo,
    delta: f32,
) -> Option<UpdateSOEvent> {
    let base_loc = special_object.get_base_local_location();
    match &special_object.object_type {
        SpecialObjectType::Door(door_so) => {
            const OPEN_DISTANCE: f32 = 3.5;
            const OPEN_SPEED: f32 = 4.5;
            const PLAY_SOUND_DISTANCE: f32 = 12.0;
            let location = World::convert_local_to_global_location(base_loc, area_loc);
            let so_pos: Vec3 = location.into();
            let distance_to_player = so_pos.distance(player_info.camera_controller.get_position());
            let should_open = distance_to_player < OPEN_DISTANCE;
            if (should_open && door_so.open_amount >= 1.0)
                || (!should_open && door_so.open_amount <= 0.0)
            {
                return None;
            }

            let (change_open, mut play_sound) = if should_open {
                (
                    OPEN_SPEED * delta,
                    if door_so.open_amount <= 0.0 {
                        Some(SoundId::DoorOpen)
                    } else {
                        None
                    },
                )
            } else {
                (
                    -OPEN_SPEED * delta,
                    if door_so.open_amount >= 1.0 {
                        Some(SoundId::DoorClose)
                    } else {
                        None
                    },
                )
            };

            let open_amount = (door_so.open_amount + change_open).clamp(0.0, 1.0);
            if distance_to_player > PLAY_SOUND_DISTANCE {
                play_sound = None;
            };

            Some(UpdateSOEvent::ChangeDoorOpen {
                location,
                open: open_amount,
                play_sound,
            })
        }
        SpecialObjectType::Torch(_) => None,
    }
}
