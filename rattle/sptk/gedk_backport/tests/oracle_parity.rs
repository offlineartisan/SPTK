use std::path::PathBuf;

use sptk_gedk::dsp::{
    DiscreteCosineTransform, FastFourierTransform, GoertzelAnalysis,
    InverseDiscreteCosineTransform, levinson_durbin_recursion, waveform_to_autocorrelation,
};
use sptk_gedk::ui::SptkView;

fn oracle_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../oracle")
}

fn read_f64(rel: &str) -> Vec<f64> {
    let bytes = std::fs::read(oracle_dir().join(rel)).expect("read f64");
    assert_eq!(bytes.len() % 8, 0);
    bytes
        .chunks_exact(8)
        .map(|c| f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
        .collect()
}

fn assert_f64_exact(name: &str, got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{name}: length mismatch");
    let mut max_ulp: u64 = 0;
    let mut max_abs: f64 = 0.0;
    let mut mismatches = 0usize;
    let mut non_finite = 0usize;
    for (&g, &w) in got.iter().zip(want.iter()) {
        if !g.is_finite() {
            non_finite += 1;
        }
        let abs = (g - w).abs();
        if abs > max_abs {
            max_abs = abs;
        }
        let gb = g.to_bits();
        let wb = w.to_bits();
        if gb != wb {
            mismatches += 1;
            let ulp = if (gb >> 63) == (wb >> 63) {
                gb.abs_diff(wb)
            } else {
                (gb & 0x7fff_ffff_ffff_ffff).saturating_add(wb & 0x7fff_ffff_ffff_ffff)
            };
            if ulp > max_ulp {
                max_ulp = ulp;
            }
        }
    }
    eprintln!(
        "[{name}] len={} max_abs={max_abs:.3e} max_ulp={max_ulp} mismatches={mismatches} non_finite={non_finite}",
        got.len()
    );
    assert_eq!(non_finite, 0);
    assert_eq!(mismatches, 0, "{name}: expected 0 ULP bit-exact parity");
}

#[test]
fn ui_anchor_constructs() {
    let v = SptkView::new("SPTK", 64, 512, 1.23);
    assert_eq!(v.lpc_order, 64);
    assert_eq!(v.dct_length, 512);
}

#[test]
fn autocorr_and_levinson_durbin_exact() {
    let wave = read_f64("inputs/wave_1024.bin");
    for &order in &[32usize, 64] {
        let mut r = vec![0.0_f64; order + 1];
        waveform_to_autocorrelation(&wave, order, &mut r);
        assert_f64_exact(
            &format!("autocorr_{order}"),
            &r,
            &read_f64(&format!("golden/autocorr_{order}.bin")),
        );

        let mut a = vec![0.0_f64; order + 1];
        let mut c = vec![0.0_f64; order + 1];
        let (ok, stable) = levinson_durbin_recursion(&r, &mut a, &mut c);
        assert!(ok && stable);
        assert_f64_exact(
            &format!("lpc_{order}"),
            &a,
            &read_f64(&format!("golden/lpc_{order}.bin")),
        );
    }
}

#[test]
fn goertzel_exact() {
    let sig = read_f64("inputs/goertzel_sig_2048.bin");
    let freqs = read_f64("inputs/goertzel_freqs_16.bin");
    let gz = GoertzelAnalysis::new(16000.0, &freqs, sig.len());
    let mut re = vec![0.0_f64; freqs.len()];
    let mut im = vec![0.0_f64; freqs.len()];
    gz.run(&sig, &mut re, &mut im);
    assert_f64_exact(
        "goertzel_re_16",
        &re,
        &read_f64("golden/goertzel_re_16.bin"),
    );
    assert_f64_exact(
        "goertzel_im_16",
        &im,
        &read_f64("golden/goertzel_im_16.bin"),
    );
}

#[test]
fn fft_dct_idct_and_zero_exact() {
    for &n in &[512usize, 1024] {
        let re_in = read_f64(&format!("inputs/fft_{n}_re.bin"));
        let im_in = read_f64(&format!("inputs/fft_{n}_im.bin"));
        let fft = FastFourierTransform::new(n);
        let mut re_out = vec![0.0_f64; n];
        let mut im_out = vec![0.0_f64; n];
        fft.run(&re_in, &im_in, &mut re_out, &mut im_out);
        assert_f64_exact(
            &format!("fft_{n}_re"),
            &re_out,
            &read_f64(&format!("golden/fft_{n}_re.bin")),
        );
        assert_f64_exact(
            &format!("fft_{n}_im"),
            &im_out,
            &read_f64(&format!("golden/fft_{n}_im.bin")),
        );
    }

    for &n in &[256usize, 512] {
        let re_in = read_f64(&format!("inputs/dct_{n}_re.bin"));
        let im_in = read_f64(&format!("inputs/dct_{n}_im.bin"));
        let dct = DiscreteCosineTransform::new(n);
        let idct = InverseDiscreteCosineTransform::new(n);
        let mut buf_re = vec![0.0_f64; 2 * n];
        let mut buf_im = vec![0.0_f64; 2 * n];
        let mut dct_re = vec![0.0_f64; n];
        let mut dct_im = vec![0.0_f64; n];
        dct.run(
            &re_in,
            &im_in,
            &mut dct_re,
            &mut dct_im,
            &mut buf_re,
            &mut buf_im,
        );
        assert_f64_exact(
            &format!("dct_{n}_re"),
            &dct_re,
            &read_f64(&format!("golden/dct_{n}_re.bin")),
        );
        assert_f64_exact(
            &format!("dct_{n}_im"),
            &dct_im,
            &read_f64(&format!("golden/dct_{n}_im.bin")),
        );

        let mut idct_re = vec![0.0_f64; n];
        let mut idct_im = vec![0.0_f64; n];
        idct.run(
            &dct_re,
            &dct_im,
            &mut idct_re,
            &mut idct_im,
            &mut buf_re,
            &mut buf_im,
        );
        assert_f64_exact(
            &format!("idct_{n}_re"),
            &idct_re,
            &read_f64(&format!("golden/idct_{n}_re.bin")),
        );
        assert_f64_exact(
            &format!("idct_{n}_im"),
            &idct_im,
            &read_f64(&format!("golden/idct_{n}_im.bin")),
        );
    }

    let z = vec![0.0_f64; 64];
    let dct64 = DiscreteCosineTransform::new(64);
    let mut b_re = vec![0.0_f64; 128];
    let mut b_im = vec![0.0_f64; 128];
    let mut o_re = vec![1.0_f64; 64];
    let mut o_im = vec![1.0_f64; 64];
    dct64.run(&z, &z, &mut o_re, &mut o_im, &mut b_re, &mut b_im);
    assert_f64_exact(
        "dct_zero_64_re",
        &o_re,
        &read_f64("golden/dct_zero_64_re.bin"),
    );
}
