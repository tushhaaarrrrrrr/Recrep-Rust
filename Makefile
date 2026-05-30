.PHONY: run test lint fmt db-up db-down db-reset report

run:
	cargo run

test:
	cargo test --all-features

lint:
	cargo clippy --all-targets --all-features -- -D warnings

fmt:
	cargo fmt --all

db-up:
	docker compose up -d postgres minio minio-init

db-down:
	docker compose down

db-reset:
	docker compose down -v
	docker compose up -d postgres minio minio-init

report:
	@echo "Usage: make report MONTH=YYYY-MM"
	cargo run -- payment-report --month $(MONTH)
