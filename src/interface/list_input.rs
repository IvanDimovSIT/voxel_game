use std::ops::Range;

use macroquad::{
    color::BLACK,
    input::{is_mouse_button_pressed, mouse_position},
    shapes::draw_rectangle,
    text::Font,
};

use crate::{
    interface::text::draw_game_text,
    service::input::{ScrollDirection, get_scroll_direction},
};

use super::{
    style::{BUTTON_COLOR, BUTTON_HOVER_COLOR, SELECTED_COLOR},
    util::{draw_rect_with_shadow, is_point_in_rect},
};

const ROW_HEIGHT_MULTIPLIER: f32 = 1.25;

struct DrawParams {
    x: f32,
    y: f32,
    font_size: f32,
    w: f32,
    y_offset: f32,
    mouse_x: f32,
    mouse_y: f32,
}

#[derive(Debug)]
pub struct ListInput {
    values: Vec<String>,
    selected: Option<usize>,
    rows: usize,
    current_page: usize,
}
impl ListInput {
    pub fn new(values: Vec<String>, rows: usize) -> Self {
        assert!(rows > 0);
        Self {
            values,
            selected: None,
            rows,
            current_page: 0,
        }
    }

    pub fn get_selected(&self) -> Option<String> {
        self.selected.map(|index| self.values[index].clone())
    }

    pub fn get_selected_index(&self) -> Option<usize> {
        self.selected
    }

    pub fn remove(&mut self, index: usize) {
        if index >= self.values.len() {
            return;
        }

        self.values.remove(index);
        self.selected = None;
    }

    /// returns the newly selected value
    pub fn draw(&mut self, x: f32, y: f32, w: f32, font_size: f32, font: &Font) -> Option<String> {
        let mut newly_selected = None;
        self.scroll();
        let values_on_page = &self.values[self.find_values_on_page_range()];
        let (mouse_x, mouse_y) = mouse_position();
        let draw_params = DrawParams {
            x,
            y,
            font_size,
            w,
            y_offset: font_size * ROW_HEIGHT_MULTIPLIER,
            mouse_x,
            mouse_y,
        };
        if let Some(selected) = self.selected {
            self.selected = Some(selected.min(self.values.len()));
        };
        draw_rect_with_shadow(x, y, w, self.get_height(font_size), BUTTON_COLOR);

        for (index, value) in values_on_page.iter().enumerate() {
            let is_mouseover =
                self.draw_row_and_check_if_mouseover(&draw_params, index, value, font);
            if is_mouseover && is_mouse_button_pressed(macroquad::input::MouseButton::Left) {
                let item_selected = index + self.current_page * self.rows;
                self.selected = if self.selected == Some(item_selected) {
                    None
                } else {
                    Some(item_selected)
                };
                newly_selected = self.get_selected();
            }
        }

        newly_selected
    }

    pub fn get_all_values(&self) -> Vec<String> {
        self.values.clone()
    }

    pub fn get_all_values_slice(&self) -> &[String] {
        &self.values
    }

    fn find_values_on_page_range(&self) -> Range<usize> {
        let start_index = self.current_page * self.rows;
        let end_index = ((self.current_page + 1) * self.rows).min(self.values.len());
        start_index..end_index
    }

    fn draw_row_and_check_if_mouseover(
        &self,
        draw_params: &DrawParams,
        index: usize,
        value: &str,
        font: &Font,
    ) -> bool {
        let row_y = draw_params.y + index as f32 * draw_params.y_offset;
        let is_selected = self.selected.is_some()
            && self.selected.unwrap() == index + self.current_page * self.rows;
        let is_mouseover = is_point_in_rect(
            draw_params.x,
            row_y,
            draw_params.w,
            draw_params.y_offset,
            draw_params.mouse_x,
            draw_params.mouse_y,
        );
        let (bg_color, text_color) = if !is_selected && is_mouseover {
            (BUTTON_HOVER_COLOR, BUTTON_COLOR)
        } else {
            (SELECTED_COLOR, BLACK)
        };

        if is_selected || is_mouseover {
            draw_rectangle(
                draw_params.x,
                draw_params.y + index as f32 * draw_params.y_offset,
                draw_params.w,
                draw_params.y_offset,
                bg_color,
            );
        }
        draw_game_text(
            value,
            draw_params.x + 2.0,
            draw_params.y + (index as f32 + 1.0) * draw_params.y_offset
                - draw_params.y_offset * 0.1,
            draw_params.font_size,
            text_color,
            font,
        );
        is_mouseover
    }

    fn scroll(&mut self) {
        let max_page_index = self.values.len().saturating_sub(1) / self.rows;
        self.current_page = self.current_page.clamp(0, max_page_index);

        match get_scroll_direction() {
            ScrollDirection::Up => {
                if self.current_page > 0 {
                    self.current_page = (self.current_page - 1).min(max_page_index);
                }
            }
            ScrollDirection::Down => {
                self.current_page = (self.current_page + 1).min(max_page_index);
            }
            ScrollDirection::None => {}
        }
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn get_current_page_index(&self) -> usize {
        self.current_page
    }

    /// returns UI element height in pixels
    pub fn get_height(&self, font_size: f32) -> f32 {
        self.rows as f32 * font_size * ROW_HEIGHT_MULTIPLIER
    }
}
