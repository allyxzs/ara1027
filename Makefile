# ARA 1027 — Soil Atlas / Atlas de Solo / Atlas de Suelo
export PATH := $(HOME)/.cargo/bin:$(PATH)
.PHONY: build test demo atlas serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara1027 demo

atlas: build
	./bin/ara1027 atlas exemplo/parcelas.json

serve: build
	./bin/ara1027 serve

grafico: build
	./bin/ara1027 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara1027 demo > /dev/null
	./bin/ara1027 atlas exemplo/parcelas.json > /dev/null
	./bin/ara1027 grafico /tmp/grafico-1027.svg
	diff assets/grafico.svg /tmp/grafico-1027.svg

clean:
	cargo clean
