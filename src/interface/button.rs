use macroquad::{
    color::{BLACK, Color},
    input::{is_mouse_button_released, mouse_position},
    math::{Rect, Vec2, vec2},
    text::measure_text,
    window::screen_width,
};

use crate::{
    interface::text::draw_game_text,
    model::user_settings::UserSettings,
    service::{asset_manager::AssetManager, sound_manager::SoundId},
};

use super::{
    style::*,
    util::{draw_rect_with_shadow, is_point_in_rect},
};

const BACK_BUTTON_SIZE: f32 = 60.0;
const BACK_BUTTON_FONT_SIZE: u16 = 45;
const BACK_BUTTON_LOCATION: Vec2 = vec2(10.0, 10.0);

/// draws a centered button with automatically determined width and returns if it is pressed
pub fn draw_centered_autowidth_button(
    y: f32,
    text: &str,
    text_size: u16,
    asset_manager: &AssetManager,
    user_settings: &UserSettings,
) -> bool {
    const WIDTH_PADDING: f32 = 0.02;
    const HEIGHT_PADDING: f32 = 1.2;
    let text_dimensions = measure_text(text, Some(&asset_manager.font), text_size, 1.0);
    let text_width = text_dimensions.width;
    let width = screen_width();
    let button_width = text_width + width * WIDTH_PADDING;
    let button_height = (text_dimensions.height + text_dimensions.offset_y) * HEIGHT_PADDING;
    let rect = Rect {
        x: (width - button_width) / 2.0,
        y,
        w: button_width,
        h: button_height,
    };

    draw_button(rect, text, text_size, asset_manager, user_settings)
}

pub struct ButtonParams<'a> {
    pub rect: Rect,
    pub text: &'a str,
    pub text_size: u16,
    pub bg_color: Color,
    pub bg_hover_color: Color,
    pub text_color: Color,
}
impl<'a> Default for ButtonParams<'a> {
    fn default() -> Self {
        Self {
            rect: Default::default(),
            text: Default::default(),
            text_size: Default::default(),
            bg_color: BUTTON_COLOR,
            bg_hover_color: BUTTON_HOVER_COLOR,
            text_color: BLACK,
        }
    }
}

/// draws a button with custom colors and returns if it is pressed
pub fn draw_button_with_colors(
    params: ButtonParams,
    asset_manager: &AssetManager,
    user_settings: &UserSettings,
) -> bool {
    let (mouse_x, mouse_y) = mouse_position();
    let rect = params.rect;
    let is_hovered = is_point_in_rect(rect.x, rect.y, rect.w, rect.h, mouse_x, mouse_y);
    let button_color = if is_hovered {
        params.bg_hover_color
    } else {
        params.bg_color
    };

    draw_rect_with_shadow(rect.x, rect.y, rect.w, rect.h, button_color);
    draw_game_text(
        params.text,
        rect.x + MARGIN,
        rect.y + rect.h * 0.5 + params.text_size as f32 * 0.5,
        params.text_size,
        params.text_color,
        &asset_manager.font,
    );

    let is_clicked = is_hovered && is_mouse_button_released(macroquad::input::MouseButton::Left);
    if is_clicked {
        asset_manager
            .sound_manager
            .play_sound(SoundId::Click, user_settings);
    }

    is_clicked
}

/// draws a button and returns if it is pressed
pub fn draw_button(
    rect: Rect,
    text: &str,
    text_size: u16,
    asset_manager: &AssetManager,
    user_settings: &UserSettings,
) -> bool {
    draw_button_with_colors(
        ButtonParams {
            rect,
            text,
            text_size,
            ..Default::default()
        },
        asset_manager,
        user_settings,
    )
}

/// draws a back button in the top left corner, returns true if pressed
pub fn draw_back_button(asset_manager: &AssetManager, user_settings: &UserSettings) -> bool {
    draw_button(
        Rect {
            x: BACK_BUTTON_LOCATION.x,
            y: BACK_BUTTON_LOCATION.y,
            w: BACK_BUTTON_SIZE,
            h: BACK_BUTTON_SIZE,
        },
        "<",
        BACK_BUTTON_FONT_SIZE,
        asset_manager,
        user_settings,
    )
}
