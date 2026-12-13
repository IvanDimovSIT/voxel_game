use bincode::{Decode, Encode};

use crate::{
    model::{item_id::ItemId, location::Location, player_info::PlayerInfo},
    utils::StackVec,
};

#[derive(Debug, Clone, Encode, Decode)]
pub enum SpecialObjectType {
    Door,
}
impl SpecialObjectType {
    pub fn get_offsets(&self) -> StackVec<Location, 2> {
        let mut vec = StackVec::new();
        vec.push(Location::new(0, 0, 0));
        match self {
            SpecialObjectType::Door => vec.push(Location::new(0, 0, -1)),
        }

        vec
    }
}

#[derive(Debug, Clone, Encode, Decode)]
pub struct SpecialObject {
    pub base_location: Location,
    pub object_type: SpecialObjectType,
}
impl SpecialObject {
    pub fn locations(&self) -> StackVec<Location, 2> {
        let mut locations = self.object_type.get_offsets();
        for loc in locations.iter_mut() {
            *loc += self.base_location;
        }

        locations
    }

    pub fn create(location: Location, item: ItemId, _player_info: &PlayerInfo) -> Option<Self> {
        let object_type = match item {
            ItemId::Door => SpecialObjectType::Door,
            _ => return None,
        };

        let offsets = object_type.get_offsets();
        let any_invalid = offsets.into_iter().any(|loc| loc.z + location.z < 0);
        if any_invalid {
            return None;
        }

        Some(Self {
            base_location: location.into(),
            object_type: object_type,
        })
    }
}
