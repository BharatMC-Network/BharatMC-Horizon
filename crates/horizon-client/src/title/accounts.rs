//! Title Screen (Home Screen) Account Switcher UI (`Mode::Accounts`), modelled on the
//! In-Game Account Switcher flow cleanly for offline & hybrid play.
use super::*;
use crate::account_switcher;

const PER_PAGE: usize = 5;

pub(super) struct AccountsLayout {
    pub box_left: f32,
    pub box_w: f32,
    pub input_rect: [f32; 4],
    pub add_rect: [f32; 4],
    pub random_rect: [f32; 4],
    pub rows_top: f32,
    pub row_h: f32,
    pub prev_rect: [f32; 4],
    pub next_rect: [f32; 4],
    pub back_rect: [f32; 4],
}

pub(super) fn layout(w: f32, h: f32) -> AccountsLayout {
    let box_w = 340.0f32.min(w - 32.0).max(240.0);
    let box_left = ((w - box_w) * 0.5).floor();
    let input_w = (box_w - 156.0).max(110.0);
    let input_rect = [box_left, 56.0, input_w, 20.0];
    let add_rect = [box_left + input_w + 6.0, 56.0, 82.0, 20.0];
    let random_rect = [box_left + input_w + 94.0, 56.0, 62.0, 20.0];
    let rows_top = 92.0;
    let row_h = 26.0;
    let footer_y = (h - 32.0).max(rows_top + PER_PAGE as f32 * row_h + 24.0);
    let prev_rect = [box_left, footer_y, 68.0, 20.0];
    let next_rect = [box_left + 74.0, footer_y, 68.0, 20.0];
    let back_rect = [box_left + box_w - 92.0, footer_y, 92.0, 20.0];
    AccountsLayout {
        box_left,
        box_w,
        input_rect,
        add_rect,
        random_rect,
        rows_top,
        row_h,
        prev_rect,
        next_rect,
        back_rect,
    }
}

pub(super) fn visible_slice(total: usize, page: usize) -> (usize, usize, usize) {
    let pages = total.div_ceil(PER_PAGE).max(1);
    let page = page.min(pages - 1);
    let start = page * PER_PAGE;
    let end = (start + PER_PAGE).min(total);
    (page, pages, end)
}

impl Title {
    pub fn set_active_player(&mut self, name: String) {
        if crate::offline_name::is_valid(&name) {
            self.active_player = name;
        }
    }

    pub(super) fn game_root_dir(&self) -> &Path {
        self.saves.parent().unwrap_or(&self.saves)
    }

    pub fn open_accounts(&mut self) {
        self.accounts_list =
            account_switcher::load_accounts(self.game_root_dir(), Some(&self.active_player));
        self.account_input.clear();
        self.account_focused = true;
        self.account_status = None;
        self.account_scroll = 0;
        self.focused_button = None;
        self.set_mode(Mode::Accounts);
    }

    pub(super) fn draw_accounts(
        &self,
        atlas: &HudAtlas,
        batch: &mut HudBatch,
        cursor: (f32, f32),
        phases: &mut dyn FnMut(crate::screen_draw::RenderPhase, &mut HudBatch),
    ) {
        let (w, h) = (batch.width.ceil(), batch.height.ceil());
        crate::ui::menu_background(batch, atlas, 0.0, 0.0, w, h, false);
        phases(crate::screen_draw::RenderPhase::Background, batch);
        let l = layout(w, h);

        let title = "Account Switcher";
        let tw = HudBatch::text_width(atlas, title);
        batch.text(atlas, title, ((w - tw) * 0.5).floor(), 14.0, u32::MAX, true);

        let active_uuid = account_switcher::short_uuid(&self.active_player);
        let sub = format!("Active: {} (Offline · {})", self.active_player, active_uuid);
        let sw = HudBatch::text_width(atlas, &sub);
        batch.text(
            atlas,
            &sub,
            ((w - sw) * 0.5).floor(),
            30.0,
            rgba(125, 211, 252, 255),
            true,
        );

        let input_hover = crate::ui::hovered(
            cursor,
            l.input_rect[0],
            l.input_rect[1],
            l.input_rect[2],
            l.input_rect[3],
        );
        self.caret.borrow_mut().draw_hovered(
            batch,
            atlas,
            (account_switcher::FIELD_ID, &self.account_input, 16),
            l.input_rect,
            self.account_focused,
            self.started,
            input_hover,
        );
        if self.account_input.is_empty() && !self.account_focused {
            batch.text_styled(
                atlas,
                &Text::literal("Enter username...")
                    .italic()
                    .with_color(crate::text::GRAY),
                l.input_rect[0] + 4.0,
                l.input_rect[1] + 6.0,
                u32::MAX,
                true,
            );
        }

        draw_acct_btn(batch, atlas, cursor, l.add_rect, "Add & Use", true);
        draw_acct_btn(batch, atlas, cursor, l.random_rect, "Random", true);

        let (page, pages, end) = visible_slice(self.accounts_list.len(), self.account_scroll);
        let start = page * PER_PAGE;
        for (slot, name) in self.accounts_list[start..end].iter().enumerate() {
            let y = l.rows_top + slot as f32 * l.row_h;
            let active = name.eq_ignore_ascii_case(&self.active_player);
            let bg = if active {
                rgba(16, 42, 70, 210)
            } else {
                rgba(15, 23, 42, 180)
            };
            batch.fill(atlas, l.box_left, y, l.box_w, 22.0, bg);
            let label_color = if active {
                rgba(56, 189, 248, 255)
            } else {
                u32::MAX
            };
            let uuid_tag = account_switcher::short_uuid(name);
            batch.text(
                atlas,
                &format!("{name}  ({uuid_tag})"),
                l.box_left + 8.0,
                y + 7.0,
                label_color,
                true,
            );
            let del_rect = [l.box_left + l.box_w - 28.0, y + 1.0, 26.0, 20.0];
            let use_rect = [del_rect[0] - 66.0, y + 1.0, 62.0, 20.0];
            draw_acct_btn(
                batch,
                atlas,
                cursor,
                use_rect,
                if active { "Active" } else { "Switch" },
                !active,
            );
            draw_acct_btn(
                batch,
                atlas,
                cursor,
                del_rect,
                "X",
                self.accounts_list.len() > 1,
            );
        }

        if let Some((is_err, msg)) = &self.account_status {
            let status_y = l.rows_top + PER_PAGE as f32 * l.row_h + 6.0;
            let col = if *is_err {
                rgba(248, 113, 113, 255)
            } else {
                rgba(52, 211, 153, 255)
            };
            batch.text(atlas, msg, l.box_left, status_y, col, true);
        }

        if pages > 1 {
            draw_acct_btn(batch, atlas, cursor, l.prev_rect, "< Prev", page > 0);
            draw_acct_btn(
                batch,
                atlas,
                cursor,
                l.next_rect,
                "Next >",
                page + 1 < pages,
            );
        }
        draw_acct_btn(batch, atlas, cursor, l.back_rect, "Back", true);
    }

    pub(super) fn switch_to_offline(&mut self, raw: &str) -> Action {
        match account_switcher::add_and_select(self.game_root_dir(), raw) {
            Ok(name) => {
                self.active_player = name.clone();
                self.accounts_list = account_switcher::load_accounts(
                    self.game_root_dir(),
                    Some(&self.active_player),
                );
                self.account_input.clear();
                self.account_status = Some((false, format!("Switched to {name} (Offline)")));
                Action::SwitchAccount(name)
            }
            Err(err) => {
                self.account_status = Some((true, err));
                Action::None
            }
        }
    }

    pub(super) fn accounts_submit(&mut self) -> (Action, bool) {
        if self.account_input.trim().is_empty() {
            return (Action::None, false);
        }
        let raw = self.account_input.clone();
        let action = self.switch_to_offline(&raw);
        let ok = !matches!(action, Action::None);
        (action, ok)
    }

    pub(super) fn accounts_click(&mut self, x: f32, y: f32, (w, h): (f32, f32)) -> (Action, bool) {
        let l = layout(w, h);
        if crate::ui::hovered(
            (x, y),
            l.input_rect[0],
            l.input_rect[1],
            l.input_rect[2],
            l.input_rect[3],
        ) {
            self.account_focused = true;
            return (Action::None, false);
        }
        self.account_focused = false;
        if crate::ui::hovered(
            (x, y),
            l.add_rect[0],
            l.add_rect[1],
            l.add_rect[2],
            l.add_rect[3],
        ) {
            let raw = self.account_input.clone();
            let act = self.switch_to_offline(&raw);
            return (act, true);
        }
        if crate::ui::hovered(
            (x, y),
            l.random_rect[0],
            l.random_rect[1],
            l.random_rect[2],
            l.random_rect[3],
        ) {
            let fresh = account_switcher::generate_fresh(&self.accounts_list);
            let act = self.switch_to_offline(&fresh);
            return (act, true);
        }
        if crate::ui::hovered(
            (x, y),
            l.back_rect[0],
            l.back_rect[1],
            l.back_rect[2],
            l.back_rect[3],
        ) {
            self.set_mode(Mode::Main);
            return (Action::None, true);
        }
        let (page, pages, end) = visible_slice(self.accounts_list.len(), self.account_scroll);
        if pages > 1 {
            if page > 0
                && crate::ui::hovered(
                    (x, y),
                    l.prev_rect[0],
                    l.prev_rect[1],
                    l.prev_rect[2],
                    l.prev_rect[3],
                )
            {
                self.account_scroll = page - 1;
                return (Action::None, true);
            }
            if page + 1 < pages
                && crate::ui::hovered(
                    (x, y),
                    l.next_rect[0],
                    l.next_rect[1],
                    l.next_rect[2],
                    l.next_rect[3],
                )
            {
                self.account_scroll = page + 1;
                return (Action::None, true);
            }
        }
        let start = page * PER_PAGE;
        let rows: Vec<String> = self.accounts_list[start..end].to_vec();
        for (slot, name) in rows.into_iter().enumerate() {
            let ry = l.rows_top + slot as f32 * l.row_h;
            let del_rect = [l.box_left + l.box_w - 28.0, ry + 1.0, 26.0, 20.0];
            let use_rect = [del_rect[0] - 66.0, ry + 1.0, 62.0, 20.0];
            if crate::ui::hovered((x, y), use_rect[0], use_rect[1], use_rect[2], use_rect[3])
                && !name.eq_ignore_ascii_case(&self.active_player)
            {
                let act = self.switch_to_offline(&name);
                return (act, true);
            }
            if crate::ui::hovered((x, y), del_rect[0], del_rect[1], del_rect[2], del_rect[3])
                && self.accounts_list.len() > 1
            {
                account_switcher::remove_name(self.game_root_dir(), &name);
                self.accounts_list = account_switcher::load_accounts(
                    self.game_root_dir(),
                    Some(&self.active_player),
                );
                let max_page = self
                    .accounts_list
                    .len()
                    .div_ceil(PER_PAGE)
                    .saturating_sub(1);
                self.account_scroll = self.account_scroll.min(max_page);
                self.account_status = Some((false, format!("Removed {name}")));
                return (Action::None, true);
            }
        }
        (Action::None, false)
    }
}

fn draw_acct_btn(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    cursor: (f32, f32),
    r: [f32; 4],
    label: &str,
    enabled: bool,
) {
    let hov = enabled && crate::ui::hovered(cursor, r[0], r[1], r[2], r[3]);
    crate::ui::button(
        batch,
        atlas,
        r[0],
        r[1],
        r[2],
        r[3],
        &Text::literal(label),
        enabled,
        hov,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_layout_buttons_do_not_overlap() {
        let l = layout(427.0, 240.0);
        assert!(l.input_rect[0] + l.input_rect[2] < l.add_rect[0]);
        assert!(l.add_rect[0] + l.add_rect[2] < l.random_rect[0]);
        assert!(l.prev_rect[0] + l.prev_rect[2] < l.next_rect[0]);
        assert!(l.next_rect[0] + l.next_rect[2] <= l.back_rect[0]);
    }
}
