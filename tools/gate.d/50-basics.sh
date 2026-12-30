# Gate step: the small rules of the repository, the parts list and the pkg-config file of the C library.
step "Basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Basics: parts list and pkg-config file of the C library"
cargo build --offline --locked $J --release -p ricemath-plates-shells-capi
basics_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-plates-shells-capi "$basics_dir/capi.cdx.json"
test -s "$basics_dir/capi.cdx.json"
mkdir -p "$basics_dir/pkg/include" "$basics_dir/pkg/lib"
cp capi/include/*.h "$basics_dir/pkg/include/"
cp target/release/libricemath_plates_shells_capi.so "$basics_dir/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_dir/pkg" ricemath_plates_shells_capi
PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig" pkg-config --exists ricemath_plates_shells_capi
basics_flags=$(PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_plates_shells_capi)
# shellcheck disable=SC2086
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $basics_flags -Wl,-rpath,"$basics_dir/pkg/lib" -o "$basics_dir/example"
"$basics_dir/example" > "$basics_dir/example.txt"
test -s "$basics_dir/example.txt"
