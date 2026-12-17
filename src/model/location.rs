use std::ops::{Add, AddAssign};

use bincode::{Decode, Encode};
use macroquad::math::{Vec3, vec3};

use crate::{model::world::World, utils::vector_to_location};

pub const LOCATION_OFFSET: i32 = 1_000_000;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Encode, Decode)]
pub struct Location {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
impl Location {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub const fn offset_x(self, x: i32) -> Self {
        Self {
            x: self.x + x,
            y: self.y,
            z: self.z,
        }
    }

    #[inline]
    pub const fn offset_y(self, y: i32) -> Self {
        Self {
            x: self.x,
            y: self.y + y,
            z: self.z,
        }
    }

    #[inline]
    pub fn offset_z(self, z: i32) -> Self {
        Self {
            x: self.x,
            y: self.y,
            z: self.z + z,
        }
    }
}
impl From<InternalLocation> for Location {
    fn from(value: InternalLocation) -> Self {
        Self {
            x: value.x as i32 - LOCATION_OFFSET,
            y: value.y as i32 - LOCATION_OFFSET,
            z: value.z as i32,
        }
    }
}
impl Add for Location {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}
impl AddAssign for Location {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl From<Location> for Vec3 {
    fn from(val: Location) -> Self {
        vec3(val.x as f32, val.y as f32, val.z as f32)
    }
}
impl From<InternalLocation> for Vec3 {
    fn from(val: InternalLocation) -> Self {
        Self::from(Location::from(val))
    }
}

impl From<Vec3> for Location {
    fn from(value: Vec3) -> Self {
        vector_to_location(value)
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Encode, Decode, Default)]
pub struct InternalLocation {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}
impl InternalLocation {
    pub const fn new(x: u32, y: u32, z: u32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub const fn offset_x(self, x: i32) -> Self {
        Self {
            x: (self.x as i32 + x) as _,
            y: self.y,
            z: self.z,
        }
    }

    #[inline]
    pub const fn offset_y(self, y: i32) -> Self {
        Self {
            x: self.x,
            y: (self.y as i32 + y) as _,
            z: self.z,
        }
    }

    #[inline]
    pub fn offset_z(self, z: i32) -> Self {
        Self {
            x: self.x,
            y: self.y,
            z: (self.z as i32 + z) as _,
        }
    }
}
impl From<Location> for InternalLocation {
    fn from(value: Location) -> Self {
        Self {
            x: (value.x + LOCATION_OFFSET) as u32,
            y: (value.y + LOCATION_OFFSET) as u32,
            z: value.z as u32,
        }
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct AreaLocation {
    pub x: u32,
    pub y: u32,
}
impl AreaLocation {
    pub const fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }

    pub fn manhattan_distance(self, other: Self) -> u32 {
        let dist_x = (self.x as i32 - other.x as i32).unsigned_abs();
        let dist_y = (self.y as i32 - other.y as i32).unsigned_abs();

        dist_x + dist_y
    }
}
impl From<InternalLocation> for AreaLocation {
    fn from(value: InternalLocation) -> Self {
        World::convert_global_to_area_location(value)
    }
}
impl From<Location> for AreaLocation {
    fn from(value: Location) -> Self {
        World::convert_global_to_area_location(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manhattan_distance() {
        let test_list = [
            (AreaLocation::new(1, 1), AreaLocation::new(1, 1), 0),
            (AreaLocation::new(1, 1), AreaLocation::new(1, 2), 1),
            (AreaLocation::new(1, 1), AreaLocation::new(3, 5), 6),
            (AreaLocation::new(1, 1), AreaLocation::new(3, 5), 6),
            (AreaLocation::new(5, 6), AreaLocation::new(3, 8), 4),
        ];

        for (loc1, loc2, expected) in test_list {
            assert_eq!(expected, loc1.manhattan_distance(loc2));
            assert_eq!(expected, loc2.manhattan_distance(loc1));
        }
    }
}
