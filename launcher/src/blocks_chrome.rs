//! The classic look's chrome: one top bar with the brand, the instance picker, the page tabs,
//! the launcher's update, the account and Settings.
use super::*;

impl Launcher {
    /// The one bar over every page: the mark and name, the instance picker, the page tabs, then
    /// the launcher's update, the account and Settings.
    pub(crate) fn topbar(&mut self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let n = t.night;
        let mut nav = div()
            .flex()
            .flex_1()
            .min_w_0()
            .flex_wrap()
            .items_center()
            .gap(px(4.));
        for (page, label, icon) in Page::in_top_bar(self.wardrobe_shown()) {
            nav = nav.child(
                shell::tool_button(format!("nav-{label}"), icon, tr(label), self.page == page, &t)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.go(page);
                        cx.notify();
                    })),
            );
        }
        // A signed-in account shows its face (its skin, else its UUID's default).
        let (name, how) = self.who_plays();
        let face = self.accounts.selected().map(|a| a.uuid.clone());
        let picture = match face {
            Some(uuid) => (self.profile_heads)
                .draw(Some(&uuid), 28., self.scale, &t)
                .into_any_element(),
            None => div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(28.))
                .bg(plate::alpha(n.card_hi, n.card_hi_alpha))
                .rounded(px(8.))
                .child(blocks::icon("user", 16., shell::c(n.muted)))
                .into_any_element(),
        };
        let account = shell::chip("account", &t)
            .max_w(px(200.))
            .child(div().relative().child(picture))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(
                        shell::text(theme::night::UI, shell::c(n.ink))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(px(16.))
                            .truncate()
                            .child(name),
                    )
                    .child(
                        shell::text(theme::night::CAPTION, shell::c(n.muted))
                            .truncate()
                            .child(how),
                    ),
            )
            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                if this.closed_by_this_press(event) {
                    return;
                }
                this.account_menu = !this.account_menu;
                if this.account_menu {
                    // Who can play may have changed elsewhere since the window opened.
                    this.accounts = Accounts::load();
                    this.load_profile_heads();
                }
                cx.notify();
            }));
        let account = div()
            .relative()
            .child(account)
            .children(self.account_menu(cx));
        let settings = shell::icon_button(
            "nav-Settings",
            "sliders",
            40.,
            self.page == Page::Settings,
            &t,
        )
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.go(Page::Settings);
            cx.notify();
        }));
        // The last native build's log, when there is one (`native_log_page`).
        let build_log = self.native_log.available.then(|| {
            tab_action("topbar-native-log", "Build log", &t).on_click(cx.listener(
                |this, _: &ClickEvent, _, cx| {
                    this.native_log_open();
                    cx.notify();
                },
            ))
        });
        // Custom title bars carry the mark and name already.
        let brand = (!titlebar::draws_brand(window)).then(|| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(10.))
                .child(mark(24., &t))
                .child(
                    shell::text(theme::night::TITLE, shell::c(n.ink))
                        .font_family(theme::DISPLAY_FONT)
                        .child(tr("RustCraft")),
                )
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .min_h(px(theme::TOPBAR))
            .py(px(4.))
            .flex_wrap()
            .min_w_0()
            .pl(px(theme::PAGE_GUTTER - 14.))
            .pr(px(12.))
            .gap(px(10.))
            .border_b_1()
            .border_color(plate::alpha(n.stroke, n.rule_alpha))
            .children(brand)
            .child(nav)
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .children(build_log)
                    .children(self.update_pill(cx))
                    .child(account)
                    .child(settings),
            )
    }

    /// The launcher's own update as a small pill in the bar, while there is one to show.
    fn update_pill(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = self.theme;
        match &self.self_update {
            SelfUpdate::Downloading(version, f) => Some(
                shell::text(theme::night::CAPTION, shell::c(t.night.muted))
                    .child(trf(
                        "Updating to {version} · {percent}%",
                        &[
                            ("version", version),
                            ("percent", &format!("{:.0}", f * 100.)),
                        ],
                    ))
                    .into_any_element(),
            ),
            SelfUpdate::Ready(_) => Some(
                button("update-launcher", "Update", Kind::Secondary, &t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.apply_launcher_update(cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            ),
            SelfUpdate::Stuck(_) if !self.self_update_hidden => {
                let url = backend::download_page(&self.links.website);
                Some(
                    button("download-launcher", "Update failed", Kind::Secondary, &t)
                        .on_click(move |_, _, cx| cx.open_url(&url))
                        .into_any_element(),
                )
            }
            _ => None,
        }
    }

    /// The bottom strip, Prism's status bar: the selected instance and its version on the
    /// left, the launcher's version on the right.
    pub(crate) fn status_bar(&self, t: &Theme) -> Div {
        let n = t.night;
        let left = self.selected_instance().map_or_else(
            || tr("No instance").to_string(),
            |i| format!("{} · {}", i.name, self.sheet_version(i)),
        );
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(26.))
            .px(px(theme::PAGE_GUTTER - 14.))
            .gap(px(8.))
            .border_t_1()
            .border_color(plate::alpha(n.stroke, n.rule_alpha))
            .child(shell::text(theme::night::CAPTION, shell::c(n.muted)).child(left))
            .child(div().flex_1())
            .child(
                shell::text(theme::night::CAPTION, shell::c(n.muted)).child(trf(
                    "RustCraft {version}",
                    &[("version", backend::VERSION)],
                )),
            )
    }

    /// The instance picker in the bar: the selected instance's icon, name and version, and a
    /// menu with every instance and a way to make a new one.
    pub(crate) fn instance_picker(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let n = t.night;
        let instance = self.selected_instance().cloned();
        let (name, sub) = match &instance {
            Some(i) => (
                i.name.clone(),
                self.sheet_version(i),
            ),
            None => (tr("No instance").to_string(), String::new()),
        };
        let icon = instance
            .as_ref()
            .map(|i| self.instance_icon(i, 26.))
            .unwrap_or_else(|| {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(26.))
                    .bg(plate::alpha(n.card_hi, n.card_hi_alpha))
                    .rounded(px(7.))
                    .child(blocks::icon("package", 14., shell::c(n.muted)))
                    .into_any_element()
            });
        let open = self.instance_menu;
        let chip = div()
            .id("instance-picker")
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .h(px(40.))
            .pl(px(6.))
            .pr(px(12.))
            .rounded(px(theme::night::RADIUS_CONTROL))
            .border_1()
            .border_color(plate::alpha(
                n.stroke,
                if open { n.stroke_alpha * 2. } else { n.stroke_alpha },
            ))
            .bg(plate::alpha(n.card, n.card_alpha))
            .cursor_pointer()
            .hover(move |s| s.bg(plate::alpha(n.card_hi, n.card_hi_alpha)))
            .child(div().relative().child(icon))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .max_w(px(220.))
                    .child(
                        shell::text(theme::night::UI, shell::c(n.ink))
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(name),
                    )
                    .when(!sub.is_empty(), |d| {
                        d.child(
                            shell::text(theme::night::CAPTION, shell::c(n.muted))
                                .truncate()
                                .child(sub),
                        )
                    }),
            )
            .child(blocks::icon(
                "chevron-down",
                14.,
                shell::c(if open { n.ink } else { n.muted }),
            ))
            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                if closed_by_press(this.instance_closed_at.take(), event) {
                    return;
                }
                this.instance_menu = !this.instance_menu;
                cx.notify();
            }));
        keyboard(track_hover(chip, "instance-picker".into()), &t)
    }

    /// The instance picker's menu, while open: every instance, then a new one.
    pub(crate) fn instance_menu_el(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.instance_menu {
            return None;
        }
        let t = self.theme;
        let n = t.night;
        let heading = |label: String| shell::heading(label, &t);
        let mut menu = div()
            .id("instance-menu")
            .absolute()
            .top(px(theme::TOPBAR - 8.))
            .left(px(theme::PAGE_GUTTER - 14.))
            .w(px(320.))
            .max_h(px(480.))
            .overflow_y_scroll()
            .p(px(6.))
            .rounded(px(theme::RADIUS_PLATE))
            .border_1()
            .border_color(plate::alpha(n.stroke, n.stroke_alpha))
            .bg(t.surface)
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.instance_menu = false;
                this.instance_closed_at = Some(event.position);
                cx.notify();
            }));
        menu = menu.children(self.instance_items(heading, cx));
        menu = menu.child(div().my(px(4.)).h(px(1.)).bg(t.rule)).child(
            div()
                .id("instance-new")
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(40.))
                .px(px(10.))
                .rounded(px(theme::RADIUS))
                .cursor_pointer()
                .text_color(shell::c(n.ink_soft))
                .hover(move |s| s.bg(t.plate_soft).text_color(shell::c(n.ink)))
                .child(blocks::icon("plus", 14., shell::c(n.muted)))
                .child(shell::text(theme::night::UI, shell::c(n.ink_soft)).child(tr("New instance")))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.instance_menu = false;
                    this.open_instance_dialog(None);
                    cx.notify();
                })),
        );
        Some(gpui::deferred(menu).with_priority(1).into_any_element())
    }

    /// Whether `event` is the press that just closed a menu from outside it (on the menu's
    /// own button): the button then leaves the menu closed instead of opening it again.
    pub(crate) fn closed_by_this_press(&mut self, event: &ClickEvent) -> bool {
        closed_by_press(self.menu_closed_at.take(), event)
    }

    pub(crate) fn picker(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let instance = self.selected_instance();
        let label =
            instance.map_or_else(|| tr("No version").to_string(), |i| self.sheet_version(i));
        // As tall as Play: "Version" over the tag, and a chevron.
        let n = t.night;
        let mut wrap = div().relative().child(
            keyboard(div().id("picker"), &t)
                .relative()
                .flex()
                .items_center()
                .gap(px(14.))
                .h(px(theme::night::PLAY))
                .pl(px(14.))
                .pr(px(12.))
                .rounded(px(theme::night::RADIUS_CONTROL))
                .bg(plate::alpha(n.card_hi, n.card_hi_alpha))
                .border_1()
                .border_color(plate::alpha(n.stroke, n.stroke_alpha))
                .cursor_pointer()
                .hover(move |s| s.border_color(plate::alpha(n.stroke, 3. * n.stroke_alpha)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            shell::text(theme::night::CAPTION, t.muted)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(tr("Version").to_string()),
                        )
                        .child(shell::text(theme::night::UI, t.ink).child(label)),
                )
                .child(blocks::icon("chevron-down", 20., t.muted))
                .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                    if !this.closed_by_this_press(event) {
                        this.picker.open = !this.picker.open;
                    }
                    cx.notify();
                })),
        );
        if let Some(instance) = instance.filter(|i| self.picker.open && i.java.is_none()) {
            let mut menu = div()
                .absolute()
                .top(px(theme::night::PLAY + 6.))
                .left_0()
                .w(px(340.))
                .p(px(6.))
                .rounded(px(theme::night::RADIUS_CONTROL))
                .border_1()
                .border_color(plate::alpha(n.stroke, 2. * n.stroke_alpha))
                .bg(t.surface)
                .flex()
                .flex_col()
                .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.picker.open = false;
                    this.menu_closed_at = Some(event.position);
                    cx.notify();
                }));
            let follows = horizon_launcher::nightly::latest_for(
                instance.channel,
                &self.installed,
                self.settings.selected.as_deref(),
            );
            for tag in &self.installed {
                let id = instance.id.clone();
                let selected = self.selected() == Some(tag);
                let tag = tag.clone();
                let latest = follows.as_ref() == Some(&tag);
                menu = menu.child(
                    div()
                        .id(SharedString::from(format!("pick-{tag}")))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .h(px(32.))
                        .px(px(10.))
                        .rounded(px(theme::RADIUS))
                        .font_family(theme::MONO)
                        .text_size(px(theme::CAPTION.px))
                        .text_color(t.ink)
                        .cursor_pointer()
                        .hover(move |s| s.bg(t.plate_soft))
                        .child(div().min_w_0().truncate().child(tag.clone()))
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .gap(px(8.))
                                .when(latest, |d| {
                                    d.child(caps(tr("auto-update")).flex_none().text_color(t.muted))
                                })
                                .when(selected, |d| d.child(div().size(px(6.)).bg(t.accent))),
                        )
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Err(e) = this.use_version_for(&id, &tag) {
                                this.client_error = Some(e);
                            }
                            this.picker.open = false;
                            cx.notify();
                        })),
                );
            }
            menu = menu.child(div().my(px(6.)).h(px(1.)).bg(t.rule)).child(
                div()
                    .id("manage")
                    .flex()
                    .items_center()
                    .h(px(32.))
                    .px(px(10.))
                    .rounded(px(theme::RADIUS))
                    .text_size(px(theme::LABEL.px))
                    .text_color(t.muted)
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.plate_soft).text_color(t.ink))
                    .child(tr("Manage versions"))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.go(Page::Versions);
                        this.picker.open = false;
                        cx.notify();
                    })),
            );
            wrap = wrap.child(gpui::deferred(menu).with_priority(1));
        }
        wrap
    }
}
