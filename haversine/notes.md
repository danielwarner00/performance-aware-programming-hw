use target `release-debug`

Disassemble with:

```sh
objdump -C --disassemble --visualize-jumps **/haversine --disassembler-color=on | less -R
```
use -l flag to add line numbers

TOOD add these flags to anki

to run with with the test input, run
```
cargo run --profile release-debug --bin haversine -- pairs.json
```

to enable profiling, build with --features perf-tools/profile
