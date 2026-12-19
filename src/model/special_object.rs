use std::f32::consts::FRAC_PI_2;

use bincode::{Decode, Encode};
use macroquad::math::Vec3;

use crate::{
    model::{
        item_id::ItemId,
        location::{AreaLocation, InternalLocation, Location},
        player_info::PlayerInfo,
        world::World,
    },
    utils::StackVec,
};

#[derive(Debug, Clone, Encode, Decode)]
pub struct DoorSO {
    pub rotation: f32,
    pub open_amount: f32,
}
impl DoorSO {
    pub fn new(location: Location, player_pos: Vec3) -> Self {
        const OFFSET_TO_FACE_PLAYER: i32 = 2;
        let door_pos: Vec3 = location.into();

        let to_player = player_pos - door_pos;

        let angle = to_player.y.atan2(to_player.x);

        let quarter_turns = (angle / FRAC_PI_2).round() as i32 + OFFSET_TO_FACE_PLAYER;
        let rotation = quarter_turns.rem_euclid(4) as f32 * FRAC_PI_2;

        Self {
            open_amount: 0.0,
            rotation,
        }
    }
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct TorchSO {}

#[derive(Debug, Clone, Encode, Decode)]
pub enum SpecialObjectType {
    Door(DoorSO),
    Torch(TorchSO),
}
impl SpecialObjectType {
    pub fn get_offsets(&self) -> StackVec<Location, 2> {
        let mut vec = StackVec::new();
        vec.push(Location::new(0, 0, 0));
        match &self {
            SpecialObjectType::Door(_) => vec.push(Location::new(0, 0, -1)),
            SpecialObjectType::Torch(_) => {}
        }

        vec
    }

    pub fn get_item_id(&self) -> ItemId {
        match &self {
            SpecialObjectType::Door(_) => ItemId::Door,
            SpecialObjectType::Torch(_) => ItemId::Torch,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SpecialObject {
    pub local_locations: StackVec<InternalLocation, 2>,
    pub object_type: SpecialObjectType,
}
impl SpecialObject {
    pub fn get_base_local_location(&self) -> InternalLocation {
        self.local_locations[0]
    }

    pub fn calculate_global_locations(
        &self,
        area_location: AreaLocation,
    ) -> StackVec<InternalLocation, 2> {
        let iter = self
            .local_locations
            .iter()
            .map(|local| World::convert_local_to_global_location(*local, area_location));
        let mut result = StackVec::new();
        for l in iter {
            result.push(l);
        }

        result
    }

    pub fn create(location: Location, item: ItemId, player_info: &PlayerInfo) -> Option<Self> {
        let object_type = match item {
            ItemId::Door => SpecialObjectType::Door(DoorSO::new(
                location,
                player_info.camera_controller.get_position(),
            )),
            ItemId::Torch => SpecialObjectType::Torch(TorchSO {}),
            _ => return None,
        };

        let offsets = object_type.get_offsets();
        let any_invalid = offsets.into_iter().any(|loc| loc.z + location.z < 0);
        if any_invalid {
            return None;
        }

        let mut local_locations = StackVec::new();
        for offset in offsets {
            let local_location =
                World::convert_global_to_local_location((location + offset).into());
            local_locations.push(local_location);
        }

        Some(Self {
            local_locations,
            object_type,
        })
    }
}
impl From<SpecialObjectDTO> for SpecialObject {
    fn from(value: SpecialObjectDTO) -> Self {
        let mut local_locations = StackVec::new();
        for loc in value
            .local_locations
            .into_iter()
            .take(value.local_locations_size as usize)
        {
            local_locations.push(loc);
        }

        Self {
            object_type: value.object_type,
            local_locations,
        }
    }
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct SpecialObjectDTO {
    local_locations_size: u8,
    local_locations: [InternalLocation; 2],
    object_type: SpecialObjectType,
}
impl From<SpecialObject> for SpecialObjectDTO {
    fn from(value: SpecialObject) -> Self {
        let mut local_locations: [InternalLocation; 2] = Default::default();
        for (i, loc) in value.local_locations.iter().enumerate() {
            local_locations[i] = *loc;
        }

        Self {
            local_locations_size: value.local_locations.len() as u8,
            local_locations,
            object_type: value.object_type,
        }
    }
}
