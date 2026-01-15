mod app;
mod models;
mod registry;
mod installer;
mod ui;

use std::io;
use std::time::Duration;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

use app::{App, ConfirmAction, Screen};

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
    while app.running {
        terminal.draw(|frame| ui::render(frame, app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    app.clear_messages();
                    handle_input(app, key.code).await?;
                }
            }
        }
    }
    Ok(())
}

async fn handle_input(app: &mut App, key: KeyCode) -> Result<()> {
    match &app.screen {
        Screen::MainMenu => handle_main_menu(app, key).await,
        Screen::Browse => handle_browse(app, key).await,
        Screen::Installed => handle_installed(app, key).await,
        Screen::PackageDetail(name) => handle_package_detail(app, key, name.clone()).await,
        Screen::VersionSelect(name) => handle_version_select(app, key, name.clone()).await,
        Screen::Installing(_) => Ok(()),
        Screen::Confirm(action) => handle_confirm(app, key, action.clone()).await,
    }
}

async fn handle_main_menu(app: &mut App, key: KeyCode) -> Result<()> {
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
                    app.navigate_to(Screen::Browse);
                    app.loading = true;
                    // Fetch packages in background
                    match registry::fetch_all_manifests().await {
                        Ok(packages) => {
                            app.registry_packages = packages;
                        }
                        Err(e) => {
                            app.set_error(format!("Failed to fetch packages: {}", e));
                        }
                    }
                    app.loading = false;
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

async fn handle_browse(app: &mut App, key: KeyCode) -> Result<()> {
    match key {
        KeyCode::Char('q') | KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_prev();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next(ui::browse::package_count(app));
        }
        KeyCode::Enter => {
            if let Some(pkg) = app.registry_packages.get(app.selected_index) {
                app.navigate_to(Screen::PackageDetail(pkg.name.clone()));
            }
        }
        KeyCode::Char('i') => {
            if let Some(pkg) = app.registry_packages.get(app.selected_index) {
                if !app.is_package_installed(&pkg.name) {
                    app.navigate_to(Screen::Confirm(ConfirmAction::Install(pkg.name.clone())));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

async fn handle_installed(app: &mut App, key: KeyCode) -> Result<()> {
    let packages: Vec<_> = app.local_state.packages.keys().cloned().collect();

    match key {
        KeyCode::Char('q') | KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.select_prev();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            app.select_next(ui::installed::package_count(app));
        }
        KeyCode::Enter => {
            if let Some(name) = packages.get(app.selected_index) {
                app.navigate_to(Screen::PackageDetail(name.clone()));
            }
        }
        KeyCode::Char('u') => {
            if let Some(name) = packages.get(app.selected_index) {
                app.navigate_to(Screen::Confirm(ConfirmAction::Update(name.clone())));
            }
        }
        KeyCode::Char('d') => {
            if let Some(name) = packages.get(app.selected_index) {
                app.navigate_to(Screen::Confirm(ConfirmAction::Uninstall(name.clone())));
            }
        }
        _ => {}
    }
    Ok(())
}

async fn handle_package_detail(app: &mut App, key: KeyCode, name: String) -> Result<()> {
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
            // Version select
            app.navigate_to(Screen::VersionSelect(name.clone()));
            app.loading = true;

            // Find manifest
            if let Some(manifest) = app.registry_packages.iter().find(|p| p.name == name) {
                match installer::fetch_commit_history(manifest, 20).await {
                    Ok(commits) => {
                        app.commits = commits;
                    }
                    Err(e) => {
                        app.set_error(format!("Failed to fetch commits: {}", e));
                    }
                }
            }
            app.loading = false;
        }
        _ => {}
    }
    Ok(())
}

async fn handle_version_select(app: &mut App, key: KeyCode, name: String) -> Result<()> {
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

async fn handle_confirm(app: &mut App, key: KeyCode, action: ConfirmAction) -> Result<()> {
    match key {
        KeyCode::Char('n') | KeyCode::Char('q') | KeyCode::Esc => {
            app.go_back();
        }
        KeyCode::Char('y') | KeyCode::Enter => {
            match action {
                ConfirmAction::Install(name) => {
                    do_install(app, &name, None).await?;
                }
                ConfirmAction::Uninstall(name) => {
                    do_uninstall(app, &name)?;
                }
                ConfirmAction::Update(name) => {
                    do_install(app, &name, None).await?;
                }
                ConfirmAction::SwitchVersion { package, commit } => {
                    do_install(app, &package, Some(&commit)).await?;
                }
            }
            // Go back to appropriate screen
            app.go_back();
        }
        _ => {}
    }
    Ok(())
}

async fn do_install(app: &mut App, name: &str, commit: Option<&str>) -> Result<()> {
    if let Some(manifest) = app.registry_packages.iter().find(|p| p.name == name) {
        app.screen = Screen::Installing(name.to_string());

        match installer::install_package(manifest, commit).await {
            Ok(installed) => {
                app.local_state.packages.insert(name.to_string(), installed);
                installer::save_local_state(&app.local_state)?;
                app.set_status(format!("Successfully installed {}", name));
            }
            Err(e) => {
                app.set_error(format!("Failed to install: {}", e));
            }
        }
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
