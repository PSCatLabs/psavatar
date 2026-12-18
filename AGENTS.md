# Working on PSAvatar

Read INIT.md and docs/milestones.md. Keep the illustration library runnable directly under PSCat. Keep endpoint text, event names and arbitrary paths out of PostScript. Preserve the default local route, explicit capture, generation checks and stop semantics.

Use the repo-root commands in README.md. Run cargo fmt --check, cargo clippy --locked --release --all-targets -- -D warnings, cargo test --locked --release and bash scripts/check-gallery.sh. Render and inspect affected gallery outputs before accepting new goldens. Use skills/ for model, style, timing and visual workflows.

Keep builds and model downloads in target/. Publish only deliberately scripted synthetic examples. Do not check in real microphone input, credentials, private prompts or provider logs. A successful muted fixture leaves live microphone and listening gates open.
