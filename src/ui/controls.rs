//! Dimensiones compartidas para los controles de formulario.

use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{ElementId, Entity, Pixels, Styled, px};

pub(super) const FIELD_HEIGHT: Pixels = px(38.);
const FIELD_RADIUS: Pixels = px(8.);

pub(super) fn text_field(state: &Entity<InputState>) -> Input {
    // `Input::h` dimensiona el editor multilínea. Aquí se dimensiona el marco.
    Styled::h(Input::new(state), FIELD_HEIGHT)
        .px_3()
        .min_w_0()
        .rounded(FIELD_RADIUS)
}

pub(super) fn select(id: impl Into<ElementId>) -> Button {
    Button::new(id)
        .h(FIELD_HEIGHT)
        .px_3()
        .min_w_0()
        .max_w_full()
        .rounded(FIELD_RADIUS)
        .dropdown_caret(true)
}
