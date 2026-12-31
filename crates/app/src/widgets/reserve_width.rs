//! A control whose caption changes must not change the control's size (D-80, task 120).
//!
//! `reserve_width(shown, reserve)` draws `shown` and **measures both**: the
//! widget is as wide and as tall as the larger of the two, so a button holding
//! "Pause" is the same size as the one holding "Resume" and what sits beside it
//! does not move when the caption flips.
//!
//! Why a widget and not one of the two shortcuts, both closed by the task:
//!
//! - *Invisible text.* A transparent copy of the other caption would reserve the
//!   width, and would also be a `Text` in the tree: counted by the control
//!   census, found by `Simulator::find`, read out by anything that walks it.
//!   Here the reserved child is **laid out and never anything else**: its node is
//!   dropped from the layout after it has been measured, and `draw`, `update`,
//!   `operate`, `mouse_interaction` and `overlay` only ever reach `shown`. A
//!   reservation nobody can see is also a thing nobody can find. (Each of those
//!   five is pinned by `reserve_width_reaches_only_the_shown_child`.)
//! - *A pixel width.* A literal goes stale the moment a caption or a locale
//!   changes; this measures the real captions, in the real font, in the locale
//!   the window is in.
//!
//! The reserved child still lives in the state tree (`children()` has two
//! entries) because `Text::layout` keeps its shaped paragraph there.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{Alignment, Element, Event, Length, Rectangle, Size, Vector, mouse};

/// `shown` is drawn and interacted with; `reserve` only contributes its size.
pub fn reserve_width<'a, Message>(
    shown: impl Into<Element<'a, Message>>,
    reserve: impl Into<Element<'a, Message>>,
) -> Element<'a, Message>
where
    Message: 'a,
{
    Element::new(ReserveWidth {
        shown: shown.into(),
        reserve: reserve.into(),
    })
}

struct ReserveWidth<'a, Message> {
    shown: Element<'a, Message>,
    reserve: Element<'a, Message>,
}

impl<Message> Widget<Message, iced::Theme, iced::Renderer> for ReserveWidth<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.shown), Tree::new(&self.reserve)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.shown, &self.reserve]);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let shown = self
            .shown
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        let reserve = self
            .reserve
            .as_widget_mut()
            .layout(&mut tree.children[1], renderer, limits);
        let size = Size::new(
            shown.size().width.max(reserve.size().width),
            shown.size().height.max(reserve.size().height),
        );
        // Only `shown` becomes a child node: from here on the reserve does not exist.
        layout::Node::with_children(
            size,
            vec![shown.align(Alignment::Center, Alignment::Center, size)],
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(child) = layout.children().next() {
            self.shown.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = layout.children().next() {
            self.shown
                .as_widget_mut()
                .operate(&mut tree.children[0], child, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Some(child) = layout.children().next() {
            self.shown.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        layout
            .children()
            .next()
            .map(|child| {
                self.shown.as_widget().mouse_interaction(
                    &tree.children[0],
                    child,
                    cursor,
                    viewport,
                    renderer,
                )
            })
            .unwrap_or_default()
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout<'a>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Message, iced::Theme, iced::Renderer>> {
        // Without this a `shown` with an overlay (a tooltip, a menu) would lose it
        // silently: the trait's default is `None`. The reserve's is never asked.
        let child = layout.children().next()?;
        self.shown.as_widget_mut().overlay(
            &mut tree.children[0],
            child,
            renderer,
            viewport,
            translation,
        )
    }
}
