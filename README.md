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

### v0.1.0 - Initial Setup
- Tauri 2 initialization
- Clean boilerplate with Vue 3 + TypeScript
- Basic project structure
