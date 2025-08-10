all: clean run

OPTS?=
BACKEND?=

ifeq (${BACKEND},1)
	OPTS += WINIT_UNIX_BACKEND=x11
endif

release:
	${OPTS} cargo build --release
	mkdir release
	cp target/release/dungeoncrawl release/dungeoncrawl
	cp -r resources release/

run:
	${OPTS} cargo run

clean:
	cargo clean
	rm -r release/