.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1827 demo
serve: build
	./bin/ara1827 serve
grafico: build
	./bin/ara1827 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1827 grafico /tmp/ara1827-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1827-grafico-check.svg
	./bin/ara1827 demo > /dev/null
	./bin/ara1827 plan exemplo/ski.json > /dev/null
clean:
	cargo clean
