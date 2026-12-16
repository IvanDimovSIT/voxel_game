use bincode::{Decode, Encode};

use crate::{
    graphics::mesh_generator::MeshGenerator,
    model::{
        location::AreaLocation,
        special_object::{SpecialObject, SpecialObjectDTO},
    },
};

use super::{location::InternalLocation, voxel::Voxel};

pub const AREA_SIZE: u32 = 16;
pub const AREA_HEIGHT: u32 = 128;
pub const VOXELS_IN_AREA: usize = (AREA_SIZE * AREA_SIZE * AREA_HEIGHT) as usize;

#[derive(Debug, Clone)]
pub struct Area {
    pub has_changed: bool,
    area_location: AreaLocation,
    voxels: Box<[Voxel]>,
    max_height: Box<[u8]>,
    special_objects: Vec<SpecialObject>,
}
impl Area {
    pub fn new(area_location: AreaLocation) -> Self {
        Self {
            has_changed: true,
            area_location,
            voxels: vec![Voxel::None; VOXELS_IN_AREA].into_boxed_slice(),
            max_height: vec![(AREA_HEIGHT - 1) as u8; (AREA_SIZE * AREA_SIZE) as usize]
                .into_boxed_slice(),
            special_objects: vec![],
        }
    }

    pub fn get_special_object_mut(
        &mut self,
        local_location: InternalLocation,
    ) -> Option<&mut SpecialObject> {
        let index = self.get_special_object_index_at(local_location)?;
        Some(&mut self.special_objects[index])
    }

    pub fn get_special_object(&self, local_location: InternalLocation) -> Option<&SpecialObject> {
        let index = self.get_special_object_index_at(local_location)?;
        Some(&self.special_objects[index])
    }

    pub fn get_special_objects(&self) -> &[SpecialObject] {
        &self.special_objects
    }

    pub fn get_special_objects_mut(&mut self) -> &mut [SpecialObject] {
        &mut self.special_objects
    }

    pub fn add_special_object(&mut self, special_object: SpecialObject) {
        self.special_objects.push(special_object);
    }

    pub fn sample_height(&self, local_x: u32, local_y: u32) -> u8 {
        self.max_height[(local_x + AREA_SIZE * local_y) as usize]
    }

    /// updates the max height for all columns
    pub fn update_all_column_heights(&mut self) {
        for y in 0..AREA_SIZE {
            for x in 0..AREA_SIZE {
                self.set_column_height(InternalLocation::new(x, y, 0));
            }
        }
    }

    fn set_column_height(&mut self, local_location: InternalLocation) {
        self.max_height[Self::convert_to_height_index(local_location)] =
            self.calculate_column_height(local_location);
    }

    fn calculate_column_height(&self, local_location: InternalLocation) -> u8 {
        (0..AREA_HEIGHT)
            .find(|z| {
                !Voxel::TRANSPARENT.contains(&self.get(InternalLocation {
                    z: *z,
                    ..local_location
                }))
            })
            .unwrap_or(AREA_HEIGHT - 1) as u8
    }

    pub fn get_non_empty_height(&self, local_x: u32, local_y: u32) -> u8 {
        (0..AREA_HEIGHT)
            .find(|z| {
                Voxel::None
                    != self.get(InternalLocation {
                        x: local_x,
                        y: local_y,
                        z: *z,
                    })
            })
            .unwrap_or(AREA_HEIGHT - 1) as u8
    }

    #[inline(always)]
    fn convert_to_index(local_location: InternalLocation) -> usize {
        debug_assert!(local_location.x < AREA_SIZE);
        debug_assert!(local_location.y < AREA_SIZE);
        debug_assert!(local_location.z < AREA_HEIGHT);
        (local_location.x + local_location.y * AREA_SIZE + local_location.z * AREA_SIZE * AREA_SIZE)
            as usize
    }

    #[inline(always)]
    fn convert_to_height_index(local_location: InternalLocation) -> usize {
        (local_location.x + local_location.y * AREA_SIZE) as usize
    }

    pub fn get(&self, local_location: InternalLocation) -> Voxel {
        self.voxels[Self::convert_to_index(local_location)]
    }

    /// Used for batch modifications, doesn't update column heights.
    /// Should call `update_all_column_heights` at the end of the modifications.
    pub fn set_without_updating_max_height(
        &mut self,
        local_location: InternalLocation,
        voxel: Voxel,
    ) {
        self.voxels[Self::convert_to_index(local_location)] = voxel;
    }

    pub fn set(&mut self, local_location: InternalLocation, voxel: Voxel) {
        if let Some(index) = self.get_special_object_index_at(local_location) {
            let special_object = self.special_objects.remove(index);
            for loc in special_object.local_locations {
                self.voxels[Self::convert_to_index(loc)] = Voxel::None;
            }
        }
        self.voxels[Self::convert_to_index(local_location)] = voxel;

        if voxel == Voxel::None || Voxel::TRANSPARENT.contains(&voxel) {
            self.set_column_height(local_location);
        } else {
            let height_index = Self::convert_to_height_index(local_location);
            let prev_height = self.max_height[height_index];
            if prev_height > local_location.z as u8 {
                self.max_height[height_index] = local_location.z as u8;
            }
        }
    }

    fn get_special_object_index_at(&self, local_location: InternalLocation) -> Option<usize> {
        for (index, special_object) in self.special_objects.iter().enumerate() {
            let any_hit = special_object.local_locations.contains(&local_location);
            if any_hit {
                return Some(index);
            }
        }

        None
    }

    pub fn get_area_location(&self) -> AreaLocation {
        self.area_location
    }

    pub fn get_x(&self) -> u32 {
        self.area_location.x
    }

    pub fn get_y(&self) -> u32 {
        self.area_location.y
    }

    /// Check if ALL neighbours WITHIN THE AREA are not transparent
    pub fn has_non_transparent_neighbours(&self, location: InternalLocation) -> bool {
        if location.x == 0
            || location.x + 1 >= AREA_SIZE
            || location.y == 0
            || location.y + 1 >= AREA_SIZE
            || location.z == 0
            || location.z + 1 >= AREA_HEIGHT
        {
            return false;
        }

        let current_voxel = self.get(location);
        if MeshGenerator::should_generate_face(current_voxel, self.get(location.offset_x(1))) {
            return false;
        }
        if MeshGenerator::should_generate_face(current_voxel, self.get(location.offset_x(-1))) {
            return false;
        }
        if MeshGenerator::should_generate_face(current_voxel, self.get(location.offset_y(1))) {
            return false;
        }
        if MeshGenerator::should_generate_face(current_voxel, self.get(location.offset_y(-1))) {
            return false;
        }
        if MeshGenerator::should_generate_face(current_voxel, self.get(location.offset_z(1))) {
            return false;
        }
        // not using should_generate_top_face - skips unnecessary check
        if MeshGenerator::should_generate_face(current_voxel, self.get(location.offset_z(-1))) {
            return false;
        }

        true
    }
}

#[derive(Debug, Encode, Decode)]
pub struct AreaDTO {
    pub voxels: Box<[Voxel]>,
    pub special_objects: Box<[SpecialObjectDTO]>,
}
impl AreaDTO {
    pub fn into_area(self, area_location: AreaLocation, has_changed: bool) -> Area {
        let special_objects = self.special_objects.into_iter().map(Into::into).collect();
        let mut area = Area {
            has_changed,
            area_location,
            voxels: self.voxels,
            max_height: vec![255; (AREA_SIZE * AREA_SIZE) as usize].into_boxed_slice(),
            special_objects,
        };
        area.update_all_column_heights();

        area
    }
}
impl From<Area> for AreaDTO {
    fn from(value: Area) -> Self {
        Self {
            voxels: value.voxels,
            special_objects: value
                .special_objects
                .into_iter()
                .map(Into::into)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_max_height() {
        let mut area = Area::new(AreaLocation::new(0, 0));
        area.set(InternalLocation::new(0, 0, 10), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 10);

        area.set(InternalLocation::new(0, 0, 5), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 5);

        area.set(InternalLocation::new(0, 0, 20), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 5);

        area.set(InternalLocation::new(1, 0, 1), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 5);
        assert_eq!(area.sample_height(1, 0), 1);
    }

    #[test]
    fn test_calculate_max_height_transparent() {
        let mut area = Area::new(AreaLocation::new(0, 0));

        area.set(InternalLocation::new(0, 0, 10), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 10);

        area.set(InternalLocation::new(0, 0, 5), Voxel::Glass);
        assert_eq!(area.sample_height(0, 0), 10);

        area.set(InternalLocation::new(0, 0, 8), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 8);

        area.set(InternalLocation::new(1, 0, 1), Voxel::Glass);
        assert_eq!(area.sample_height(1, 0), AREA_HEIGHT as u8 - 1);
    }

    #[test]
    fn test_calculate_max_height_replace_existing() {
        let mut area = Area::new(AreaLocation::new(0, 0));

        area.set(InternalLocation::new(0, 0, 10), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 10);

        area.set(InternalLocation::new(0, 0, 10), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 10);

        area.set(InternalLocation::new(0, 0, 10), Voxel::Glass);
        assert_eq!(area.sample_height(0, 0), AREA_HEIGHT as u8 - 1);

        area.set(InternalLocation::new(0, 0, 5), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 5);

        area.set(InternalLocation::new(0, 0, 5), Voxel::None);
        assert_eq!(area.sample_height(0, 0), AREA_HEIGHT as u8 - 1);
    }

    #[test]
    fn test_set_without_calculating_max_height() {
        let mut area = Area::new(AreaLocation::new(0, 0));

        area.set_without_updating_max_height(InternalLocation::new(0, 0, 10), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), AREA_HEIGHT as u8 - 1);

        area.set_without_updating_max_height(InternalLocation::new(0, 0, 5), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), AREA_HEIGHT as u8 - 1);

        area.update_all_column_heights();
        area.set(InternalLocation::new(0, 0, 20), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 5);

        area.set(InternalLocation::new(1, 0, 1), Voxel::Brick);
        assert_eq!(area.sample_height(0, 0), 5);
        assert_eq!(area.sample_height(1, 0), 1);
    }
}
