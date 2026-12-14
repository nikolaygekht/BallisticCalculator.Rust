# The C samples, built with gcc against the C library of ballistic-calculator-ffi.
#
#   cargo build -p ballistic-calculator-ffi --release     (from the repository root)
#   make -C examples/c                                    (the programs go to examples/c/build/)
#   make -C examples/c run                                (builds and runs them all)
#
# LIBDIR: the folder of libballistic_calculator_ffi.so (default: $CARGO_TARGET_DIR/release or
# target/release). The programs find the library through their rpath; the sample files through
# DATA_DIR (examples/data). For the static library link $(LIBDIR)/libballistic_calculator_ffi.a
# instead, with the system libraries `cargo rustc -p ballistic-calculator-ffi --release --lib
# --crate-type staticlib -- --print native-static-libs` lists.

ROOT    := $(abspath ../..)
LIBDIR  ?= $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),$(ROOT)/target)/release
BUILD   ?= build
CC      ?= gcc
CFLAGS  ?= -std=c11 -Wall -Wextra -Wpedantic -O2
CPPFLAGS += -I$(ROOT)/crates/ballistic-calculator-ffi/include -Ithird_party/cjson \
            -DDATA_DIR='"$(ROOT)/examples/data"'
LDLIBS  := -L$(LIBDIR) -lballistic_calculator_ffi -Wl,-rpath,$(LIBDIR) -lm

SAMPLES := trajectory measurements ammunition drag_table tools reticle

all: $(addprefix $(BUILD)/,$(SAMPLES))

$(BUILD)/%: %.c $(BUILD)/common.o $(BUILD)/cJSON.o common.h | $(BUILD)
	$(CC) $(CPPFLAGS) $(CFLAGS) -Werror $< $(BUILD)/common.o $(BUILD)/cJSON.o -o $@ $(LDLIBS)

$(BUILD)/common.o: common.c common.h | $(BUILD)
	$(CC) $(CPPFLAGS) $(CFLAGS) -Werror -c $< -o $@

# third-party code: built as it is, without -Werror
$(BUILD)/cJSON.o: third_party/cjson/cJSON.c | $(BUILD)
	$(CC) $(CPPFLAGS) $(CFLAGS) -c $< -o $@

$(BUILD):
	mkdir -p $@

run: all
	@for s in $(SAMPLES); do echo "===== $$s"; $(BUILD)/$$s || exit 1; done

clean:
	rm -rf $(BUILD)

.PHONY: all run clean
