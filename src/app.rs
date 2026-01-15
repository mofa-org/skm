use crate::models::{LocalState, PackageManifest, CommitInfo};

/// Application screens
#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    MainMenu,
    Browse,
    Installed,
    PackageDetail(String),
    VersionSelect(String),
    Installing(String),
    Confirm(ConfirmAction),
}

/// Confirmation actions
#[derive(Debug, Clone, PartialEq)]
pub enum ConfirmAction {
    Install(String),
    Uninstall(String),
    Update(String),
    SwitchVersion { package: String, commit: String },
}

/// Application state
pub struct App {
    pub screen: Screen,
    pub screen_stack: Vec<Screen>,
    pub running: bool,

    // Data
    pub local_state: LocalState,
    pub registry_packages: Vec<PackageManifest>,
    pub commits: Vec<CommitInfo>,

    // UI state
    pub selected_index: usize,
    pub search_query: String,
    pub loading: bool,
    pub status_message: Option<String>,
    pub error_message: Option<String>,
}

impl App {
    pub fn new() -> Self {
        let local_state = crate::installer::load_local_state().unwrap_or_default();

        Self {
            screen: Screen::MainMenu,
            screen_stack: Vec::new(),
            running: true,

            local_state,
            registry_packages: Vec::new(),
            commits: Vec::new(),

            selected_index: 0,
            search_query: String::new(),
            loading: false,
            status_message: None,
            error_message: None,
        }
    }

    pub fn navigate_to(&mut self, screen: Screen) {
        self.screen_stack.push(self.screen.clone());
        self.screen = screen;
        self.selected_index = 0;
    }

    pub fn go_back(&mut self) {
        if let Some(prev_screen) = self.screen_stack.pop() {
            self.screen = prev_screen;
            self.selected_index = 0;
        }
    }

    pub fn select_next(&mut self, max: usize) {
        if max > 0 && self.selected_index < max - 1 {
            self.selected_index += 1;
        }
    }

    pub fn select_prev(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn is_package_installed(&self, name: &str) -> bool {
        self.local_state.packages.contains_key(name)
    }

    pub fn get_installed_commit(&self, name: &str) -> Option<&str> {
        self.local_state
            .packages
            .get(name)
            .map(|p| p.commit.as_str())
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some(msg.into());
    }

    pub fn set_error(&mut self, msg: impl Into<String>) {
        self.error_message = Some(msg.into());
    }

    pub fn clear_messages(&mut self) {
        self.status_message = None;
        self.error_message = None;
    }
}
