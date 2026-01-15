# skillpkg

A TUI package manager for Claude Code skills.

## Features

- Browse and install skills from registry
- Manage installed skill packages
- Switch between versions (git commits)
- Per-project installation (installs to `.claude/skills/`)

## Installation

```bash
cargo install --git https://github.com/mofa-org/skillpkg
```

Or build from source:

```bash
git clone https://github.com/mofa-org/skillpkg
cd skillpkg
cargo build --release
```

## Usage

Run `skillpkg` in your project directory:

```bash
cd /path/to/your-project
skillpkg
```

### Keyboard Controls

**Main Menu:**
- `↑/↓` or `j/k` - Navigate
- `Enter` - Select
- `q` or `Ctrl+C` - Quit

**Browse Registry:**
- `↑/↓` - Navigate packages
- `Enter` - View package details
- `i` - Install package
- `q` - Back

**Installed Packages:**
- `↑/↓` - Navigate
- `Enter` - View details
- `u` - Update package
- `d` - Uninstall package
- `q` - Back

**Version Select:**
- `↑/↓` - Navigate commits
- `Enter` - Switch to selected version
- `q` - Back

## Package Manifest Format

Packages are defined in JSON files in the `packages/` directory:

```json
{
  "name": "package-name",
  "description": "Description of the skill package",
  "source": "https://github.com/owner/repo/tree/branch/path/to/skills",
  "auto_prefix": true
}
```

- `name`: Package identifier (used as prefix if `auto_prefix` is true)
- `description`: Human-readable description
- `source`: GitHub URL pointing to the skills directory
- `auto_prefix`: If true, installed skill directories are prefixed with the package name

## Local State

skillpkg stores installation state in `.claude/skills/.installed.json`:

```json
{
  "packages": {
    "package-name": {
      "source": "https://github.com/...",
      "commit": "abc1234...",
      "auto_prefix": true,
      "installed_at": "2025-01-16T00:00:00Z",
      "skills": ["package-name-skill1", "package-name-skill2"]
    }
  }
}
```

## License

Apache-2.0
