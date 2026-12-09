//! Who plays: the top bar's quick switch (a menu under the account chip) between the signed-in
//! Microsoft accounts.
use super::*;

impl Launcher {
    /// The chip's two lines: the name that plays, and how.
    pub(super) fn who_plays(&self) -> (String, &'static str) {
        match self.accounts.selected() {
            Some(a) => (a.name.clone(), tr("Microsoft account")),
            None => (String::new(), tr("Sign in with Microsoft")),
        }
    }

    pub(super) fn play_as(&mut self, uuid: &str) {
        let mut accounts = Accounts::load();
        let done = accounts.play_as(uuid).and_then(|()| accounts.save());
        match done {
            Ok(()) => self.accounts = accounts,
            Err(e) => self.sign_in_state = Some(SignInState::Done(Err(e))),
        }
        self.account_menu = false;
    }

    /// Everyone the player can play as (each account's UUID and name), with how each signs in.
    pub(super) fn players(&self) -> Vec<(String, String, &'static str)> {
        self.accounts
            .accounts
            .iter()
            .map(|a| (a.uuid.clone(), a.name.clone(), tr("Microsoft")))
            .collect()
    }

    /// The menu under the account chip, while open.
    pub(super) fn account_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.account_menu {
            return None;
        }
        let t = self.theme;
        let n = t.night;
        let now = self.accounts.selected().map(|a| a.uuid.clone());
        let mut menu = div()
            .id("account-menu")
            .absolute()
            .top(px(46.))
            .right_0()
            .w(px(280.))
            .p(px(6.))
            .rounded(px(theme::RADIUS_PLATE))
            .border_1()
            .border_color(t.outline)
            .bg(t.surface)
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.account_menu = false;
                this.menu_closed_at = Some(event.position);
                cx.notify();
            }));
        for (i, (who, name, how)) in self.players().into_iter().enumerate() {
            let chosen = Some(&who) == now.as_ref();
            menu = menu.child(
                div()
                    .id(SharedString::from(format!("account-pick-{i}")))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .h(px(46.))
                    .px(px(10.))
                    .rounded(px(theme::RADIUS))
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.plate_soft))
                    .child(
                        self.profile_heads
                            .draw(Some(who.as_str()), 24., self.scale, &t),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                shell::text(theme::night::UI, shell::c(n.ink))
                                    .truncate()
                                    .child(name),
                            )
                            .child(
                                shell::text(theme::night::CAPTION, shell::c(n.muted))
                                    .truncate()
                                    .child(how),
                            ),
                    )
                    .when(chosen, |d| d.child(div().size(px(6.)).bg(t.accent)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.play_as(&who);
                        cx.notify();
                    })),
            );
        }
        let link_row = |id: &'static str, label: &str, icon: &'static str, url: String| {
            let id = SharedString::from(id);
            div()
                .id(id.clone())
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(34.))
                .px(px(10.))
                .rounded(px(theme::RADIUS))
                .cursor_pointer()
                .text_color(t.muted)
                .hover(move |s| s.bg(t.plate_soft).text_color(t.ink))
                .child(crate::blocks::icon(icon, 15., t.muted))
                .child(
                    shell::text(theme::night::UI, shell::c(n.muted))
                        .child(label.to_string()),
                )
                .on_click(move |_, _, cx| cx.open_url(&url))
        };
        let mut links = Vec::new();
        if !self.links.discord.is_empty() {
            links.push(link_row(
                "link-discord",
                "Discord",
                "message",
                self.links.discord.clone(),
            ));
        }
        if !self.links.docs.is_empty() {
            links.push(link_row(
                "link-docs",
                tr("Documentation"),
                "book",
                self.links.docs.clone(),
            ));
        }
        if !self.links.roadmap.is_empty() {
            links.push(link_row(
                "link-roadmap",
                tr("Roadmap"),
                "map",
                self.links.roadmap.clone(),
            ));
        }
        if !self.links.website.is_empty() {
            links.push(link_row(
                "link-website",
                tr("Website"),
                "globe",
                self.links.website.clone(),
            ));
        }
        if !self.links.sponsor.is_empty() {
            links.push(link_row(
                "link-sponsor",
                tr("Sponsor"),
                "heart",
                self.links.sponsor.clone(),
            ));
        }
        if !links.is_empty() {
            menu = menu
                .child(div().my(px(6.)).h(px(1.)).bg(t.rule))
                .children(links);
        }
        menu = menu.child(div().my(px(6.)).h(px(1.)).bg(t.rule)).child(
            div()
                .id("account-manage")
                .flex()
                .items_center()
                .h(px(32.))
                .px(px(10.))
                .rounded(px(theme::RADIUS))
                .cursor_pointer()
                .hover(move |s| s.bg(t.plate_soft))
                .child(shell::text(theme::night::UI, shell::c(n.muted)).child(tr("Manage accounts")))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.account_menu = false;
                    this.go(Page::Settings);
                    cx.notify();
                })),
        );
        menu = menu.child(
            div()
                .px(px(10.))
                .pt(px(4.))
                .pb(px(6.))
                .child(
                    shell::text(theme::night::CAPTION, shell::c(n.muted)).child(trf(
                        "Launcher {version}",
                        &[("version", backend::VERSION)],
                    )),
                ),
        );
        Some(gpui::deferred(menu).with_priority(1))
    }
}
