//! The modules the phone's own system loads: Magisk's and KernelSU's keep
//! them the same way, each in a folder under `/data/adb/modules`.

use super::*;

/// One module the page lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleRow {
    /// The folder's name, which is how the module is known.
    pub id: String,
    pub name: String,
    /// Its version and author, as `module.prop` writes them.
    pub note: String,
    pub about: String,
    pub enabled: bool,
    /// Marked to be removed the next time the phone starts.
    pub removing: bool,
    /// A newer copy waits in `modules_update` for the next start.
    pub pending: bool,
    /// Its markers can take effect at the next start; a module with a
    /// staged copy or an early-boot state managed by Android cannot.
    pub editable: bool,
}

impl App {
    /// The modules read for the page, or why they could not be.
    pub fn modules(&self) -> Option<&Result<Vec<ModuleRow>, String>> {
        self.state.modules.as_ref()
    }

    /// The modules read, as the page shows them.
    pub fn set_modules(&mut self, rows: Result<Vec<ModuleRow>, String>) {
        self.state.modules = Some(rows);
        self.refresh();
    }

    /// Open the details of the module at this place in the list.
    pub fn open_module(&mut self, at: usize) {
        if self.state.modules.as_ref().is_some_and(|r| r.as_ref().is_ok_and(|list| at < list.len())) {
            self.state.module_at = Some(at);
            self.refresh();
        }
    }

    /// A module installed through `manager`; the toast says so.
    pub fn module_installed(&mut self, manager: &str, now: u64) {
        let said = format!("{manager}: {}", self.state.lang.pick(texts::modules::INSTALL_DONE));
        self.report(&said, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::testing::*;

    fn row(id: &str, enabled: bool) -> ModuleRow {
        ModuleRow {
            id: id.into(),
            name: format!("Module {id}"),
            note: "v1.0 · someone".into(),
            about: "what it does".into(),
            enabled,
            removing: false,
            pending: false,
            editable: true,
        }
    }

    #[test]
    fn the_page_lists_the_modules_and_opens_one_by_its_place() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Modules, W, H, PPD);
        app.set_modules(Ok(vec![row("a", true), row("b", false)]));
        assert!(tap(&mut app, &f, &i, Action::ModuleOpen(1)).is_empty());
        assert_eq!(app.screen(), Screen::ModuleInfo);
        assert_eq!(app.state.module_at, Some(1));
    }

    #[test]
    fn a_module_whose_next_start_is_already_decided_is_read_only() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Modules, W, H, PPD);
        let locked = ModuleRow { editable: false, ..row("a", true) };
        app.set_modules(Ok(vec![locked]));
        assert!(app.act(Action::ModuleToggle(0), 0).is_empty());
        assert!(app.act(Action::ModuleRemove(0), 0).is_empty());
        assert!(tap(&mut app, &f, &i, Action::ModuleOpen(0)).is_empty());
        assert_eq!(app.screen(), Screen::ModuleInfo);
        let mut c = crate::Canvas::new(W, H);
        app.compose(&mut c, &f, &i, "12:00", 0);
        assert!(app.act(Action::ModuleRemove(0), 0).is_empty());
    }

    #[test]
    fn the_apps_page_asks_for_its_list_as_it_opens() {
        // A page that shows what waits carries the asking on, and the asking
        // has to be there: the page waits for ever without it.
        let mut app = App::new(Screen::DataApps, W, H, PPD);
        assert_eq!(app.arrive(), vec![crate::app::Effect::ReadDataApps], "a recovery that starts on the page asks as well");
    }

    #[test]
    fn an_app_is_taken_off_by_the_slide_that_agrees_to_it() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::DataApps, W, H, PPD);
        app.state.apps = Some(Ok(vec![crate::app::DataApp {
            package: "com.x".into(),
            dir: "/data/app/com.x-1".into(),
            label: "X".into(),
            version: String::new(),
            installed: 1,
            updated: 1,
            size: 10,
            icon: Vec::new(),
            system: false,
        }]));
        app.refresh();
        // A tap on the row opens the app page; the track sits there, under
        // the app it names, and nothing is taken off until slid across.
        assert!(tap(&mut app, &f, &i, Action::DataAppOpen(0)).is_empty());
        assert_eq!(app.screen(), Screen::DataAppInfo);
        assert_eq!(app.state.asking_app.as_deref(), Some("com.x"), "the app asked about, by its package");
        assert!(
            app.frame(&f, &i).hits.iter().any(|h| h.action == Action::Confirm(crate::app::Confirm::DataAppRemove)),
            "the track is on the detail page once the row is tapped"
        );
        assert_eq!(
            swipe(&mut app, &f, &i, crate::app::Confirm::DataAppRemove),
            vec![Effect::DataAppRemove("com.x".into(), "/data/app/com.x-1".into())],
            "sliding it across takes the app off"
        );
    }
}
