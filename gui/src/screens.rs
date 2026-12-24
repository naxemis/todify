pub(crate) mod home;
pub(crate) mod list;
pub(crate) mod settings;
pub(crate) mod welcome;

use iced::widget::{container, row, text};
use iced::{Element, Length};
use todify_core::managers::list_manager::ListManager;

use crate::app::Message;
use crate::locale::texts;
use crate::style::{self, Palette};
use crate::widgets::sidebar;

/// The layout shared by the screens with a sidebar: the sidebar on the left and
/// `content` in the remaining space, from
/// `mockups/src/screens/SidebarLayout.vue`.
pub(crate) fn sidebar_layout<'a>(
    palette: Palette,
    lists: &'a ListManager,
    selected_list: Option<u16>,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let sidebar = container(sidebar::view(palette, lists, selected_list))
        .width(style::SIDEBAR_WIDTH)
        .height(Length::Fill);

    let content = container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true);

    row![sidebar, content].into()
}

/// The "Read-only" label of a screen header. It never wraps, and in a header row
/// it keeps its full width next to an element that fills the rest.
pub(crate) fn read_only_label<'a>(palette: Palette) -> Element<'a, Message> {
    text(&texts().read_only_label)
        .size(style::FONT_SIZE_CAPTION)
        .font(style::FONT_SEMIBOLD)
        .wrapping(text::Wrapping::None)
        .style(move |_theme| style::text::read_only(palette))
        .into()
}
