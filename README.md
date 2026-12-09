<div align="center">

# Kation

A lightweight Unicode and emoji picker.

![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust)
![GTK4](https://img.shields.io/badge/GTK4-7FE719?style=flat-square&logo=gtk&logoColor=black)
![Arch Linux](https://img.shields.io/badge/Arch_Linux-1793D1?style=flat-square&logo=archlinux&logoColor=white)
    <div>
![Status](https://img.shields.io/badge/Status-In_Development-986868?style=flat-square)
    </div>
</div>

---

## Overview

Kation is a Unicode and emoji picker written in Rust using GTK4,
primarily designed for Wayland-based Linux desktops.

The project focuses on providing a simple interface for browsing,
searching, and copying Unicode characters, emojis, kaomoji,
and custom symbol combinations.

Kation is also a personal project for exploring Rust and native
Linux application development.

> [!NOTE]
> It's currently in development and is not yet ready for use.

## Features

- Native GTK4 interface
- Unicode character library
- Live search by name, symbol, tag, and code point
- Category-based browsing and filtering
- Custom JSON symbol packs
- Multi-character symbol support
- CSS-based customization

## Symbol Packs

Kation supports custom symbol packs through JSON files,
letting the character library to be extended without
modifying the application's source code.

Packs can contain individual characters, decorative symbols,
kaomoji, or themed combinations.

| Category | Examples |
| :--- | :--- |
| Decorative | ✦ ✧ ꕤ ❀ |
| Cute | ୨୧ 𐙚 ♡ |
| Kaomoji | (˶ᵔ ᵕ ᵔ˶) |
| Mathematical | ∞ ∑ π √ |
| Arrows | → ↳ ⇌ ↗ |

<details>
<summary>Example symbol pack</summary>

```json
{
    "name": "Cute Symbols",
    "author": "potassium",
    "version": "1.0.0",
    "description": "A collection of decorative symbols",
    "entries": [
        {
            "text": "୨୧",
            "name": "Ribbon",
            "category": "Cute",
            "tags": ["bow", "ribbon", "decorative"]
        }
    ]
}
```

</details>

Community-created packs and automatic pack discovery
are planned for future versions.

## Roadmap

### Core

- [x] Unicode character generation
- [x] Dynamic character grid
- [x] Live search
- [x] JSON pack support
- [x] Category filtering
- [ ] Finalize clipboard integration
- [ ] Unicode categorization
- [ ] Full emoji sequence support

### Interface

- [ ] UI improvements
- [ ] Clipboard feedback
- [ ] Keyboard navigation
- [ ] Favourites
- [ ] Recently used characters
- [ ] Custom themes

### Integration

- [ ] Automatic pack discovery
- [ ] Community symbol packs
- [ ] Persistent configuration
- [ ] Hyprland integration
- [ ] AUR package

## Dependencies

| Library | Purpose |
| :--- | :--- |
| [gtk4-rs](https://gtk-rs.org/) | Graphical interface |
| [unicode_names2](https://crates.io/crates/unicode_names2) | Unicode character names |
| [Serde](https://serde.rs/) | Data serialization |
| [serde_json](https://crates.io/crates/serde_json) | JSON pack parsing |

## Contributing

Suggestions, bug reports, and contributions are welcome.
The project is still in its early stages, and its structure
and functionality may change as I work on it.
