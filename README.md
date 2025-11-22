# VelocityMD ⚡

A blazingly fast, modern markdown editor built with Rust and egui.

![VelocityMD](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-blue?style=for-the-badge)

## ✨ Features

- **⚡ Lightning Fast**: Built with Rust for maximum performance
- **👁️ Live Preview**: See your markdown rendered in real-time
- **🎨 Dual Themes**: Switch between beautiful dark and light modes
- **📝 Rich Editing**: Toolbar with quick formatting buttons
- **💾 File Management**: Open, save, and create markdown files easily
- **🚀 Cross-Platform**: Works on Windows, macOS, and Linux

## 📦 Installation

### Prerequisites

You need to have Rust installed. If you don't have it:

**Windows:**
Download and run [rustup-init.exe](https://win.rustup.rs/)

**macOS/Linux:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Building from Source

1. Clone or download this repository
2. Navigate to the VelocityMD directory
3. Build the release version:

```bash
cargo build --release
```

4. The executable will be in `target/release/velocitymd.exe` (Windows) or `target/release/velocitymd` (macOS/Linux)

## 🚀 Usage

### Running VelocityMD

```bash
cargo run --release
```

Or run the compiled executable directly from `target/release/`.

### Keyboard Shortcuts

- **Ctrl+N**: New file
- **Ctrl+O**: Open file  
- **Ctrl+S**: Save file
- **Ctrl+Shift+S**: Save as

### Toolbar Features

- **File Operations**: New, Open, Save, Save As
- **Formatting**: Bold, Italic, Headers, Lists, Links, Images, Code
- **View Options**: Toggle preview, Switch theme

## 🎨 Screenshots

The app features:
- Split-pane layout with editor on the left and live preview on the right
- Dark mode by default with light mode option
- Clean, modern interface
- Syntax-aware markdown editing

## 🛠️ Technology Stack

- **[Rust](https://www.rust-lang.org/)** - Systems programming language
- **[egui](https://github.com/emilk/egui)** - Immediate mode GUI framework
- **[pulldown-cmark](https://github.com/raphlinus/pulldown-cmark)** - CommonMark markdown parser
- **[rfd](https://github.com/PolyMeilex/rfd)** - Native file dialogs

## 📝 Supported Markdown Features

- Headers (H1-H6)
- **Bold** and *Italic* text
- Lists (ordered and unordered)
- Links and images
- Code blocks with syntax highlighting
- Blockquotes
- Tables
- Task lists
- Strikethrough
- Footnotes

## 🔧 Development

### Project Structure

```
VelocityMD/
├── src/
│   ├── main.rs       # App entry point
│   ├── app.rs        # Main application logic
│   ├── markdown.rs   # Markdown rendering
│   └── file_ops.rs   # File operations
├── Cargo.toml        # Dependencies
└── README.md         # This file
```

### Running Tests

```bash
cargo test
```

### Debug Mode

```bash
cargo run
```

## 🤝 Contributing

Contributions are welcome! Feel free to:
- Report bugs
- Suggest features
- Submit pull requests

## 📄 License

This project is open source and available under the MIT License.

## 🙏 Acknowledgments

- Built with the amazing [egui](https://github.com/emilk/egui) framework
- Markdown parsing by [pulldown-cmark](https://github.com/raphlinus/pulldown-cmark)
- Inspired by the need for a fast, native markdown editor

---

**Made with ❤️ and Rust**
