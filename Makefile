.PHONY: setup dev up down logs test test-rust test-python test-web test-e2e lint format migrate seed replay-fixture reset-local generate-contracts

setup:
	@echo "Setting up local environment..."
	copy .env.example .env || cp .env.example .env
	npm install
	cd services/analytics-worker && python -m venv .venv && .venv/Scripts/pip install -e . || python3 -m venv .venv && .venv/bin/pip install -e .

dev:
	@echo "Starting development environment..."
	docker compose up postgres redis nats -d
	cargo build
	npm run dev --prefix apps/web

up:
	docker compose up --build -d

down:
	docker compose down -v

logs:
	docker compose logs -f

test: test-rust test-python test-web

test-rust:
	cargo test --workspace

test-python:
	cd services/analytics-worker && .venv/Scripts/pytest || .venv/bin/pytest

test-web:
	npm run test --prefix apps/web

test-e2e:
	npm run test:e2e --prefix apps/web

lint:
	cargo clippy --workspace -- -D warnings
	cd services/analytics-worker && .venv/Scripts/ruff check || .venv/bin/ruff check
	npm run lint --prefix apps/web

format:
	cargo fmt --all --check
	cd services/analytics-worker && .venv/Scripts/ruff format --check || .venv/bin/ruff format --check
	npm run format --prefix apps/web

migrate:
	@echo "Running database migrations..."
	# In actual implementation, we will use a sqlx runner or docker-based runner

seed:
	@echo "Seeding initial data..."

replay-fixture:
	@echo "Replaying fixture: $(FIXTURE)"

reset-local:
	docker compose down -v
	docker compose up postgres redis nats -d

generate-contracts:
	cargo run -p contracts --bin generate_schemas
