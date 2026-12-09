//! LifeTech: Aurora Viewer's "#Aurora" inventory folder renamed to
//! LifeTech's names, once per session (`world::brand_folder`).

use super::App;

impl App {
    /// Once per session, after login and with the inventory's folders known,
    /// Aurora Viewer's "#Aurora" folder (with its AO and texture library) is
    /// renamed to LifeTech's names (`world::brand_folder`).
    pub(super) fn migrate_brand_folder(&mut self) {
        let inv = &self.world.inventory;
        if self.brand_folder_checked || self.demo || self.world.login.is_none() || !inv.folders.contains_key(&inv.root) {
            return;
        }
        self.brand_folder_checked = true;
        let changes = crate::world::brand_folder::migration(inv);
        if !changes.is_empty() {
            log::info!(
                "brand folder: renaming Aurora Viewer's #Aurora folders to LifeTech's ({})",
                changes.len()
            );
        }
        for change in changes {
            self.apply_inventory_action(crate::ui::inventory::InvAction::Edit(change));
        }
    }
}
