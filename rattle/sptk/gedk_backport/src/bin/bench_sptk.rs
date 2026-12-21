use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use sptk_gedk::dsp::{
    DiscreteCosineTransform, FastFourierTransform, GoertzelAnalysis,
    InverseDiscreteCosineTransform, levinson_durbin_recursion, waveform_to_autocorrelation,
};

fn oracle_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../oracle")
}

fn read_f64(rel: &str) -> Vec<f64> {
    let bytes = std::fs::read(oracle_dir().join(rel)).expect("read f64");
    bytes
        .chunks_exact(8)
        .map(|c| f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
        .collect()
}

fn measure<F: FnMut() -> f64>(iters: usize, mut f: F) -> (f64, f64) {
    let mut sink = 0.0;
    for _ in 0..5 {
        sink += f();
    }
    black_box(sink);
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t0 = Instant::now();
        let v = f();
        let dt = t0.elapsed().as_secs_f64() * 1e6;
        black_box(v);
        samples.push(dt);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (
        samples[samples.len() / 2],
        samples[(samples.len() * 95) / 100],
    )
}

fn main() {
    let wave = read_f64("inputs/wave_1024.bin");
    let mut r64 = vec![0.0_f64; 65];
    let mut lpc64 = vec![0.0_f64; 65];
    let mut c64 = vec![0.0_f64; 65];

    let sig = read_f64("inputs/goertzel_sig_2048.bin");
    let freqs = read_f64("inputs/goertzel_freqs_16.bin");
    let gz = GoertzelAnalysis::new(16000.0, &freqs, sig.len());
    let mut gz_re = vec![0.0_f64; freqs.len()];
    let mut gz_im = vec![0.0_f64; freqs.len()];

    let fft_re_in = read_f64("inputs/fft_1024_re.bin");
    let fft_im_in = read_f64("inputs/fft_1024_im.bin");
    let fft1024 = FastFourierTransform::new(1024);
    let mut fft_re = vec![0.0_f64; 1024];
    let mut fft_im = vec![0.0_f64; 1024];

    let dct_re_in = read_f64("inputs/dct_512_re.bin");
    let dct_im_in = read_f64("inputs/dct_512_im.bin");
    let dct512 = DiscreteCosineTransform::new(512);
    let idct512 = InverseDiscreteCosineTransform::new(512);
    let mut buf_re = vec![0.0_f64; 1024];
    let mut buf_im = vec![0.0_f64; 1024];
    let mut dct_re = vec![0.0_f64; 512];
    let mut dct_im = vec![0.0_f64; 512];
    let mut idct_re = vec![0.0_f64; 512];
    let mut idct_im = vec![0.0_f64; 512];

    let (m_ac, p_ac) = measure(100, || {
        waveform_to_autocorrelation(&wave, 64, &mut r64);
        r64[0]
    });
    let (m_ld, p_ld) = measure(100, || {
        let _ = levinson_durbin_recursion(&r64, &mut lpc64, &mut c64);
        lpc64[0]
    });
    let (m_gz, p_gz) = measure(100, || {
        gz.run(&sig, &mut gz_re, &mut gz_im);
        gz_re[0]
    });
    let (m_fft, p_fft) = measure(100, || {
        fft1024.run(&fft_re_in, &fft_im_in, &mut fft_re, &mut fft_im);
        fft_re[0]
    });
    let (m_dct, p_dct) = measure(100, || {
        dct512.run(
            &dct_re_in,
            &dct_im_in,
            &mut dct_re,
            &mut dct_im,
            &mut buf_re,
            &mut buf_im,
        );
        idct512.run(
            &dct_re,
            &dct_im,
            &mut idct_re,
            &mut idct_im,
            &mut buf_re,
            &mut buf_im,
        );
        idct_re[0]
    });

    let sum = m_ac + m_ld + m_gz + m_fft + m_dct;
    println!("autocorr_1024_o64:   median={m_ac:.2} us p95={p_ac:.2} us");
    println!("levinson_o64:        median={m_ld:.2} us p95={p_ld:.2} us");
    println!("goertzel_2048x16:    median={m_gz:.2} us p95={p_gz:.2} us");
    println!("fft_1024:            median={m_fft:.2} us p95={p_fft:.2} us");
    println!("dct_idct_512:        median={m_dct:.2} us p95={p_dct:.2} us");
    println!("end_to_end_sum:      median={sum:.2} us");
}
