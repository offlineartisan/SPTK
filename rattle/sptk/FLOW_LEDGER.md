# Rattle DSP Flow Ledger — `sptk`

- **Upstream repo:** `https://github.com/sp-nitech/SPTK` (`v4.4`, Apache-2.0)
- **Upstream commit SHA:** `6b9fc1c608927ddfe36b374f543f160f1c58017d`
- **Contract:** **Regime B** (`0 ULP` bit-exact IEEE-754 binary64 parity vs `g++ -std=c++17 -O2 -fno-fast-math -ffp-contract=off -lm`).

## Stage 1 — Oracle Freeze (`dsp_flow/sptk/oracle/`)
- Driver: `dsp_flow/sptk/oracle/gen_oracle.cpp`
- 30 deterministic SHA-256 fixtures (11 inputs, 19 goldens) verified `0` diff bytes across 2 runs and `sha256sum -c sha256sums.txt` OK.

## Stage 2 — GEDK Pure-Rust Port & Baseline (`dsp_flow/sptk/gedk_app/`)
- Standalone offline crate `sptk_gedk` pinning only `gedk` (`default-features = false`), zero crates.io dependencies.
- `cargo test --offline --release -- --nocapture`: `4 passed; 0 failed` (`0` warnings in `sptk_gedk`, `0 ULP`, `0` NaN/Inf across all 19 goldens).
- Untouched baseline snapshot saved at `dsp_flow/sptk/gedk_app/orig_snapshot/dsp.rs`.
- Pinned CPU-0 (`taskset -c 0`) baseline floor (`bench_sptk`):
  - `autocorr_1024_o64`: median `39.39 us`
  - `levinson_o64`: median `2.35 us`
  - `goertzel_2048x16`: median `61.07 us`
  - `fft_1024`: median `6.76 us`
  - `dct_idct_512`: median `14.89 us`
  - `end_to_end_sum`: median `124.46 us`

## Stages 3–6 — Proved Rattle Kernels, Optimization, FFI Wiring & Pure-Rust Backport
- **Proved Rattle Crates (`prototypes/sptk/`, `#![total]`, `proved = True`, `0` axioms / `0` forbidden tokens, `0` `dup_scan.py` hits):**
  - `//sptk/base:sptk_base` (`sptk_base_test`): proved binary64 specs for `autocorr_base`, `goertzel_bank_base`, `fft_bfly_scalar`, `dct_twiddle_scalar`, `sqrt64`, plus memory/termination safety for `levinson_durbin_base`, `fft_dif_in_place_base`, `dct_run_base`, `idct_run_base`.
  - `//sptk/opt:sptk_opt` (`sptk_opt_test`): proved lane-exact AVX2 `f64x4` primitives (`goertzel_step_f64x4`, `goertzel_finish_f64x4`, `autocorr_mac_f64x4`, `fft_bfly_f64x4`, `dct_twiddle_f64x4`), 16-wide zero-spill Goertzel & autocorrelation blocking, zero-copy symmetric Levinson-Durbin, cache-blocked flat-twiddle FFT + fused radix-4 + swap LUT, and fused DCT/IDCT (`0` `ud2`, real `%ymm` counts `40–157`).
  - `//sptk:sptk_bridge` + `libsptk_rattle.so` (`rattle_join(o3 = True, whole_program = True)`, `-fuse-ld=bfd`, explicit `(ptr, len)` C ABI).
- **Planted-Bug Rejections:**
  - `sptk_base::autocorr_base` (`add64` → `sub64` & lag indexing), `sptk_base::fft_bfly_scalar` (`sub64(x0, x1)` → `sub64(x1, x0)`), and `sptk_opt::fft_bfly_f64x4` (`x0 - x1` → `x1 - x0`) all rejected by `bazel build` (exit `1`), then cleanly restored.
- **Stage 5 & 6 Parity & Backport (`dsp_flow/sptk/gedk_app/`):**
  - `SPTK_RATTLE=rust|base|opt|all` verified at `0 ULP` (`mismatches=0`, `non_finite=0`) across all 19 frozen goldens (`4/4` tests pass, `0` warnings in `sptk_gedk`, `0` `unsafe` in `src/dsp.rs`).
  - Bucket-A pure-Rust backport: 16/4-freq Goertzel, 16/4-lag autocorrelation blocking, zero-copy symmetric Levinson-Durbin, flat-twiddle cache-blocked FFT + fused radix-4 + swap LUT, fused IDCT pre-twiddle.
- **15-Round Pinned CPU-0 3-Way Benchmark (`dsp_flow/sptk/bench/{run_3way.py,timings.csv,run.json}`, `taskset -c 0`):**
  - `autocorr_1024_o64`: `40.80` → `4.88` (**`8.36×`**) → `9.01` µs (**`4.53×`**, `88.5%` capture)
  - `levinson_o64`: `2.83` → `2.01` (**`1.41×`**) → `2.37` µs (**`1.19×`**, `56.1%` capture)
  - `goertzel_2048x16`: `61.71` → `4.07` (**`15.16×`**) → `18.96` µs (**`3.25×`**, `74.2%` capture)
  - `fft_1024`: `11.15` → `5.04` (**`2.21×`**) → `9.39` µs (**`1.19×`**, `28.8%` capture)
  - `dct_idct_512`: `22.32` → `10.71` (**`2.08×`**) → `16.91` µs (**`1.32×`**, `46.6%` capture)
  - **`end_to_end_sum`**: `142.04` → `26.72` (**`5.32×`**) → `54.49` µs (**`2.61×`**, `75.9%` capture)
  - Remaining gap (`26.72` vs `54.49 µs`): Bucket-B proved explicit AVX2 `f64x4` `%ymm` (4-wide binary64 vs baseline `rustc` 2-wide SSE2 `%xmm`) and proof-discharged bounds-check elision (`0 ud2`).
- **Verification Gate:** `./dsp_flow/sptk/check` → exit `0` (`ALL SPTK CHECKS PASSED`).
