use bincode::{Decode, Encode};

#[derive(Debug, Clone, Copy, Encode, Decode, PartialEq, Eq, Hash, Default)]
pub enum Voxel {
    #[default]
    None,
    Cobblestone,
    Sand,
    Grass,
    Wood,
    Leaves,
    Brick,
    Dirt,
    Boards,
    Stone,
    Clay,
    Lamp,
    Trampoline,
    Cactus,
    StoneBrick,
    StonePillar,
    Snow,
    Bomb,
    ActiveBomb,
    WaterSource,
    WaterSourceFull,
    WaterDown,
    Water1,
    Water2,
    Water3,
    Water4,
    Water5,
    Water6,
    Ice,
    Glass,
    SpecialObject,
}
impl Voxel {
    /// the maximum number of variants the voxel enum can have,
    /// used for performance optimisations
    pub const MAX_VARIANTS: usize = 32;

    /// voxels that are fully or partially transparent
    pub const TRANSPARENT: [Self; 13] = [
        Self::None,
        Self::Glass,
        Self::WaterSource,
        Self::WaterSourceFull,
        Self::WaterDown,
        Self::Water1,
        Self::Water2,
        Self::Water3,
        Self::Water4,
        Self::Water5,
        Self::Water6,
        Self::Ice,
        Self::SpecialObject,
    ];

    /// voxels that can fall down
    pub const FALLING: [Self; 4] = [Self::Sand, Self::Dirt, Self::Grass, Self::Snow];

    pub const WATER: [Self; 9] = [
        Self::WaterSource,
        Self::WaterSourceFull,
        Self::WaterDown,
        Self::Water1,
        Self::Water2,
        Self::Water3,
        Self::Water4,
        Self::Water5,
        Self::Water6,
    ];

    pub const NON_SOURCE_WATER: [Self; 7] = [
        Self::WaterDown,
        Self::Water1,
        Self::Water2,
        Self::Water3,
        Self::Water4,
        Self::Water5,
        Self::Water6,
    ];

    pub const PARTIAL_HEIGHT: [Self; 7] = [
        Self::WaterSource,
        Self::Water1,
        Self::Water2,
        Self::Water3,
        Self::Water4,
        Self::Water5,
        Self::Water6,
    ];
    pub const SIZE: f32 = 1.0;
    pub const HALF_SIZE: f32 = Self::SIZE / 2.0;

    #[inline(always)]
    pub fn index(self) -> usize {
        let index = self as usize;
        debug_assert!(
            index < Self::MAX_VARIANTS,
            "number of voxel variants exceeds the maximum allowed"
        );
        index
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Cobblestone => "Cobblestone",
            Self::Sand => "Sand",
            Self::Grass => "Grass",
            Self::Wood => "Wood",
            Self::Leaves => "Leaves",
            Self::Brick => "Brick",
            Self::Dirt => "Dirt",
            Self::Boards => "Wooden Boards",
            Self::Stone => "Stone",
            Self::Clay => "Clay",
            Self::Lamp => "Lamp",
            Self::Trampoline => "Trampoline",
            Self::Glass => "Glass",
            Self::Cactus => "Cactus",
            Self::WaterSource => "Water",
            Self::WaterSourceFull => "Water (Full)",
            Self::WaterDown => "Water (Flowing down)",
            Self::Water1 => "Water (Level 1)",
            Self::Water2 => "Water (Level 2)",
            Self::Water3 => "Water (Level 3)",
            Self::Water4 => "Water (Level 4)",
            Self::Water5 => "Water (Level 5)",
            Self::Water6 => "Water (Level 6)",
            Self::StoneBrick => "Stone Brick",
            Self::StonePillar => "Stone Pillar",
            Self::Snow => "Snow",
            Self::Ice => "Ice",
            Self::Bomb => "Bomb",
            Self::ActiveBomb => "Active Bomb",
            Self::SpecialObject => "Special Object Placeholder",
        }
    }

    pub fn is_solid(self) -> bool {
        !matches!(
            self,
            Voxel::None
                | Voxel::WaterSource
                | Voxel::WaterSourceFull
                | Voxel::WaterDown
                | Voxel::Water1
                | Voxel::Water2
                | Voxel::Water3
                | Voxel::Water4
                | Voxel::Water5
                | Voxel::Water6
        )
    }
}
