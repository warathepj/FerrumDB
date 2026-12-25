## Install Rust with rustup on Ubuntu

1. Install the build tools commonly needed by Rust crates:
```bash
sudo apt update
sudo apt install -y build-essential curl
```

2. Download and run the official rustup installer:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
Choose **1) Proceed with installation (default)** when prompted.

3. Load Rust into your current shell:
```bash
source "$HOME/.cargo/env"
```
Or open a new terminal.

4. Check the installation:
```bash
rustc --version
cargo --version
```

To update Rust later:
```bash
rustup update
```