//! Pure-Rust port of `sp-nitech/SPTK` v4.4 core math & analysis modules:
//! - `waveform_to_autocorrelation`
//! - `levinson_durbin_recursion`
//! - `GoertzelAnalysis`
//! - `FastFourierTransform` (radix-2 DIF complex `f64`)
//! - `DiscreteCosineTransform` & `InverseDiscreteCosineTransform`
//!
//! Contract: Regime B (`0 ULP` bit-exact IEEE-754 binary64 parity vs `g++ -O2 -fno-fast-math`).
//! Stage 6 safe pure-Rust backport of all portable Rattle optimizations.

use crate::rattle_bridge;

pub const K_PI: f64 = 3.141592653589793;
pub const K_TWO_PI: f64 = 6.283185307179586;

/// Autocorrelation matching `sptk::WaveformToAutocorrelation::Run`.
/// Uses 16-lag and 4-lag outer-loop blocking preserving exact per-lag summation order (`0 ULP`).
pub fn waveform_to_autocorrelation(waveform: &[f64], num_order: usize, out: &mut [f64]) {
    let frame_len = waveform.len();
    assert!(frame_len > num_order && out.len() == num_order + 1);
    if rattle_bridge::try_autocorr(waveform, num_order, out) {
        return;
    }

    let n_lags = num_order + 1;
    let mut m = 0usize;

    // 16 lags simultaneously (exact ascending l order per lag)
    while m + 16 <= n_lags {
        let common = frame_len - (m + 15);
        let mut sums = [0.0_f64; 16];
        for (l, &wl) in waveform[..common].iter().enumerate() {
            let lag_slice = &waveform[l + m..l + m + 16];
            for j in 0..16 {
                sums[j] += wl * lag_slice[j];
            }
        }
        out[m..m + 16].copy_from_slice(&sums);
        for j in 0..15 {
            let lag = m + j;
            let limit = frame_len - lag;
            let mut acc = out[lag];
            for l in common..limit {
                acc += waveform[l] * waveform[l + lag];
            }
            out[lag] = acc;
        }
        m += 16;
    }

    // 4 lags simultaneously
    while m + 4 <= n_lags {
        let common = frame_len - (m + 3);
        let mut sums = [0.0_f64; 4];
        for (l, &wl) in waveform[..common].iter().enumerate() {
            let lag_slice = &waveform[l + m..l + m + 4];
            for j in 0..4 {
                sums[j] += wl * lag_slice[j];
            }
        }
        out[m..m + 4].copy_from_slice(&sums);
        for j in 0..3 {
            let lag = m + j;
            let limit = frame_len - lag;
            let mut acc = out[lag];
            for l in common..limit {
                acc += waveform[l] * waveform[l + lag];
            }
            out[lag] = acc;
        }
        m += 4;
    }

    // Scalar tail
    while m < n_lags {
        let mut sum = 0.0_f64;
        let limit = frame_len - m;
        for (&wl, &wlm) in waveform[..limit].iter().zip(&waveform[m..frame_len]) {
            sum += wl * wlm;
        }
        out[m] = sum;
        m += 1;
    }
}

/// Levinson-Durbin recursion matching `sptk::LevinsonDurbinRecursion::Run`.
/// Uses zero-copy in-place symmetric pair updates (`0 ULP`).
/// Returns `(ok, is_stable)`.
pub fn levinson_durbin_recursion(r: &[f64], a: &mut [f64], c: &mut [f64]) -> (bool, bool) {
    let length = r.len();
    assert!(length >= 1 && a.len() == length && c.len() == length);
    if let Some(res) = rattle_bridge::try_levinson_durbin(r, a, c) {
        return res;
    }

    let mut is_stable = true;
    a[0] = 0.0;
    let mut e = r[0];
    if e == 0.0 || e.is_nan() {
        return (false, is_stable);
    }
    for i in 1..length {
        let mut k = -r[i];
        for j in 1..i {
            k -= a[j] * r[i - j];
        }
        k /= e;
        if 1.0 <= k.abs() {
            is_stable = false;
        }
        let pair_limit = (i + 1) >> 1;
        for j in 1..pair_limit {
            let cj = a[j];
            let cij = a[i - j];
            a[j] = cj + k * cij;
            a[i - j] = cij + k * cj;
        }
        if (i & 1) == 0 {
            let mid = i >> 1;
            let cm = a[mid];
            a[mid] = cm + k * cm;
        }
        a[i] = k;
        e *= 1.0 - k * k;
        if e == 0.0 || e.is_nan() {
            return (false, is_stable);
        }
    }
    a[0] = e.sqrt();
    (true, is_stable)
}

/// Goertzel multi-frequency bank matching `sptk::GoertzelAnalysis`.
#[derive(Clone, Debug)]
pub struct GoertzelAnalysis {
    pub sine_table: Vec<f64>,
    pub cosine_table: Vec<f64>,
}

impl GoertzelAnalysis {
    pub fn new(sampling_rate: f64, frequencies: &[f64], fft_length: usize) -> Self {
        assert!(sampling_rate > 0.0 && !frequencies.is_empty() && fft_length > 0);
        let mut sine_table = Vec::with_capacity(frequencies.len());
        let mut cosine_table = Vec::with_capacity(frequencies.len());
        for &freq in frequencies {
            assert!(freq >= 0.0 && freq < 0.5 * sampling_rate);
            let n = ((fft_length as f64) * freq / sampling_rate).round();
            let omega = K_TWO_PI * n / (fft_length as f64);
            sine_table.push(omega.sin());
            cosine_table.push(omega.cos());
        }
        Self {
            sine_table,
            cosine_table,
        }
    }

    /// Multi-frequency Goertzel bank vectorized across 16 and 4 target frequencies per pass (`0 ULP`).
    pub fn run(&self, signals: &[f64], real_part: &mut [f64], imag_part: &mut [f64]) {
        let table_size = self.sine_table.len();
        assert_eq!(real_part.len(), table_size);
        assert_eq!(imag_part.len(), table_size);
        if rattle_bridge::try_goertzel(
            signals,
            &self.cosine_table,
            &self.sine_table,
            real_part,
            imag_part,
        ) {
            return;
        }

        let mut k = 0usize;
        while k + 16 <= table_size {
            let mut c = [0.0_f64; 16];
            for j in 0..16 {
                c[j] = 2.0 * self.cosine_table[k + j];
            }
            let mut s1 = [0.0_f64; 16];
            let mut s2 = [0.0_f64; 16];
            for &xt in signals {
                for j in 0..16 {
                    let s0 = xt + c[j] * s1[j] - s2[j];
                    s2[j] = s1[j];
                    s1[j] = s0;
                }
            }
            for j in 0..16 {
                real_part[k + j] = s1[j] * self.cosine_table[k + j] - s2[j];
                imag_part[k + j] = s1[j] * self.sine_table[k + j];
            }
            k += 16;
        }

        while k + 4 <= table_size {
            let mut c = [0.0_f64; 4];
            for j in 0..4 {
                c[j] = 2.0 * self.cosine_table[k + j];
            }
            let mut s1 = [0.0_f64; 4];
            let mut s2 = [0.0_f64; 4];
            for &xt in signals {
                for j in 0..4 {
                    let s0 = xt + c[j] * s1[j] - s2[j];
                    s2[j] = s1[j];
                    s1[j] = s0;
                }
            }
            for j in 0..4 {
                real_part[k + j] = s1[j] * self.cosine_table[k + j] - s2[j];
                imag_part[k + j] = s1[j] * self.sine_table[k + j];
            }
            k += 4;
        }

        while k < table_size {
            let cos_k = self.cosine_table[k];
            let sin_k = self.sine_table[k];
            let c = 2.0 * cos_k;
            let mut s1 = 0.0_f64;
            let mut s2 = 0.0_f64;
            for &xt in signals {
                let s0 = xt + c * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            real_part[k] = s1 * cos_k - s2;
            imag_part[k] = s1 * sin_k;
            k += 1;
        }
    }
}

/// Radix-2 DIF complex `f64` FFT matching `sptk::FastFourierTransform`.
#[derive(Clone, Debug)]
pub struct FastFourierTransform {
    pub fft_length: usize,
    pub half_fft_length: usize,
    pub sine_table: Vec<f64>,
    log2_n: usize,
    stage_cos: Vec<f64>,
    stage_sin: Vec<f64>,
    br_a: Vec<usize>,
    br_b: Vec<usize>,
}

impl FastFourierTransform {
    pub fn new(fft_length: usize) -> Self {
        assert!(fft_length.is_power_of_two() && fft_length >= 2);
        let log2_n = fft_length.trailing_zeros() as usize;
        let half_fft_length = fft_length / 2;
        let q = fft_length / 4;
        let table_size = fft_length - q + 1;
        let argument = K_PI / (fft_length as f64) * 2.0;
        let mut sine_table = Vec::with_capacity(table_size);
        for i in 0..table_size {
            sine_table.push((argument * (i as f64)).sin());
        }
        sine_table[half_fft_length] = 0.0;

        // Precompute flat contiguous per-stage twiddles directly from `sine_table` (`0 ULP`).
        let mut stage_cos = Vec::with_capacity(fft_length.saturating_sub(2));
        let mut stage_sin = Vec::with_capacity(fft_length.saturating_sub(2));
        let mut lmx = half_fft_length;
        let mut lf = 1usize;
        while lmx > 1 {
            let mut sin_idx = 0usize;
            let mut cos_idx = q;
            for _ in 0..lmx {
                stage_sin.push(sine_table[sin_idx]);
                stage_cos.push(sine_table[cos_idx]);
                sin_idx += lf;
                cos_idx += lf;
            }
            lmx /= 2;
            lf *= 2;
        }

        // Precompute bit-reversal swap pairs (a < b, both strictly < fft_length).
        let mut br_a = Vec::with_capacity(half_fft_length);
        let mut br_b = Vec::with_capacity(half_fft_length);
        let mut j = 0usize;
        for idx in 0..(fft_length - 1) {
            if idx < j {
                br_a.push(idx);
                br_b.push(j);
            }
            let mut li = half_fft_length;
            while li <= j {
                j -= li;
                li /= 2;
            }
            j += li;
        }

        Self {
            fft_length,
            half_fft_length,
            sine_table,
            log2_n,
            stage_cos,
            stage_sin,
            br_a,
            br_b,
        }
    }

    pub fn run(&self, re_in: &[f64], im_in: &[f64], re_out: &mut [f64], im_out: &mut [f64]) {
        let n = self.fft_length;
        assert!(re_in.len() <= n && im_in.len() == re_in.len());
        assert_eq!(re_out.len(), n);
        assert_eq!(im_out.len(), n);

        re_out[..re_in.len()].copy_from_slice(re_in);
        re_out[re_in.len()..].fill(0.0);
        im_out[..im_in.len()].copy_from_slice(im_in);
        im_out[im_in.len()..].fill(0.0);

        self.run_in_place(re_out, im_out);
    }

    /// Cache-blocked radix-2 DIF FFT with flat stage twiddles, fused final radix-4 pass,
    /// and precomputed bit-reversal swap table (`0 ULP`).
    pub fn run_in_place(&self, x: &mut [f64], y: &mut [f64]) {
        let n = self.fft_length;
        assert_eq!(x.len(), n);
        assert_eq!(y.len(), n);

        if rattle_bridge::try_fft_in_place(
            x,
            y,
            &self.sine_table,
            &self.stage_cos,
            &self.stage_sin,
            &self.br_a,
            &self.br_b,
            self.log2_n,
        ) {
            return;
        }

        if n == 2 {
            let t1 = x[0] - x[1];
            let t2 = y[0] - y[1];
            x[0] += x[1];
            y[0] += y[1];
            x[1] = t1;
            y[1] = t2;
            return;
        }

        // Stages with lmx >= 4: cache-blocked outer loop over blocks, contiguous 4-wide slice chunks
        let mut tw_off = 0usize;
        let mut lmx = self.half_fft_length;
        while lmx >= 4 {
            let lix = lmx << 1;
            let tw_c = &self.stage_cos[tw_off..tw_off + lmx];
            let tw_s = &self.stage_sin[tw_off..tw_off + lmx];
            for (xb, yb) in x.chunks_exact_mut(lix).zip(y.chunks_exact_mut(lix)) {
                let (x0s, x1s) = xb.split_at_mut(lmx);
                let (y0s, y1s) = yb.split_at_mut(lmx);
                for ((((x0c, x1c), (y0c, y1c)), cc), sc) in x0s
                    .chunks_exact_mut(4)
                    .zip(x1s.chunks_exact_mut(4))
                    .zip(y0s.chunks_exact_mut(4).zip(y1s.chunks_exact_mut(4)))
                    .zip(tw_c.chunks_exact(4))
                    .zip(tw_s.chunks_exact(4))
                {
                    for j in 0..4 {
                        let x0 = x0c[j];
                        let y0 = y0c[j];
                        let x1 = x1c[j];
                        let y1 = y1c[j];
                        let cosp = cc[j];
                        let sinp = sc[j];
                        let t1 = x0 - x1;
                        let t2 = y0 - y1;
                        x0c[j] = x0 + x1;
                        y0c[j] = y0 + y1;
                        x1c[j] = cosp * t1 + sinp * t2;
                        y1c[j] = cosp * t2 - sinp * t1;
                    }
                }
            }
            tw_off += lmx;
            lmx >>= 1;
        }

        // Fused penultimate (lmx == 2) + final (lmx == 1) radix-4 pass in registers
        let c0 = self.stage_cos[tw_off];
        let s0 = self.stage_sin[tw_off];
        let c1 = self.stage_cos[tw_off + 1];
        let s1 = self.stage_sin[tw_off + 1];
        for (xb, yb) in x.chunks_exact_mut(4).zip(y.chunks_exact_mut(4)) {
            let t1_0 = xb[0] - xb[2];
            let t2_0 = yb[0] - yb[2];
            let ax0 = xb[0] + xb[2];
            let ay0 = yb[0] + yb[2];
            let ax2 = c0 * t1_0 + s0 * t2_0;
            let ay2 = c0 * t2_0 - s0 * t1_0;

            let t1_1 = xb[1] - xb[3];
            let t2_1 = yb[1] - yb[3];
            let ax1 = xb[1] + xb[3];
            let ay1 = yb[1] + yb[3];
            let ax3 = c1 * t1_1 + s1 * t2_1;
            let ay3 = c1 * t2_1 - s1 * t1_1;

            xb[0] = ax0 + ax1;
            yb[0] = ay0 + ay1;
            xb[1] = ax0 - ax1;
            yb[1] = ay0 - ay1;
            xb[2] = ax2 + ax3;
            yb[2] = ay2 + ay3;
            xb[3] = ax2 - ax3;
            yb[3] = ay2 - ay3;
        }

        // Precomputed bit-reversal swap table
        for (&ia, &ib) in self.br_a.iter().zip(&self.br_b) {
            x.swap(ia, ib);
            y.swap(ia, ib);
        }
    }
}

/// DCT-II via 2N-point FFT matching `sptk::DiscreteCosineTransform`.
#[derive(Clone, Debug)]
pub struct DiscreteCosineTransform {
    pub dct_length: usize,
    pub fft: FastFourierTransform,
    pub cosine_table: Vec<f64>,
    pub sine_table: Vec<f64>,
}

impl DiscreteCosineTransform {
    pub fn new(dct_length: usize) -> Self {
        let dft_length = 2 * dct_length;
        let fft = FastFourierTransform::new(dft_length);
        let argument = K_PI / (dft_length as f64);
        let c = 1.0 / (dft_length as f64).sqrt();
        let mut cosine_table = vec![0.0_f64; dct_length];
        let mut sine_table = vec![0.0_f64; dct_length];
        cosine_table[0] = c / 2.0_f64.sqrt();
        sine_table[0] = 0.0;
        for i in 1..dct_length {
            cosine_table[i] = (argument * (i as f64)).cos() * c;
            sine_table[i] = -(argument * (i as f64)).sin() * c;
        }
        Self {
            dct_length,
            fft,
            cosine_table,
            sine_table,
        }
    }

    pub fn run(
        &self,
        re_in: &[f64],
        im_in: &[f64],
        re_out: &mut [f64],
        im_out: &mut [f64],
        buf_re: &mut [f64],
        buf_im: &mut [f64],
    ) {
        let n = self.dct_length;
        let dft_n = 2 * n;
        assert_eq!(re_in.len(), n);
        assert_eq!(im_in.len(), n);
        assert_eq!(re_out.len(), n);
        assert_eq!(im_out.len(), n);
        assert_eq!(buf_re.len(), dft_n);
        assert_eq!(buf_im.len(), dft_n);

        if rattle_bridge::try_dct_run(
            re_in,
            im_in,
            &self.cosine_table,
            &self.sine_table,
            &self.fft.sine_table,
            &self.fft.stage_cos,
            &self.fft.stage_sin,
            &self.fft.br_a,
            &self.fft.br_b,
            re_out,
            im_out,
            buf_re,
            buf_im,
            self.fft.log2_n,
        ) {
            return;
        }

        buf_re[..n].copy_from_slice(re_in);
        buf_im[..n].copy_from_slice(im_in);
        for (dst, &src) in buf_re[n..dft_n].iter_mut().zip(re_in.iter().rev()) {
            *dst = src;
        }
        for (dst, &src) in buf_im[n..dft_n].iter_mut().zip(im_in.iter().rev()) {
            *dst = src;
        }
        self.fft.run_in_place(buf_re, buf_im);
        for i in 0..n {
            let br = buf_re[i];
            let bi = buf_im[i];
            let c = self.cosine_table[i];
            let s = self.sine_table[i];
            re_out[i] = br * c - bi * s;
            im_out[i] = br * s + bi * c;
        }
    }
}

/// IDCT-II via 2N-point FFT matching `sptk::InverseDiscreteCosineTransform`.
#[derive(Clone, Debug)]
pub struct InverseDiscreteCosineTransform {
    pub dct_length: usize,
    pub fft: FastFourierTransform,
    pub cosine_table: Vec<f64>,
    pub sine_table: Vec<f64>,
}

impl InverseDiscreteCosineTransform {
    pub fn new(dct_length: usize) -> Self {
        let dft_length = 2 * dct_length;
        let fft = FastFourierTransform::new(dft_length);
        let argument = K_PI / (dft_length as f64);
        let c = 1.0 / (dft_length as f64).sqrt();
        let mut cosine_table = vec![0.0_f64; dft_length];
        let mut sine_table = vec![0.0_f64; dft_length];
        cosine_table[0] = c * 2.0_f64.sqrt();
        sine_table[0] = 0.0;
        for i in 1..dft_length {
            cosine_table[i] = (argument * (i as f64)).cos() * c;
            sine_table[i] = -(argument * (i as f64)).sin() * c;
        }
        Self {
            dct_length,
            fft,
            cosine_table,
            sine_table,
        }
    }

    pub fn run(
        &self,
        re_in: &[f64],
        im_in: &[f64],
        re_out: &mut [f64],
        im_out: &mut [f64],
        buf_re: &mut [f64],
        buf_im: &mut [f64],
    ) {
        let n = self.dct_length;
        let dft_n = 2 * n;
        assert_eq!(re_in.len(), n);
        assert_eq!(im_in.len(), n);
        assert_eq!(re_out.len(), n);
        assert_eq!(im_out.len(), n);
        assert_eq!(buf_re.len(), dft_n);
        assert_eq!(buf_im.len(), dft_n);

        if rattle_bridge::try_idct_run(
            re_in,
            im_in,
            &self.cosine_table,
            &self.sine_table,
            &self.fft.sine_table,
            &self.fft.stage_cos,
            &self.fft.stage_sin,
            &self.fft.br_a,
            &self.fft.br_b,
            re_out,
            im_out,
            buf_re,
            buf_im,
            self.fft.log2_n,
        ) {
            return;
        }

        // Fused copy + pre-twiddle for [0..n)
        for i in 0..n {
            let tr = re_in[i];
            let ti = im_in[i];
            let c = self.cosine_table[i];
            let s = self.sine_table[i];
            buf_re[i] = tr * c - ti * s;
            buf_im[i] = tr * s + ti * c;
        }
        buf_re[n] = 0.0 * self.cosine_table[n] - 0.0 * self.sine_table[n];
        buf_im[n] = 0.0 * self.sine_table[n] + 0.0 * self.cosine_table[n];
        // Fused negate-mirror + pre-twiddle for (n..2n)
        for i in 1..n {
            let dst = dft_n - i;
            let tr = -re_in[i];
            let ti = -im_in[i];
            let c = self.cosine_table[dst];
            let s = self.sine_table[dst];
            buf_re[dst] = tr * c - ti * s;
            buf_im[dst] = tr * s + ti * c;
        }
        self.fft.run_in_place(buf_re, buf_im);
        re_out.copy_from_slice(&buf_re[..n]);
        im_out.copy_from_slice(&buf_im[..n]);
    }
}
