# Arke v0.14.1 — GPU-Rendered Rust File Explorer That Never Freezes

<img width="1800" height="1080" alt="images1" src="https://github.com/user-attachments/assets/44606a96-ca98-462e-8e45-a4990f634a29" />

**Arke** (`koimsurai/arke`, stable **v0.14.1**) is an ultra-responsive, GPU-rendered native file explorer written in **Rust** for Windows 10/11 (with Linux beta support), packaged as a single compact binary that stays responsive on slow network shares and huge folders.

<img width="880" height="560" alt="images3" src="https://github.com/user-attachments/assets/674a5da3-5464-49c0-aeef-e0d2148899f0" />

## GPU-Rendered Dual-Pane Navigation and Quick Look

Instead of blocking the UI thread on legacy shell extensions, Arke separates asynchronous Rust directory enumeration from its GPU-accelerated rendering loop for consistent 60+ FPS scrolling.

- **True Split View**: Browse two directories side by side with independent view modes (details list + photo grid) and instant drag/copy operations.
- **Built-In Quick Look**: Press `Space` on Markdown, images, JSON, or text files to inspect formatted previews without launching external apps.
- **Visual Layout Editor**: Rearrange sidebars, toolbars, preview panes, and status elements directly inside the app.
- **Shelf & Custom Themes**: Park files temporarily in the Shelf across folder jumps and customize dark/light palettes or background wallpapers.
<img width="880" height="560" alt="images4" src="https://github.com/user-attachments/assets/d0ff7793-6e10-4637-8993-85dc3e55eb1c" />

## Rust Directory Snapshot Cache and Quick Look Engine

The included Rust crate (`files/src/`) demonstrates zero-dependency directory snapshot indexing, extension-based Quick Look classification, and dual-pane state modeling aligned with Arke's native Rust architecture.
<img width="880" height="560" alt="images5" src="https://github.com/user-attachments/assets/9758ccb6-d9ff-4a26-a8e2-2b4c18cd77f2" />

### Build with Cargo

```bash
cargo build --release
./target/release/arke-index-probe "C:/Users/Public"
```

### Feature Highlights

| Capability | Behavior in Arke v0.14.1 |
| :--- | :--- |
| Language & Runtime | Native **Rust** + GPU-rendered UI (zero WebView/Electron bloat) |
| Packaging | Single lightweight native binary |
| Supported OS | Windows 10, Windows 11, Linux (beta) |
| License | AGPL-3.0 (`koimsurai/arke`) |

<img width="880" height="560" alt="images2" src="https://github.com/user-attachments/assets/dbe2496a-d352-49bb-b5be-5620732c958a" />
