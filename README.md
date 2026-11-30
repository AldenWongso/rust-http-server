# Rust HTTP Server

## Overview

A lightweight HTTP server being developed from scratch
using Rust.

This project aims to explore the fundamentals of Rust,
network programming, TCP sockets, HTTP protocols, and
systems programming without relying on external HTTP
frameworks.

The project is currently in its early development stage.

## Prerequisites

Before getting started, ensure you have the following installed:

- Rust
- Cargo (Rust's package manager and build tool)
- Git

## Installation

### 1. Install Rust

For Linux, macOS, or WSL, run:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

For Windows, follow the installation instructions at:

https://www.rust-lang.org/tools/install

Verify the installation:

```bash
rustc --version
cargo --version
```

### 2. Clone the Repository

```bash
git clone https://github.com/AldenWongso/rust-http-server.git
cd rust-http-server
```

## Running the Project

To build the project:

```bash
cargo build
```

To compile and run the project:

```bash
cargo run
```