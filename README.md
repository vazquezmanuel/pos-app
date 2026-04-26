# Grocery Store POS

A secure and lightweight desktop application designed to manage sales, inventory, and customers for local grocery stores.

## Overview

This project aims to provide a reliable Point of Sale (POS) solution for small retail businesses, focusing on data integrity and ease of use.

## Tech Stack

- **Frontend**: Vue 3 + TypeScript + Vite
- **Backend**: Rust + Tauri 2
- **Package Manager**: pnpm

## Prerequisites

- Node.js (v18+)
- pnpm
- Rust (latest stable)
- System dependencies for Tauri:
  - **Linux**: webkit2gtk, libayatana-appindicator3
  - **macOS**: Xcode Command Line Tools
  - **Windows**: WebView2

See [Tauri Prerequisites](https://tauri.app/start/prerequisites/) for detailed instructions.

### Security Features

This application uses **encrypted SQLite** (SQLCipher) with a multi-layer security approach:

**Database Encryption:**
- SQLite database encrypted with SQLCipher using AES-256
- Random 256-bit encryption key generated on first run

**Key Storage Security:**
- Encryption key stored in encrypted file (`.key.enc`)
- File encrypted using AES-256-GCM
- Encryption key derived from machine hardware UID
- File permissions set to 0600 (owner read/write only)

**Security Benefits:**
- ✅ Database cannot be read without the encryption key
- ✅ Key file cannot be decrypted on a different machine
- ✅ No plaintext secrets stored on disk
- ✅ Hardware-bound security without external dependencies
- ✅ Works reliably on all platforms (Linux, macOS, Windows)

**Note:** The encryption key is bound to the machine's hardware ID. If you move the database to a different computer, you'll need to also copy the `.key.enc` file, but it will only decrypt on the original machine.

## Getting Started

### Install Dependencies

```bash
pnpm install
```

### Development

```bash
pnpm tauri dev
```

### Build

```bash
pnpm tauri build
```

## Project Structure

```
grocery-store-pos/
├── src/              # Vue frontend source
├── src-tauri/        # Rust backend source
├── public/           # Static assets
└── dist/             # Production build output
```

## Version History

### v0.1.0 - Encrypted Database Foundation
- Tauri 2 + Vue 3 + TypeScript setup
- SQLCipher encrypted database integration
- AES-256-GCM encrypted key storage
- Hardware-bound encryption using machine UID
- Secure database initialization and persistence
- Cross-platform support (Linux, macOS, Windows)
