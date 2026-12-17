.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1399 demo
serve: build
	./bin/ara1399 serve
grafico: build
	./bin/ara1399 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	out="$${TMPDIR:-/tmp}/ara1399-grafico-check.svg"; ./bin/ara1399 grafico "$$out"; diff assets/grafico.svg "$$out"
	./bin/ara1399 demo > /dev/null
	./bin/ara1399 search exemplo/busca.json > /dev/null
clean:
	cargo clean
