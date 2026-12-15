# ARA 623 — Regras Se-Então
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara623 demo

grafico: build
	./bin/ara623 grafico assets/grafico.svg

serve: build
	./bin/ara623 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara623 demo
	./bin/ara623 grafico /tmp/grafico-623.svg
	diff assets/grafico.svg /tmp/grafico-623.svg

clean:
	cargo clean
