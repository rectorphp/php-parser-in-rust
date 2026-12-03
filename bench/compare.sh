#!/usr/bin/env bash
# Parse every .php file of a corpus with php-parser-in-rust, php-parser-in-go and
# mago-syntax, and print a markdown table of average wall-clock and peak memory:
#   bench/compare.sh <dir> [runs]
set -euo pipefail

dir=$1
runs=${2:-5}
root=$(cd "$(dirname "$0")/.." && pwd)
bin="$root/target/bench"
mkdir -p "$bin"

cargo build --release --quiet --manifest-path "$root/Cargo.toml" --bin benchmark
cp "$root/target/release/benchmark" "$bin/rust"

cargo build --release --quiet --manifest-path "$root/bench/mago/Cargo.toml"
cp "$root/bench/mago/target/release/bench-mago" "$bin/mago"

if [ ! -f "$bin/php-parser-in-go/go.mod" ]; then
    rm -rf "$bin/php-parser-in-go"
    git clone --quiet --depth 1 https://github.com/rectorphp/php-parser-in-go "$bin/php-parser-in-go"
fi
(cd "$bin/php-parser-in-go" && go build -o "$bin/go" ./benchmark)

# average wall-clock in ms, as reported by the benchmark itself
average() {
    total=0
    for _ in $(seq 1 "$runs"); do
        ms=$("$@" | awk '{print $5}')
        total=$((total + ms))
    done
    echo $((total / runs))
}

# peak resident set size in MB of a single run
peak_memory() {
    /usr/bin/time -v "$@" 2> "$bin/mem.log" > /dev/null
    awk '/Maximum resident set size/{printf "%d", $NF/1024}' "$bin/mem.log"
}

files=$("$bin/rust" "$dir" | awk '{print $2}')

echo "Parsing $files files on $(nproc) cores, average over $runs runs."
echo ""
echo "| Parser | Avg | Peak mem |"
echo "|:-------|----:|---------:|"
for parser in rust go mago; do
    case $parser in
        rust) name="php-parser-in-rust" ;;
        go) name="php-parser-in-go" ;;
        mago) name="mago-syntax" ;;
    esac
    echo "| $name | $(average "$bin/$parser" "$dir") ms | $(peak_memory "$bin/$parser" "$dir") MB |"
done
