all: clean run

OPTS?=
BACKEND?=

ifeq (${BACKEND},1)
	OPTS += WINIT_UNIX_BACKEND=x11
endif

run:
	${OPTS} cargo run

clean:
	cargo clean