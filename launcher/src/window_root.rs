//! The window's root: the flat page colour behind the launcher and the launcher over it, as two
//! sibling views. A view's frame dirties the views it sits in, so a drifting backdrop inside the
//! launcher drew the whole launcher again on every frame. As siblings, the backdrop draws its
//! last frame and this thin root; the launcher is drawn from its last frame (GPUI Fast retains
//! views).
use crate::Launcher;
use gpui::{div, prelude::*, Context, Entity, Hsla, IntoElement, Render, Window};

pub struct Backdrop {
    colour: Option<Hsla>,
}

impl Backdrop {
    pub fn new() -> Self {
        Self { colour: None }
    }

    /// Called from the launcher's frame: draws again only when the colour changed.
    pub fn set(&mut self, colour: Hsla, cx: &mut Context<Self>) {
        if self.colour != Some(colour) {
            self.colour = Some(colour);
            cx.notify();
        }
    }
}

impl Render for Backdrop {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .when_some(self.colour, |d, colour| d.bg(colour))
    }
}

pub struct Shell {
    backdrop: Entity<Backdrop>,
    launcher: Entity<Launcher>,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let launcher = cx.new(|cx| Launcher::new(window, cx));
        let backdrop = launcher.read(cx).backdrop.clone();
        Self { backdrop, launcher }
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .child(self.backdrop.clone())
            .child(self.launcher.clone())
    }
}
