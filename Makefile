.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1519 demo
grafico: build
	./bin/ara1519 grafico assets/grafico.svg
serve: build
	./bin/ara1519 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1519 grafico /tmp/ara1519-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1519-grafico-check.svg
	./bin/ara1519 demo > /dev/null
	./bin/ara1519 verify exemplo/evidence.json > /dev/null
clean:
	cargo clean
