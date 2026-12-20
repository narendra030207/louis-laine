cargo fmt
cargo check
cargo clippy
dx bundle --release --platform web
git add .
git commit -m "UI updated"
git push --force
git status -s
