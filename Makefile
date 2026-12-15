.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara627 demo

grafico: build
	./bin/ara627 grafico assets/grafico.svg

serve: build
	./bin/ara627 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara627 demo
	./bin/ara627 grafico /tmp/grafico-627.svg
	diff assets/grafico.svg /tmp/grafico-627.svg

clean:
	cargo clean
