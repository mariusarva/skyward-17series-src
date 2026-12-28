//! The modules the phone's own system loads, and switching them on or off.

use super::*;

/// A module the phone's own system has: what its `module.prop` says of it,
/// whether it is switched on, and whether it is to go at the next start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleRow {
    /// The folder it sits in, which is what the runtime acts on.
    pub id: String,
    pub name: String,
    /// Its version and its author, as one line under the name.
    pub note: String,
    /// What it says it does.
    pub about: String,
    /// Its `disable` file is not there.
    pub enabled: bool,
    /// Its `remove` file is there: it goes at the next start.
    pub removing: bool,
}

impl App {
    /// What the page shows: the modules read, each with its switch.
    pub fn modules(&self) -> Option<&Result<Vec<ModuleRow>, String>> {
        self.state.modules.as_ref()
    }

    /// The modules read for the page, or why they could not be.
    pub fn set_modules(&mut self, rows: Result<Vec<ModuleRow>, String>) {
        if self.state.modules.as_ref() != Some(&rows) {
            self.state.modules = Some(rows);
            self.refresh();
        }
    }

    /// The module the details page shows, by its place in the list read.
    pub fn module(&self) -> Option<&ModuleRow> {
        let at = self.state.module?;
        self.state.modules.as_ref().and_then(|rows| rows.as_ref().ok()).and_then(|rows| rows.get(at))
    }

    /// Open what can be done with the module at `at`.
    pub(super) fn open_module(&mut self, at: usize) {
        self.state.module = Some(at);
        self.open(Screen::ModuleInfo);
    }
}

#[cfg(test)]
mod tests {
    use crate::app::testing::*;
    use crate::app::{Action, App, Effect, Screen};

    fn row(id: &str, name: &str, enabled: bool) -> crate::app::ModuleRow {
        crate::app::ModuleRow {
            id: id.into(),
            name: name.into(),
            note: "v1.0 · someone".into(),
            about: "what it does".into(),
            enabled,
            removing: false,
        }
    }

    #[test]
    fn the_page_lists_what_was_read_and_switching_one_asks_for_the_other_state() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Modules, W, H, PPD);
        app.state.modules = Some(Ok(vec![row("a", "Module A", true), row("b", "Module B", false)]));
        app.refresh();
        assert!(tap(&mut app, &f, &i, Action::ModuleOpen(0)).is_empty());
        assert_eq!(app.screen(), Screen::ModuleInfo);
        assert_eq!(tap(&mut app, &f, &i, Action::ModuleToggle(0)), vec![Effect::ModuleSwitch("a".into(), false)]);
        assert_eq!(tap(&mut app, &f, &i, Action::ModuleRemove(0)), vec![Effect::ModuleRemove("a".into(), true)]);
    }

    #[test]
    fn a_page_not_read_yet_says_so_and_switches_nothing() {
        let (f, i) = (fonts(), info());
        let mut app = App::new(Screen::Modules, W, H, PPD);
        app.state.modules = None;
        app.refresh();
        let hits = app.frame(&f, &i).hits.clone();
        assert!(hits.iter().all(|h| !matches!(h.action, Action::ModuleOpen(_))), "nothing to open");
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
