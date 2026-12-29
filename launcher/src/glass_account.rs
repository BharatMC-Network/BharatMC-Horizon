//! Settings' Account card in the glass look, as the mockup's: who plays now (a big head, the
//! name, how), and the Microsoft card beside it with its white Sign in with Microsoft button.
//!
//! Not in the mockup, kept in its patterns: the Microsoft accounts already signed in (in the
//! Microsoft card, with Play as, Refresh and Sign out), the sign-in's code, progress and problems.

use super::*;
use crate::glass_ui::{self as ui, white, Tone};
use horizon_theme::glass::{ink, radius};

impl Launcher {
    pub(super) fn glass_account(&mut self, cx: &mut Context<Self>) -> Div {
        let wide = self.window_width >= crate::glass_home::WIDE;
        // Signed out, "who plays" would only repeat the Microsoft card's call to sign in,
        // unless offline accounts exist.
        if self.accounts.selected().is_none() && self.accounts.offline.is_empty() {
            return div().child(self.glass_microsoft_card(cx).w_full());
        }
        let offline_card = self.glass_offline_card(cx);
        let left = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .when(self.accounts.selected().is_some(), |d| {
                d.child(self.glass_who_plays())
            })
            .child(offline_card);
        let right = self.glass_microsoft_card(cx);
        if wide {
            div()
                .flex()
                .flex_row()
                .gap(px(8.))
                .child(left.flex_1().min_w(px(280.)).p(px(20.)))
                .child(right.flex_none().w(px(360.)))
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(left.w_full().min_w_0().p(px(20.)))
                .child(right.w_full())
        }
    }

    /// The player now.
    fn glass_who_plays(&self) -> Div {
        let t = self.theme;
        let (uuid, name, status) = match self.accounts.selected() {
            Some(a) => (
                Some(a.uuid.clone()),
                a.name.clone(),
                match self.auth_status.get(&a.uuid) {
                    Some(status)
                        if cfg!(target_os = "macos")
                            && status.state == account::session::State::SignInRequired =>
                    {
                        (Tone::Off, tr(status.label()))
                    }
                    _ => (Tone::Live, tr("Microsoft account · online servers too")),
                },
            ),
            None => (
                None,
                tr("Sign in with Microsoft").to_string(),
                (Tone::Off, tr(account::NEEDS_OWNER)),
            ),
        };
        let head = div()
            .flex_none()
            .size(px(56.))
            .child(
                self.profile_heads
                    .draw(uuid.as_deref(), 56., 14., self.scale, &t),
            );
        let header = div().flex().items_center().gap(px(16.)).child(head).child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .gap(px(10.))
                .child(
                    div()
                        .font_family(horizon_theme::glass::DISPLAY_FONT)
                        .font_weight(FontWeight::SEMIBOLD)
                        // A compact summary: the top bar and the account rows name the
                        // player too, so this is no page headline.
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .text_color(white(ink::FULL))
                        .truncate()
                        .child(name),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(8.))
                        .child(ui::dot(status.0).mt(px(7.)))
                        .child(
                            ui::text(14., FontWeight::NORMAL, 0.65)
                                .flex_1()
                                .min_w_0()
                                .line_height(px(21.))
                                .child(status.1),
                        ),
                ),
        );

        div().flex().flex_col().child(header)
    }

    /// The Microsoft card: the accounts signed in here, then adding one (the mockup's card).
    fn glass_microsoft_card(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let has_accounts = !self.accounts.accounts.is_empty();
        let (rows, _) = if has_accounts {
            ui::flat_rows(|| self.microsoft_rows(cx))
        } else {
            (div(), 0)
        };
        let (title, detail, action) = self.sign_in_parts(cx);
        let configured = account::client_id().is_some();
        let idle = self.sign_in_state.is_none()
            || matches!(self.sign_in_state, Some(SignInState::Done(_)));
        let first = !has_accounts && self.sign_in_target.is_none();
        let heading = if first {
            tr("Play online with your Microsoft account").to_string()
        } else {
            title
        };
        let note: AnyElement = if !configured {
            div()
                .child(tr("Not configured in this build"))
                .into_any_element()
        } else if first && self.sign_in_state.is_none() {
            div()
                .child(tr(
                    "Sign in with the account that owns Minecraft: Java Edition. Your name and \
                     skin come along to online servers, like in other launchers.",
                ))
                .into_any_element()
        } else {
            detail.into_any_element()
        };
        // Adding an account is the mockup's white button; signing one in again, the code,
        // the waiting and a needed restart keep their own buttons.
        let adds = idle && self.sign_in_target.is_none() && !self.sign_in_needs_restart();
        let button: Option<AnyElement> = if configured && adds {
            Some(
                keyboard(
                    div()
                        .id("glass-sign-in")
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(10.))
                        .h(px(48.))
                        .w_full()
                        .mt(px(24.))
                        .rounded(px(radius::ROW))
                        .bg(gpui::white())
                        .cursor_pointer()
                        .hover(|s| s.opacity(0.9))
                        .font_family(horizon_theme::glass::FONT)
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(gpui::rgb(0x100a1f))
                        .child(microsoft::logo(18.))
                        .child(tr("Sign in with Microsoft")),
                    &t,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.start_sign_in();
                    cx.notify();
                }))
                .into_any_element(),
            )
        } else {
            action.map(|a| div().mt(px(20.)).child(a).into_any_element())
        };
        div()
            .flex()
            .flex_col()
            .rounded(px(16.))
            .bg(white(0.045))
            .p(px(24.))
            .when(has_accounts, |d| {
                d.child(rows.mx(px(-16.)).mt(px(-16.)).mb(px(16.)))
            })
            .child(microsoft::logo(36.))
            .child(
                div()
                    .mt(px(20.))
                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(22.))
                    .line_height(px(27.5))
                    .text_color(white(ink::FULL))
                    .child(heading),
            )
            .child(
                ui::text(14., FontWeight::NORMAL, 0.65)
                    .mt(px(8.))
                    .line_height(px(21.7))
                    .child(note),
            )
            .children(button)
            .when(configured, |d| {
                d.child(
                    ui::text(12., FontWeight::NORMAL, 0.45)
                        .mt(px(12.))
                        .line_height(px(18.))
                        .child(tr(
                            "Microsoft's own page opens in your browser. Horizon never sees your \
                             password.",
                        )),
                )
            })
    }

    /// Offline accounts card with per-row pencil rename button and UUID-change notice.
    fn glass_offline_card(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let active = self.accounts.active_player();
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .rounded(px(14.))
            .bg(white(0.04))
            .p(px(14.))
            .child(ui::text(13., FontWeight::SEMIBOLD, ink::FULL).child(tr("Offline accounts")));

        for (i, name) in self.accounts.offline.clone().into_iter().enumerate() {
            let is_renaming = self
                .offline_rename_target
                .as_deref()
                .is_some_and(|n| n.eq_ignore_ascii_case(&name));
            let is_selected = matches!(
                active,
                Some(horizon_launcher::account::Player::Offline(ref cur))
                    if cur.eq_ignore_ascii_case(&name)
            );
            if is_renaming {
                let focused = self.offline_rename_focused;
                let edit_box = div()
                    .id(("offline-rename-input", i))
                    .track_focus(&self.offline_rename_focus)
                    .flex()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .h(px(32.))
                    .px(px(10.))
                    .rounded(px(radius::CONTROL))
                    .bg(white(0.08))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        window.focus(&this.offline_rename_focus, cx);
                        cx.notify();
                    }))
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                        match line_edit::handle(&mut this.offline_rename_edit, ev, cx) {
                            line_edit::Key::Pass => return,
                            line_edit::Key::Enter => this.commit_offline_rename(),
                            line_edit::Key::Escape => {
                                this.offline_rename_target = None;
                                this.offline_rename_error = None;
                            }
                            _ => {}
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .child(line_edit::content_with(
                        &self.offline_rename_edit,
                        &t,
                        focused,
                        false,
                        false,
                        tr("Offline name").into(),
                    ));
                list = list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(line_edit::mouse(edit_box, cx, |this| {
                            &mut this.offline_rename_edit
                        }))
                        .child(
                            button("offline-rename-save", "Save", Kind::Primary, &t).on_click(
                                cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.commit_offline_rename();
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            button("offline-rename-cancel", "Cancel", Kind::Secondary, &t)
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.offline_rename_target = None;
                                    this.offline_rename_error = None;
                                    cx.notify();
                                })),
                        ),
                );
            } else {
                let rename_name = name.clone();
                let pick_name = name.clone();
                list = list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(8.))
                        .py(px(6.))
                        .rounded(px(radius::CONTROL))
                        .when(is_selected, |d| d.bg(white(0.06)))
                        .child(
                            div()
                                .id(("offline-row-select", i))
                                .flex_1()
                                .min_w_0()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    let mut accounts = Accounts::load();
                                    if accounts.select_offline(&pick_name) {
                                        let _ = accounts.save();
                                        this.accounts = accounts;
                                    }
                                    cx.notify();
                                }))
                                .child(
                                    ui::text(14., FontWeight::MEDIUM, ink::FULL)
                                        .truncate()
                                        .child(name),
                                ),
                        )
                        .child(
                            ui::icon_button(
                                SharedString::from(format!("offline-rename-{i}")),
                                tr("Rename…"),
                                "pencil",
                                28.,
                                14.,
                                8.,
                                false,
                                &t,
                            )
                            .on_click(cx.listener(
                                move |this, _: &ClickEvent, window, cx| {
                                    this.start_offline_rename(rename_name.clone());
                                    window.focus(&this.offline_rename_focus, cx);
                                    cx.notify();
                                },
                            )),
                        ),
                );
            }
        }
        if self.offline_add_open {
            let focused = self.offline_rename_focused;
            let add_box = div()
                .id("offline-add-input")
                .track_focus(&self.offline_rename_focus)
                .flex()
                .items_center()
                .flex_1()
                .min_w_0()
                .h(px(32.))
                .px(px(10.))
                .rounded(px(radius::CONTROL))
                .bg(white(0.08))
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    window.focus(&this.offline_rename_focus, cx);
                    cx.notify();
                }))
                .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                    match line_edit::handle(&mut this.offline_rename_edit, ev, cx) {
                        line_edit::Key::Pass => return,
                        line_edit::Key::Enter => this.commit_offline_add(),
                        line_edit::Key::Escape => {
                            this.offline_add_open = false;
                            this.offline_rename_error = None;
                        }
                        _ => {}
                    }
                    cx.stop_propagation();
                    cx.notify();
                }))
                .child(line_edit::content_with(
                    &self.offline_rename_edit,
                    &t,
                    focused,
                    false,
                    false,
                    tr("Enter username (3–16 chars)").into(),
                ));
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(line_edit::mouse(add_box, cx, |this| {
                        &mut this.offline_rename_edit
                    }))
                    .child(
                        button("offline-add-save", "Add", Kind::Primary, &t).on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.commit_offline_add();
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        button("offline-add-cancel", "Cancel", Kind::Secondary, &t).on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.offline_add_open = false;
                                this.offline_rename_error = None;
                                cx.notify();
                            }),
                        ),
                    ),
            );
        } else {
            list = list.child(
                div().pt(px(2.)).child(
                    button("offline-add-btn", "Add offline name…", Kind::Secondary, &t).on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.start_offline_add();
                            window.focus(&this.offline_rename_focus, cx);
                            cx.notify();
                        }),
                    ),
                ),
            );
        }
        if let Some(err) = &self.offline_rename_error {
            list = list.child(
                ui::text(12., FontWeight::NORMAL, 1.)
                    .text_color(ui::warn())
                    .child(err.clone()),
            );
        }
        if let Some(notice) = &self.offline_rename_notice {
            list = list.child(
                ui::text(12., FontWeight::NORMAL, 0.7)
                    .text_color(ui::live())
                    .child(notice.clone()),
            );
        }
        list
    }
}
