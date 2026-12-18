// CUSTOM_UI: Centralized design tokens for the dark-slate & lavender pill UI.

use gpui::{Background, BoxShadow, Hsla, Pixels, linear_color_stop, linear_gradient, px, rgba};

/// Corner radius (px) shared by detached pills (title pill, active tabs, sidebar active row).
pub const PILL_RADIUS: f32 = 6.0;
/// Border width (px) for detached pill outlines.
pub const PILL_BORDER_WIDTH: f32 = 1.0;
/// Width (px) of the bright pale-lavender accent strip on the left edge of the active sidebar row.
pub const ACTIVE_ROW_ACCENT_WIDTH: f32 = 3.0;

/// Primary lavender accent color (`#cba6f7`).
pub const LAVENDER_ACCENT_HEX: u32 = 0xcba6f7ff;
/// Crisp lavender pill border tint (`#9c82e8`).
pub const LAVENDER_BORDER_HEX: u32 = 0x9c82e8ff;
/// Bright pale-lavender used for depth-0 project root title and left-edge row accent (`#d8b4fe`).
pub const ROOT_TITLE_LAVENDER_HEX: u32 = 0xd8b4feff;
/// Crisp off-white text color on active detached pills (`#f5f5fc`).
pub const ACTIVE_PILL_TEXT_HEX: u32 = 0xf5f5fcff;
/// Muted grey-lavender text/icon color for inactive tabs and secondary controls (`#8b8fa8`).
pub const INACTIVE_MUTED_TEXT_HEX: u32 = 0x8b8fa8ff;

/// Mint-green foreground color for the top-right hollow Run button (`#7ee787`).
pub const RUN_MINT_GREEN_HEX: u32 = 0x7ee787ff;
/// Brightened mint-green hover foreground color (`#b7f0b1`).
pub const RUN_MINT_GREEN_HOVER_HEX: u32 = 0xb7f0b1ff;
/// Size (px) of the hollow Run icon inside the top-right tab bar button.
pub const RUN_BUTTON_ICON_PX: f32 = 18.0;
/// Width and height (px) of the top-right Run button container.
pub const RUN_BUTTON_WIDTH: f32 = 34.0;
pub const RUN_BUTTON_HEIGHT: f32 = 28.0;

pub fn pill_radius() -> Pixels {
    px(PILL_RADIUS)
}

pub fn pill_border_width() -> Pixels {
    px(PILL_BORDER_WIDTH)
}

pub fn active_row_accent_width() -> Pixels {
    px(ACTIVE_ROW_ACCENT_WIDTH)
}

pub fn lavender_accent() -> Hsla {
    rgba(LAVENDER_ACCENT_HEX).into()
}

pub fn lavender_border() -> Hsla {
    rgba(LAVENDER_BORDER_HEX).into()
}

pub fn root_title_lavender() -> Hsla {
    rgba(ROOT_TITLE_LAVENDER_HEX).into()
}

pub fn active_pill_text() -> Hsla {
    rgba(ACTIVE_PILL_TEXT_HEX).into()
}

pub fn inactive_muted_text() -> Hsla {
    rgba(INACTIVE_MUTED_TEXT_HEX).into()
}

pub fn title_pill_background() -> Hsla {
    rgba(0x323340e6).into()
}

pub fn title_pill_border() -> Hsla {
    rgba(0xcba6f738).into()
}

pub fn title_pill_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), rgba(0xcba6f724).into()).blur_radius(px(8.))]
}

pub fn settings_button_hover_background() -> Hsla {
    rgba(0xcba6f722).into()
}

pub fn settings_button_hover_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), rgba(0xcba6f736).into()).blur_radius(px(8.))]
}

pub fn active_tab_pill_background() -> Background {
    linear_gradient(
        90.,
        linear_color_stop(Hsla::from(rgba(0xcba6f736)), 0.),
        linear_color_stop(Hsla::from(rgba(0x282c34d9)), 1.),
    )
}

pub fn active_tab_pill_border() -> Hsla {
    rgba(0x9c82e899).into()
}

pub fn active_tab_pill_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), rgba(0xcba6f72e).into()).blur_radius(px(10.))]
}

pub fn active_sidebar_row_background() -> Background {
    linear_gradient(
        90.,
        linear_color_stop(Hsla::from(rgba(0xcba6f738)), 0.),
        linear_color_stop(Hsla::from(rgba(0x282c34cc)), 1.),
    )
}

pub fn active_sidebar_row_border() -> Hsla {
    rgba(0xcba6f766).into()
}

pub fn active_sidebar_row_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), rgba(0xcba6f728).into()).blur_radius(px(8.))]
}

pub fn active_sidebar_row_accent_bar() -> Hsla {
    root_title_lavender()
}

pub fn run_button_color() -> Hsla {
    rgba(RUN_MINT_GREEN_HEX).into()
}

pub fn run_button_hover_color() -> Hsla {
    rgba(RUN_MINT_GREEN_HOVER_HEX).into()
}

pub fn run_button_hover_background() -> Hsla {
    rgba(0x7ee78730).into()
}

pub fn run_button_hover_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(0.), rgba(0x7ee7875c).into()).blur_radius(px(12.))]
}

pub fn run_button_width() -> Pixels {
    px(RUN_BUTTON_WIDTH)
}

pub fn run_button_height() -> Pixels {
    px(RUN_BUTTON_HEIGHT)
}
