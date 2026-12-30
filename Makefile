gui:
	cargo run -p organizer-gui

cli:
	cargo run -p organizer-cli

core:
	cargo run -p organizer-core

test-core:
	cargo test -p organizer-core --lib -- --nocapture