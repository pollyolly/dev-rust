### Rust File
Optimized Compilation
```
$rustc -O test.rs
```
Debug
```
$rustc test.rs
```
Run Debug/Compiled file
```
./test
```
### Cargo
Create project
```
$cargo new project_name
```
Install a library crate
```
$cargo add crate_name@1.0.0
```
### Cargo Build Release
```
$cd rust_crud/

$cargo build --release

$cd rust_crud/project/target/release/

$./rust_crud 
```
### Hot Reload
```
$cargo install cargo-watch
```
To run
```
$cargo watch -x run
```
### Troubleshoot
error: failed to download `base64ct v1.8.0`
```
#Cargo.toml
cargo-features = ["edition2024"]
[package]"
edition = "2024"
```
```
$cargo clean
$cargo update --aggressive

$rustup update
```
