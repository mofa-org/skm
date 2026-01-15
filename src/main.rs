mod app;
mod models;
mod registry;
mod installer;
mod ui;

use std::io;
use std::time::Duration;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

use app::{App, ConfirmAction, LoadingStage, Screen, SearchScope};

/// Async task result
enum TaskResult {
    FetchedPackages(Vec<models::PackageManifest>),
    FetchedCommits(Vec<models::CommitInfo>),
    Installed(String, models::InstalledPackage),
    Error(String),
}

#[tokio::main]
async fn main() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run
    let mut app = App::new();
    let result = run_app(&mut terminal, &mut app).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = result {
        eprintln!("Error: {}", err);
    }

    Ok(())
}

async fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()> {
    // Channel for async task results
    let (tx, mut rx) = tokio::sync::mpsc::channel::<TaskResult>(10);

    while app.running {
        terminal.draw(|frame| ui::render(frame, app))?;

        // Check for task results (non-blocking)
        while let Ok(result) = rx.try_recv() {
            handle_task_result(app, result);
        }

        // Poll for events with shorter timeout when loading (for animation)
        let timeout = if app.is_loading() {
            Duration::from_millis(50)
        } else {
            Duration::from_millis(100)
        };

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    // Handle Ctrl+C globally
                    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                        app.running = false;
                        continue;
                    }

                    // Don't handle input during loading (except quit)
                    if app.is_loading() {
                        if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
                            app.stop_loading();
                            app.go_back();
                        }
                    } else {
                        app.clear_messages();
                        handle_input(app, key.code, tx.clone()).await?;
                    }
                }
            }
        } else if app.is_loading() {
            // No event - tick the loading animation
            app.tick_loading();
        }
    }
    Ok(())
}

fn handle_task_result(app: &mut App, result: TaskResult) {
    match result {
        TaskResult::FetchedPackages(packages) => {
            app.registry_packages = packages;
            app.stop_loading();
            app.screen = Screen::Browse;
        }
        TaskResult::FetchedCommits(commits) => {
            app.commits = commits;
            app.stop_loading();
            // Navigate to version select after loading
            if let Some(name) = app.screen_stack.last().and_then(|s| {
                if let Screen::PackageDetail(n) = s { Some(n.clone()) } else { None }
            }) {
                app.screen = Screen::VersionSelect(name);
            }
        }
        TaskResult::Installed(name, installed) => {
            app.local_state.packages.insert(name.clone(), installed);
            let _ = installer::save_local_state(&app.local_state);
            app.stop_loading();
            app.go_back(); // Return from Loading to Confirm
            app.go_back(); // Return from Confirm to Browse
            app.set_status(format!("Successfully installed {}", name));
        }
        TaskResult::Error(msg) => {
            app.stop_loading();
            app.go_back(); // Return from Loading to Confirm
            app.go_back(); // Return from Confirm to Browse
            app.set_error(msg);
        }
    }
}

async fn handle_input(
    app: &mut App,
    key: KeyCode,
    tx: tokio::sync::mpsc::Sender<TaskResult>,
) -> Result<()> {
    match &app.screen {
        Screen::MainMenu => handle_main_menu(app, key, tx).await,
        Screen::Browse => handle_browse(app, key, tx).await,
        Screen::Installed => handle_installed(app, key, tx).await,
        Screen::PackageDetail(name) => handle_package_detail(app, key, name.clone(), tx).await,
        Screen::VersionSelect(name) => handle_version_select(app, key, name.clone(), tx).await,
        Screen::Loading => Ok(()),
        Screen::Confirm(action) => handle_confirm(app, key, action.clone(), tx).await,
    }
}

async fn handle_main_menu(
    app: &mut App,
    key: KeyCode,
    tx: tokio::sync::mpsc::Sender<TaskResult>,
) -> Result<()> {
    match key {
        KeyCode::Char('q') | KeyCode::Esc => {
            app.running = false;
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_prev();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next(ui::main_menu::menu_item_count());
        }
        KeyCode::Enter => {
            match app.selected_index {
                0 => {
                    // Browse Registry
                    app.start_loading("Connecting to registry...");

                    tokio::spawn(async move {
                        match registry::fetch_all_manifests().await {
                            Ok(packages) => {
                                let _ = tx.send(TaskResult::FetchedPackages(packages)).await;
                            }
                            Err(e) => {
                                let _ = tx.send(TaskResult::Error(format!("Failed to fetch packages: {}", e))).await;
                            }
                        }
                    });
                }
                1 => {
                    // Installed
                    app.navigate_to(Screen::Installed);
                }
                2 => {
                    // Quit
                    app.running = false;
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(())
}

async fn handle_browse(
    app: &mut App,
    key: KeyCode,
    _tx: tokio::sync::mpsc::Sender<TaskResult>,
) -> Result<()> {
    if app.is_search_active(SearchScope::Browse) {
        handle_search_input(app, key, SearchScope::Browse);
        return Ok(());
    }

    match key {
        KeyCode::Char('q') | KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Char('/') => {
            app.start_search(SearchScope::Browse);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_prev();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next(ui::browse::package_count(app));
        }
        KeyCode::Enter => {
            let selected_name = app
                .filtered_registry_packages()
                .get(app.selected_index)
                .map(|pkg| (*pkg).name.clone());
            if let Some(name) = selected_name {
                app.navigate_to(Screen::PackageDetail(name));
            }
        }
        KeyCode::Char('i') => {
            let selected_name = app
                .filtered_registry_packages()
                .get(app.selected_index)
                .map(|pkg| (*pkg).name.clone());
            if let Some(name) = selected_name {
                if !app.is_package_installed(&name) {
                    app.navigate_to(Screen::Confirm(ConfirmAction::Install(name)));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

async fn handle_installed(
    app: &mut App,
    key: KeyCode,
    _tx: tokio::sync::mpsc::Sender<TaskResult>,
) -> Result<()> {
    if app.is_search_active(SearchScope::Installed) {
        handle_search_input(app, key, SearchScope::Installed);
        return Ok(());
    }

    match key {
        KeyCode::Char('q') | KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Char('/') => {
            app.start_search(SearchScope::Installed);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_prev();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next(ui::installed::package_count(app));
        }
        KeyCode::Enter => {
            let selected_name = app
                .filtered_installed_packages()
                .get(app.selected_index)
                .map(|(name, _info)| (*name).clone());
            if let Some(name) = selected_name {
                app.navigate_to(Screen::PackageDetail(name));
            }
        }
        KeyCode::Char('u') => {
            let selected_name = app
                .filtered_installed_packages()
                .get(app.selected_index)
                .map(|(name, _info)| (*name).clone());
            if let Some(name) = selected_name {
                app.navigate_to(Screen::Confirm(ConfirmAction::Update(name)));
            }
        }
        KeyCode::Char('d') => {
            let selected_name = app
                .filtered_installed_packages()
                .get(app.selected_index)
                .map(|(name, _info)| (*name).clone());
            if let Some(name) = selected_name {
                app.navigate_to(Screen::Confirm(ConfirmAction::Uninstall(name)));
            }
        }
        _ => {}
    }
    Ok(())
}

async fn handle_package_detail(
    app: &mut App,
    key: KeyCode,
    name: String,
    tx: tokio::sync::mpsc::Sender<TaskResult>,
) -> Result<()> {
    match key {
        KeyCode::Char('q') | KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Char('i') => {
            if !app.is_package_installed(&name) {
                app.navigate_to(Screen::Confirm(ConfirmAction::Install(name)));
            }
        }
        KeyCode::Char('v') => {
            // Version select - fetch commits
            if let Some(manifest) = app.registry_packages.iter().find(|p| p.name == name).cloned() {
                app.start_loading("Fetching version history...");

                tokio::spawn(async move {
                    match installer::fetch_commit_history(&manifest, 20).await {
                        Ok(commits) => {
                            let _ = tx.send(TaskResult::FetchedCommits(commits)).await;
                        }
                        Err(e) => {
                            let _ = tx.send(TaskResult::Error(format!("Failed to fetch commits: {}", e))).await;
                        }
                    }
                });
            }
        }
        _ => {}
    }
    Ok(())
}

async fn handle_version_select(
    app: &mut App,
    key: KeyCode,
    name: String,
    _tx: tokio::sync::mpsc::Sender<TaskResult>,
) -> Result<()> {
    match key {
        KeyCode::Char('q') | KeyCode::Esc => {
            app.commits.clear();
            app.go_back();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_prev();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next(ui::version_select::commit_count(app));
        }
        KeyCode::Enter => {
            if let Some(commit) = app.commits.get(app.selected_index) {
                app.navigate_to(Screen::Confirm(ConfirmAction::SwitchVersion {
                    package: name,
                    commit: commit.hash.clone(),
                }));
            }
        }
        _ => {}
    }
    Ok(())
}

async fn handle_confirm(
    app: &mut App,
    key: KeyCode,
    action: ConfirmAction,
    tx: tokio::sync::mpsc::Sender<TaskResult>,
) -> Result<()> {
    match key {
        KeyCode::Char('n') | KeyCode::Char('q') | KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Char('y') | KeyCode::Enter => {
            match action {
                ConfirmAction::Install(name) => {
                    do_install(app, &name, None, tx).await?;
                }
                ConfirmAction::Uninstall(name) => {
                    do_uninstall(app, &name)?;
                    app.go_back();
                }
                ConfirmAction::Update(name) => {
                    do_install(app, &name, None, tx).await?;
                }
                ConfirmAction::SwitchVersion { package, commit } => {
                    do_install(app, &package, Some(&commit), tx).await?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn handle_search_input(app: &mut App, key: KeyCode, scope: SearchScope) {
    match key {
        KeyCode::Esc => {
            app.search_query_mut(scope).clear();
            app.stop_search();
            app.selected_index = 0;
        }
        KeyCode::Enter => {
            app.stop_search();
            let max = match scope {
                SearchScope::Browse => ui::browse::package_count(app),
                SearchScope::Installed => ui::installed::package_count(app),
            };
            app.clamp_selection(max);
        }
        KeyCode::Backspace => {
            app.search_query_mut(scope).pop();
            app.selected_index = 0;
        }
        KeyCode::Char(c) => {
            app.search_query_mut(scope).push(c);
            app.selected_index = 0;
        }
        _ => {}
    }
}

async fn do_install(
    app: &mut App,
    name: &str,
    commit: Option<&str>,
    tx: tokio::sync::mpsc::Sender<TaskResult>,
) -> Result<()> {
    if let Some(manifest) = app.registry_packages.iter().find(|p| p.name == name).cloned() {
        app.start_loading(format!("Installing {}...", name));
        app.update_loading(LoadingStage::Cloning, format!("Cloning {}...", name));

        let name = name.to_string();
        let commit = commit.map(|s| s.to_string());

        tokio::spawn(async move {
            match installer::install_package(&manifest, commit.as_deref()).await {
                Ok(installed) => {
                    let _ = tx.send(TaskResult::Installed(name, installed)).await;
                }
                Err(e) => {
                    let _ = tx.send(TaskResult::Error(format!("Failed to install: {}", e))).await;
                }
            }
        });
    }
    Ok(())
}

fn do_uninstall(app: &mut App, name: &str) -> Result<()> {
    installer::uninstall_package(name, &app.local_state)?;
    app.local_state.packages.remove(name);
    installer::save_local_state(&app.local_state)?;
    app.set_status(format!("Successfully uninstalled {}", name));
    Ok(())
}
