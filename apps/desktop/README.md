# tm-app-manager desktop

Native Rust GUI using `egui` and `eframe` for tm-app-manager. Replaces Tauri/React stack with pure Rust native UI.

## Architecture

The desktop app now uses a native Rust GUI built with `egui` (immediate-mode UI) and `eframe` (desktop integration), replacing the previous Tauri + React approach. All business logic resides in `tm-app-core`, shared with the CLI.

## Development Commands

```bash
cargo build       # Build the native GUI
cargo run         # Launch the native desktop app
cargo test        # Run unit tests
```

## GUI Features

- **Native Bento UI**: Clean, layered layout with topbar, collapsible sidebar, main content area, and bottom operation strip
- **Shell Layout**: Topbar with menu and search, collapsible sidebar for navigation, main content area displaying app lists, and bottom strip for build/deploy operations
- **Cross-Platform**: Designed for Windows first, with Linux/macOS support via platform abstractions
- **Immutable Releases**: Production releases stored as immutable snapshots
- **Staging Isolation**: Build artifacts isolated in `.tm-app-manager/staging`

## GUI Structure

The application features:
- **Topbar**: Application menu, search functionality, and refresh button
- **Sidebar**: Collapsible navigation with app discovery and status
- **Main Content Area**: Discovered apps list, search results, and app details
- **Bottom Operation Strip**: Build and deploy action buttons
- **Responsive Design**: Adapts to window size changes

## Integration Points

- **tm-app-core**: Provides app discovery, build, and deployment functionality
- **tm-domain**: Pure domain types and invariants
- **tm-platform**: OS abstraction layer for cross-platform support

## Security Rules

- Redact secrets from any displayed data
- Avoid automatic public exposure of internal app information
- Validate all file paths before display or action
- Use atomic file operations for all read/write operations
