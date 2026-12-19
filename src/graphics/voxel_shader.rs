use macroquad::{
    camera::Camera3D,
    math::{Vec3, Vec4Swizzles, vec3},
    miniquad::{BlendFactor, BlendState, BlendValue, Equation},
    prelude::{
        Comparison, Material, MaterialParams, PipelineParams, ShaderSource, UniformDesc,
        UniformType, gl_use_material, load_material,
    },
    texture::Texture2D,
};

use crate::{
    graphics::sky::{SKY_BRIGHT_COLOR, SKY_DARK_COLOR},
    model::area::AREA_SIZE,
};

// values from voxel shader
const MAX_LIGHTS: usize = 64;
const MAX_EXPLOSIONS: usize = 16;

const TRUE: i32 = 1;
const FALSE: i32 = 0;

const VOXEL_VERTEX_SHADER: &str = include_str!("../../resources/shaders/voxel_vertex.glsl");
const VOXEL_FRAGMENT_SHADER: &str = include_str!("../../resources/shaders/voxel_fragment.glsl");

const HEIGHT_MAP_TEXTURE_NAME: &str = "heightMap";

const CAMERA_POSITION_UNIFORM: &str = "cameraPos";
const CAMERA_TARGET_UNIFORM: &str = "cameraTarget";
const FOG_NEAR_UNIFORM: &str = "fogNear";
const FOG_FAR_UNIFORM: &str = "fogFar";
const LIGHT_LEVEL_UNIFORM: &str = "lightLevel";
const FOG_BASE_COLOR_LIGHT_UNIFORM: &str = "fogBaseColorLight";
const FOG_BASE_COLOR_DARK_UNIFORM: &str = "fogBaseColorDark";
const LIGHTS_COUNT_UNIFORM: &str = "lightsCount";
const LIGHTS_UNIFORM: &str = "lights";
const LIGHTS_POSITION_UNIFORM: &str = "lightsPos";
const EXPLOSIONS_COUNT_UNIFORM: &str = "explosionsCount";
const EXPLOSIONS_UNIFORM: &str = "explosions";
const HAS_DYNAMIC_SHADOWS_UNIFORM: &str = "hasDynamicShadows";
const SHOW_DROP_SHADOW_UNIFORM: &str = "showDropShadow";

#[derive(Debug, Clone, Copy)]
pub struct Light {
    position: Vec3,
    color: Vec3,
}
impl Light {
    pub const LAMP_COL: Vec3 = vec3(1.1, 1.2, 0.9);
    pub const TORCH_COL: Vec3 = vec3(0.7, 0.4, 0.03);

    pub fn new(position: Vec3, light: Vec3) -> Self {
        Self {
            position,
            color: light,
        }
    }
}

pub struct VoxelUniformParams<'a> {
    pub camera: &'a Camera3D,
    pub render_size: u32,
    pub light_level: f32,
    pub lights: &'a [Light],
    pub explosions: Vec<Vec3>,
    pub height_map: Texture2D,
    pub has_dynamic_lighting: bool,
    pub show_map: bool,
}

/// default 3D material shader for voxels
pub struct VoxelShader {
    voxel_material: Material,
}
impl VoxelShader {
    pub fn new() -> Self {
        let voxel_pipeline_params = PipelineParams {
            depth_write: true,
            depth_test: Comparison::LessOrEqual,
            cull_face: macroquad::miniquad::CullFace::Back,
            color_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceAlpha),
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            )),
            ..Default::default()
        };

        let camera_uniform = UniformDesc::new(CAMERA_POSITION_UNIFORM, UniformType::Float3);
        let look_uniform = UniformDesc::new(CAMERA_TARGET_UNIFORM, UniformType::Float3);
        let fog_near_uniform = UniformDesc::new(FOG_NEAR_UNIFORM, UniformType::Float1);
        let fog_far_uniform = UniformDesc::new(FOG_FAR_UNIFORM, UniformType::Float1);
        let light_level_uniform = UniformDesc::new(LIGHT_LEVEL_UNIFORM, UniformType::Float1);
        let fog_light_color_uniform =
            UniformDesc::new(FOG_BASE_COLOR_LIGHT_UNIFORM, UniformType::Float3);
        let fog_dark_color_uniform =
            UniformDesc::new(FOG_BASE_COLOR_DARK_UNIFORM, UniformType::Float3);
        let lights_count_uniform = UniformDesc::new(LIGHTS_COUNT_UNIFORM, UniformType::Int1);
        let lights_uniform =
            UniformDesc::new(LIGHTS_UNIFORM, UniformType::Float3).array(MAX_LIGHTS);
        let lights_position_uniform =
            UniformDesc::new(LIGHTS_POSITION_UNIFORM, UniformType::Float3).array(MAX_LIGHTS);
        let explosions_count_uniform =
            UniformDesc::new(EXPLOSIONS_COUNT_UNIFORM, UniformType::Int1);
        let explosions_uniform =
            UniformDesc::new(EXPLOSIONS_UNIFORM, UniformType::Float3).array(MAX_EXPLOSIONS);
        let has_dynamic_shadows_uniform =
            UniformDesc::new(HAS_DYNAMIC_SHADOWS_UNIFORM, UniformType::Int1);
        let show_drop_shadow_uniform =
            UniformDesc::new(SHOW_DROP_SHADOW_UNIFORM, UniformType::Int1);

        let voxel_material = load_material(
            ShaderSource::Glsl {
                vertex: VOXEL_VERTEX_SHADER,
                fragment: VOXEL_FRAGMENT_SHADER,
            },
            MaterialParams {
                pipeline_params: voxel_pipeline_params,
                uniforms: vec![
                    camera_uniform,
                    look_uniform,
                    fog_near_uniform,
                    fog_far_uniform,
                    light_level_uniform,
                    fog_light_color_uniform,
                    fog_dark_color_uniform,
                    lights_count_uniform,
                    lights_position_uniform,
                    lights_uniform,
                    explosions_count_uniform,
                    explosions_uniform,
                    has_dynamic_shadows_uniform,
                    show_drop_shadow_uniform,
                ],
                textures: vec![HEIGHT_MAP_TEXTURE_NAME.to_owned()],
            },
        )
        .expect("Error initialising voxel shaders");

        Self { voxel_material }
    }

    /// sets the current OpenGL shader to render the world voxels
    pub fn set_voxel_material(&self, uniform_params: VoxelUniformParams) {
        let camera = uniform_params.camera;

        self.voxel_material
            .set_texture(HEIGHT_MAP_TEXTURE_NAME, uniform_params.height_map);

        self.voxel_material.set_uniform(
            CAMERA_POSITION_UNIFORM,
            [camera.position.x, camera.position.y, camera.position.z],
        );

        self.voxel_material.set_uniform(
            CAMERA_TARGET_UNIFORM,
            [camera.target.x, camera.target.y, camera.target.z],
        );

        let (fog_near, fog_far) = Self::calulate_fog_distances(uniform_params.render_size);
        self.voxel_material.set_uniform(FOG_NEAR_UNIFORM, fog_near);
        self.voxel_material.set_uniform(FOG_FAR_UNIFORM, fog_far);

        self.voxel_material
            .set_uniform(LIGHT_LEVEL_UNIFORM, uniform_params.light_level);

        self.voxel_material.set_uniform(
            FOG_BASE_COLOR_LIGHT_UNIFORM,
            SKY_BRIGHT_COLOR.to_vec().xyz(),
        );

        self.voxel_material
            .set_uniform(FOG_BASE_COLOR_DARK_UNIFORM, SKY_DARK_COLOR.to_vec().xyz());

        let has_dynamic_shadows = if uniform_params.has_dynamic_lighting {
            TRUE
        } else {
            FALSE
        };
        self.voxel_material
            .set_uniform(HAS_DYNAMIC_SHADOWS_UNIFORM, has_dynamic_shadows);

        let show_drop_shadow = if uniform_params.show_map { FALSE } else { TRUE };
        self.voxel_material
            .set_uniform(SHOW_DROP_SHADOW_UNIFORM, show_drop_shadow);

        self.set_lights(uniform_params.lights, camera);
        self.set_explosions(uniform_params.explosions, camera);

        gl_use_material(&self.voxel_material);
    }

    fn set_lights(&self, lights: &[Light], camera: &Camera3D) {
        let mut lights_array: [Vec3; MAX_LIGHTS] = [Vec3::ZERO; MAX_LIGHTS];
        let mut lights_pos_array: [Vec3; MAX_LIGHTS] = [Vec3::ZERO; MAX_LIGHTS];
        let lights_count = lights.len().min(MAX_LIGHTS);
        let lights_iter = lights
            .iter()
            .zip(lights_array.iter_mut())
            .zip(lights_pos_array.iter_mut());

        for ((light, light_col), shader_light_pos) in lights_iter {
            let light_pos = light.position - camera.position;
            *shader_light_pos = light_pos;
            *light_col = light.color;
        }

        self.voxel_material
            .set_uniform_array(LIGHTS_UNIFORM, &lights_array);
        self.voxel_material
            .set_uniform_array(LIGHTS_POSITION_UNIFORM, &lights_pos_array);
        self.voxel_material
            .set_uniform(LIGHTS_COUNT_UNIFORM, lights_count as i32);
    }

    fn set_explosions(&self, explosions: Vec<Vec3>, camera: &Camera3D) {
        let mut explosions_array = [Vec3::ZERO; MAX_EXPLOSIONS];
        let explosions_count = explosions.len().min(MAX_EXPLOSIONS);
        let explosions_iter = explosions
            .into_iter()
            .take(MAX_EXPLOSIONS)
            .map(|explosion_position| explosion_position - camera.position)
            .enumerate();

        for (i, explosion_position) in explosions_iter {
            explosions_array[i] = explosion_position;
        }

        self.voxel_material
            .set_uniform_array(EXPLOSIONS_UNIFORM, &explosions_array);
        self.voxel_material
            .set_uniform(EXPLOSIONS_COUNT_UNIFORM, explosions_count as i32);
    }

    fn calulate_fog_distances(render_size: u32) -> (f32, f32) {
        let fog_far = (render_size * AREA_SIZE) as f32;
        let fog_near = fog_far - AREA_SIZE as f32;

        (fog_near, fog_far)
    }
}
