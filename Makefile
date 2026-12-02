.PHONY: build serve clean

build:
	wasm-pack build --target web --out-dir web/pkg

serve: build
	python3 -m http.server -d web 8080

clean:
	rm -rf target web/pkg
