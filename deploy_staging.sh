# Supervisor must run target/release/gamebot from the checkout (it used to run the Python package).
cat << 'EOF2' | ssh pw
cd python/game_bot2_staging
git pull
cargo build --release
supervisorctl restart game_bot2_staging
EOF2
