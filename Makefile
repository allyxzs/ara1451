.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build 
	./bin/ara1451 demo
grafico: build 
	./bin/ara1451 grafico assets/grafico.svg
serve: build 
	./bin/ara1451 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1451 grafico /tmp/ara1451-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1451-grafico-check.svg
	./bin/ara1451 demo > /dev/null
	./bin/ara1451 track exemplo/luas.json > /dev/null
clean:
	rm -rf target __pycache__ node_modules bin/.ara1451-bin
	find . -name __pycache__ -type d -prune -exec rm -rf {} + 2>/dev/null || true
