use crate::models::{CommitInfo, InstalledPackage, LocalState, PackageManifest};

/// Spinner frames for loading animation
const SPINNER_FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// Loading state
#[derive(Debug, Clone)]
pub struct LoadingState {
    pub message: String,
    pub progress: f64,        // 0.0 - 1.0
    pub spinner_frame: usize,
    pub stage: LoadingStage,
}

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum LoadingStage {
    Connecting,
    Fetching,
    Cloning,
    Installing,
    Done,
}

impl LoadingState {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            progress: 0.0,
            spinner_frame: 0,
            stage: LoadingStage::Connecting,
        }
    }

    pub fn spinner(&self) -> &'static str {
        SPINNER_FRAMES[self.spinner_frame % SPINNER_FRAMES.len()]
    }

    pub fn tick(&mut self) {
        self.spinner_frame = (self.spinner_frame + 1) % SPINNER_FRAMES.len();
        // Fake progress - slow down as it approaches 90%
        if self.progress < 0.9 {
            self.progress += (0.9 - self.progress) * 0.05;
        }
    }

    pub fn set_stage(&mut self, stage: LoadingStage, message: impl Into<String>) {
        self.stage = stage;
        self.message = message.into();
        // Bump progress on stage change
        match self.stage {
            LoadingStage::Connecting => self.progress = 0.1,
            LoadingStage::Fetching => self.progress = 0.3,
            LoadingStage::Cloning => self.progress = 0.5,
            LoadingStage::Installing => self.progress = 0.7,
            LoadingStage::Done => self.progress = 1.0,
        }
    }

    pub fn complete(&mut self) {
        self.progress = 1.0;
        self.stage = LoadingStage::Done;
    }
}

/// Search scope for list screens
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchScope {
    Browse,
    Installed,
}

/// Application screens
#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    MainMenu,
    Browse,
    Installed,
    PackageDetail(String),
    VersionSelect(String),
    Loading,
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
    pub loading_state: Option<LoadingState>,
    pub status_message: Option<String>,
    pub error_message: Option<String>,
    pub browse_query: String,
    pub installed_query: String,
    pub search_scope: Option<SearchScope>,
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
            loading_state: None,
            status_message: None,
            error_message: None,
            browse_query: String::new(),
            installed_query: String::new(),
            search_scope: None,
        }
    }

    pub fn start_loading(&mut self, message: impl Into<String>) {
        self.loading_state = Some(LoadingState::new(message));
        self.screen_stack.push(self.screen.clone());
        self.screen = Screen::Loading;
    }

    pub fn update_loading(&mut self, stage: LoadingStage, message: impl Into<String>) {
        if let Some(ref mut state) = self.loading_state {
            state.set_stage(stage, message);
        }
    }

    pub fn tick_loading(&mut self) {
        if let Some(ref mut state) = self.loading_state {
            state.tick();
        }
    }

    pub fn stop_loading(&mut self) {
        if let Some(ref mut state) = self.loading_state {
            state.complete();
        }
        self.loading_state = None;
    }

    pub fn is_loading(&self) -> bool {
        self.loading_state.is_some()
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

    pub fn clamp_selection(&mut self, max: usize) {
        if max == 0 {
            self.selected_index = 0;
        } else if self.selected_index >= max {
            self.selected_index = max - 1;
        }
    }

    pub fn start_search(&mut self, scope: SearchScope) {
        self.search_scope = Some(scope);
    }

    pub fn stop_search(&mut self) {
        self.search_scope = None;
    }

    pub fn is_search_active(&self, scope: SearchScope) -> bool {
        self.search_scope == Some(scope)
    }

    pub fn search_query(&self, scope: SearchScope) -> &str {
        match scope {
            SearchScope::Browse => &self.browse_query,
            SearchScope::Installed => &self.installed_query,
        }
    }

    pub fn search_query_mut(&mut self, scope: SearchScope) -> &mut String {
        match scope {
            SearchScope::Browse => &mut self.browse_query,
            SearchScope::Installed => &mut self.installed_query,
        }
    }

    pub fn filtered_registry_packages(&self) -> Vec<&PackageManifest> {
        let query = self.browse_query.trim();
        if query.is_empty() {
            return self.registry_packages.iter().collect();
        }
        let query_lower = query.to_lowercase();
        self.registry_packages
            .iter()
            .filter(|pkg| {
                pkg.name.to_lowercase().contains(&query_lower)
                    || pkg.description.to_lowercase().contains(&query_lower)
            })
            .collect()
    }

    pub fn filtered_installed_packages(&self) -> Vec<(&String, &InstalledPackage)> {
        let query = self.installed_query.trim();
        if query.is_empty() {
            return self.local_state.packages.iter().collect();
        }
        let query_lower = query.to_lowercase();
        self.local_state
            .packages
            .iter()
            .filter(|(name, _info)| name.to_lowercase().contains(&query_lower))
            .collect()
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
