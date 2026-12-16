# ARA 735 — Testes de Ponta a Ponta
.PHONY: build test demo validar serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara735 demo

validar: build
	./bin/ara735 validar exemplo/jornada.json || test $$? -eq 1

serve: build
	./bin/ara735 serve

grafico: build
	./bin/ara735 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara735 grafico /tmp/grafico-735.svg
	diff assets/grafico.svg /tmp/grafico-735.svg
	./bin/ara735 demo > /dev/null

clean:
	cargo clean
