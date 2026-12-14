
# Power Menu

A lightweight, custom Windows power menu built with **Rust** and **egui**.

Power Menu provides a clean, minimal interface for accessing essential Windows power options, featuring a custom purple-themed UI, smooth animations, and interactive icons.

## Features

- **Sleep** — Put Windows into sleep mode.
- **Restart** — Restart the system.
- **Shutdown** — Shut down Windows.
- **Hibernate** — Hibernate the system with confirmation.
- **Lock** — Lock the current Windows session.
- **Sign Out** — Sign out of the current user with confirmation.

## UI & Design

- Minimal floating interface.
- Transparent background.
- Custom PNG icons.
- Purple accent theme (`#8B5CF6`).
- Smooth hover and click animations.
- Interactive tooltips.
- Confirmation dialogs.
- Error handling.

## Built With

- Rust
- egui
- eframe

## Requirements

- Windows 10 / Windows 11
- Rust toolchain (for building from source)

## Build & Run

Clone the repository:

```bash
git clone https://github.com/RishabhMahatha7/Power-Menu.git
cd Power-Menu
```

Run the application:

```bash
cargo run --release
```

Build an optimized executable:

```bash
cargo build --release
```

The executable will be generated in:

`target/release/`

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.
