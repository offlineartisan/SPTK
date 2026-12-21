//! C ABI bridge to proved `sp-nitech/SPTK` v4.4 Rattle kernels (`libsptk_rattle.so`).
//! All slice arguments are declared as explicit `(ptr, len)` pairs matching Rattle's C ABI.

#[cfg(feature = "rattle")]
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RattleMode {
    Rust,
    Base,
    Opt,
    All,
}

#[cfg(feature = "rattle")]
#[inline]
pub fn mode() -> RattleMode {
    static MODE: OnceLock<RattleMode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("SPTK_RATTLE").as_deref() {
        Ok("rust") => RattleMode::Rust,
        Ok("base") => RattleMode::Base,
        Ok("opt") => RattleMode::Opt,
        Ok("all") | Err(_) => RattleMode::All,
        _ => RattleMode::All,
    })
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn mode() -> RattleMode {
    RattleMode::Rust
}

#[cfg(feature = "rattle")]
unsafe extern "C" {
    fn sptk_rattle_autocorr_base(
        waveform_ptr: *const f64,
        waveform_len: usize,
        num_order: usize,
        out_ptr: *mut f64,
        out_len: usize,
    );
    fn sptk_rattle_autocorr_opt(
        waveform_ptr: *const f64,
        waveform_len: usize,
        num_order: usize,
        out_ptr: *mut f64,
        out_len: usize,
    );
    fn sptk_rattle_levinson_base(
        r_ptr: *const f64,
        r_len: usize,
        a_ptr: *mut f64,
        a_len: usize,
        c_ptr: *mut f64,
        c_len: usize,
    ) -> u32;
    fn sptk_rattle_levinson_opt(
        r_ptr: *const f64,
        r_len: usize,
        a_ptr: *mut f64,
        a_len: usize,
    ) -> u32;
    fn sptk_rattle_goertzel_base(
        signals_ptr: *const f64,
        signals_len: usize,
        cos_ptr: *const f64,
        cos_len: usize,
        sin_ptr: *const f64,
        sin_len: usize,
        real_out_ptr: *mut f64,
        real_out_len: usize,
        imag_out_ptr: *mut f64,
        imag_out_len: usize,
    );
    fn sptk_rattle_goertzel_opt(
        signals_ptr: *const f64,
        signals_len: usize,
        cos_ptr: *const f64,
        cos_len: usize,
        sin_ptr: *const f64,
        sin_len: usize,
        real_out_ptr: *mut f64,
        real_out_len: usize,
        imag_out_ptr: *mut f64,
        imag_out_len: usize,
    );
    fn sptk_rattle_fft_base(
        x_ptr: *mut f64,
        x_len: usize,
        y_ptr: *mut f64,
        y_len: usize,
        sine_ptr: *const f64,
        sine_len: usize,
        log2_n: usize,
    );
    fn sptk_rattle_fft_opt(
        x_ptr: *mut f64,
        x_len: usize,
        y_ptr: *mut f64,
        y_len: usize,
        stage_cos_ptr: *const f64,
        stage_cos_len: usize,
        stage_sin_ptr: *const f64,
        stage_sin_len: usize,
        br_a_ptr: *const usize,
        br_a_len: usize,
        br_b_ptr: *const usize,
        br_b_len: usize,
        log2_n: usize,
    );
    fn sptk_rattle_dct_base(
        re_in_ptr: *const f64,
        re_in_len: usize,
        im_in_ptr: *const f64,
        im_in_len: usize,
        cos_ptr: *const f64,
        cos_len: usize,
        sin_ptr: *const f64,
        sin_len: usize,
        fft_sin_ptr: *const f64,
        fft_sin_len: usize,
        re_out_ptr: *mut f64,
        re_out_len: usize,
        im_out_ptr: *mut f64,
        im_out_len: usize,
        buf_re_ptr: *mut f64,
        buf_re_len: usize,
        buf_im_ptr: *mut f64,
        buf_im_len: usize,
        log2_2n: usize,
    );
    fn sptk_rattle_dct_opt(
        re_in_ptr: *const f64,
        re_in_len: usize,
        im_in_ptr: *const f64,
        im_in_len: usize,
        cos_ptr: *const f64,
        cos_len: usize,
        sin_ptr: *const f64,
        sin_len: usize,
        stage_cos_ptr: *const f64,
        stage_cos_len: usize,
        stage_sin_ptr: *const f64,
        stage_sin_len: usize,
        br_a_ptr: *const usize,
        br_a_len: usize,
        br_b_ptr: *const usize,
        br_b_len: usize,
        re_out_ptr: *mut f64,
        re_out_len: usize,
        im_out_ptr: *mut f64,
        im_out_len: usize,
        buf_re_ptr: *mut f64,
        buf_re_len: usize,
        buf_im_ptr: *mut f64,
        buf_im_len: usize,
        log2_2n: usize,
    );
    fn sptk_rattle_idct_base(
        re_in_ptr: *const f64,
        re_in_len: usize,
        im_in_ptr: *const f64,
        im_in_len: usize,
        cos_ptr: *const f64,
        cos_len: usize,
        sin_ptr: *const f64,
        sin_len: usize,
        fft_sin_ptr: *const f64,
        fft_sin_len: usize,
        re_out_ptr: *mut f64,
        re_out_len: usize,
        im_out_ptr: *mut f64,
        im_out_len: usize,
        buf_re_ptr: *mut f64,
        buf_re_len: usize,
        buf_im_ptr: *mut f64,
        buf_im_len: usize,
        log2_2n: usize,
    );
    fn sptk_rattle_idct_opt(
        re_in_ptr: *const f64,
        re_in_len: usize,
        im_in_ptr: *const f64,
        im_in_len: usize,
        cos_ptr: *const f64,
        cos_len: usize,
        sin_ptr: *const f64,
        sin_len: usize,
        stage_cos_ptr: *const f64,
        stage_cos_len: usize,
        stage_sin_ptr: *const f64,
        stage_sin_len: usize,
        br_a_ptr: *const usize,
        br_a_len: usize,
        br_b_ptr: *const usize,
        br_b_len: usize,
        re_out_ptr: *mut f64,
        re_out_len: usize,
        im_out_ptr: *mut f64,
        im_out_len: usize,
        buf_re_ptr: *mut f64,
        buf_re_len: usize,
        buf_im_ptr: *mut f64,
        buf_im_len: usize,
        log2_2n: usize,
    );
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_autocorr(waveform: &[f64], num_order: usize, out: &mut [f64]) -> bool {
    if num_order >= waveform.len() || num_order + 1 > out.len() {
        return false;
    }
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                sptk_rattle_autocorr_base(
                    waveform.as_ptr(),
                    waveform.len(),
                    num_order,
                    out.as_mut_ptr(),
                    out.len(),
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                sptk_rattle_autocorr_opt(
                    waveform.as_ptr(),
                    waveform.len(),
                    num_order,
                    out.as_mut_ptr(),
                    out.len(),
                );
            }
            true
        }
    }
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_autocorr(_waveform: &[f64], _num_order: usize, _out: &mut [f64]) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_levinson_durbin(r: &[f64], a: &mut [f64], c: &mut [f64]) -> Option<(bool, bool)> {
    if r.is_empty() || a.len() != r.len() || c.len() != r.len() {
        return None;
    }
    match mode() {
        RattleMode::Rust => None,
        RattleMode::Base => {
            let st = unsafe {
                sptk_rattle_levinson_base(
                    r.as_ptr(),
                    r.len(),
                    a.as_mut_ptr(),
                    a.len(),
                    c.as_mut_ptr(),
                    c.len(),
                )
            };
            Some(((st & 2) != 0, (st & 1) != 0))
        }
        RattleMode::Opt | RattleMode::All => {
            let st =
                unsafe { sptk_rattle_levinson_opt(r.as_ptr(), r.len(), a.as_mut_ptr(), a.len()) };
            Some(((st & 2) != 0, (st & 1) != 0))
        }
    }
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_levinson_durbin(_r: &[f64], _a: &mut [f64], _c: &mut [f64]) -> Option<(bool, bool)> {
    None
}

#[cfg(feature = "rattle")]
#[inline]
pub fn try_goertzel(
    signals: &[f64],
    cos_tbl: &[f64],
    sin_tbl: &[f64],
    real_out: &mut [f64],
    imag_out: &mut [f64],
) -> bool {
    let n = cos_tbl.len();
    if sin_tbl.len() != n || real_out.len() != n || imag_out.len() != n {
        return false;
    }
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            unsafe {
                sptk_rattle_goertzel_base(
                    signals.as_ptr(),
                    signals.len(),
                    cos_tbl.as_ptr(),
                    cos_tbl.len(),
                    sin_tbl.as_ptr(),
                    sin_tbl.len(),
                    real_out.as_mut_ptr(),
                    real_out.len(),
                    imag_out.as_mut_ptr(),
                    imag_out.len(),
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            unsafe {
                sptk_rattle_goertzel_opt(
                    signals.as_ptr(),
                    signals.len(),
                    cos_tbl.as_ptr(),
                    cos_tbl.len(),
                    sin_tbl.as_ptr(),
                    sin_tbl.len(),
                    real_out.as_mut_ptr(),
                    real_out.len(),
                    imag_out.as_mut_ptr(),
                    imag_out.len(),
                );
            }
            true
        }
    }
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
pub fn try_goertzel(
    _signals: &[f64],
    _cos_tbl: &[f64],
    _sin_tbl: &[f64],
    _real_out: &mut [f64],
    _imag_out: &mut [f64],
) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn try_fft_in_place(
    x: &mut [f64],
    y: &mut [f64],
    sine_table: &[f64],
    stage_cos: &[f64],
    stage_sin: &[f64],
    br_a: &[usize],
    br_b: &[usize],
    log2_n: usize,
) -> bool {
    if !(2..=20).contains(&log2_n) {
        return false;
    }
    let n = 1usize << log2_n;
    if x.len() != n || y.len() != n {
        return false;
    }
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            if sine_table.len() < n - (n >> 2) + 1 {
                return false;
            }
            unsafe {
                sptk_rattle_fft_base(
                    x.as_mut_ptr(),
                    x.len(),
                    y.as_mut_ptr(),
                    y.len(),
                    sine_table.as_ptr(),
                    sine_table.len(),
                    log2_n,
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            if log2_n < 3
                || stage_cos.len() < n - 2
                || stage_sin.len() < n - 2
                || br_a.len() != br_b.len()
            {
                return false;
            }
            unsafe {
                sptk_rattle_fft_opt(
                    x.as_mut_ptr(),
                    x.len(),
                    y.as_mut_ptr(),
                    y.len(),
                    stage_cos.as_ptr(),
                    stage_cos.len(),
                    stage_sin.as_ptr(),
                    stage_sin.len(),
                    br_a.as_ptr(),
                    br_a.len(),
                    br_b.as_ptr(),
                    br_b.len(),
                    log2_n,
                );
            }
            true
        }
    }
}

#[cfg(not(feature = "rattle"))]
#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn try_fft_in_place(
    _x: &mut [f64],
    _y: &mut [f64],
    _sine_table: &[f64],
    _stage_cos: &[f64],
    _stage_sin: &[f64],
    _br_a: &[usize],
    _br_b: &[usize],
    _log2_n: usize,
) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn try_dct_run(
    re_in: &[f64],
    im_in: &[f64],
    cos_tbl: &[f64],
    sin_tbl: &[f64],
    fft_sin_tbl: &[f64],
    stage_cos: &[f64],
    stage_sin: &[f64],
    br_a: &[usize],
    br_b: &[usize],
    re_out: &mut [f64],
    im_out: &mut [f64],
    buf_re: &mut [f64],
    buf_im: &mut [f64],
    log2_2n: usize,
) -> bool {
    if !(2..=20).contains(&log2_2n) {
        return false;
    }
    let dft_n = 1usize << log2_2n;
    let n = dft_n >> 1;
    if buf_re.len() != dft_n
        || buf_im.len() != dft_n
        || re_in.len() != n
        || im_in.len() != n
        || cos_tbl.len() != n
        || sin_tbl.len() != n
        || re_out.len() != n
        || im_out.len() != n
    {
        return false;
    }
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            if fft_sin_tbl.len() < dft_n - (dft_n >> 2) + 1 {
                return false;
            }
            unsafe {
                sptk_rattle_dct_base(
                    re_in.as_ptr(),
                    re_in.len(),
                    im_in.as_ptr(),
                    im_in.len(),
                    cos_tbl.as_ptr(),
                    cos_tbl.len(),
                    sin_tbl.as_ptr(),
                    sin_tbl.len(),
                    fft_sin_tbl.as_ptr(),
                    fft_sin_tbl.len(),
                    re_out.as_mut_ptr(),
                    re_out.len(),
                    im_out.as_mut_ptr(),
                    im_out.len(),
                    buf_re.as_mut_ptr(),
                    buf_re.len(),
                    buf_im.as_mut_ptr(),
                    buf_im.len(),
                    log2_2n,
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            if log2_2n < 3
                || stage_cos.len() < dft_n - 2
                || stage_sin.len() < dft_n - 2
                || br_a.len() != br_b.len()
            {
                return false;
            }
            unsafe {
                sptk_rattle_dct_opt(
                    re_in.as_ptr(),
                    re_in.len(),
                    im_in.as_ptr(),
                    im_in.len(),
                    cos_tbl.as_ptr(),
                    cos_tbl.len(),
                    sin_tbl.as_ptr(),
                    sin_tbl.len(),
                    stage_cos.as_ptr(),
                    stage_cos.len(),
                    stage_sin.as_ptr(),
                    stage_sin.len(),
                    br_a.as_ptr(),
                    br_a.len(),
                    br_b.as_ptr(),
                    br_b.len(),
                    re_out.as_mut_ptr(),
                    re_out.len(),
                    im_out.as_mut_ptr(),
                    im_out.len(),
                    buf_re.as_mut_ptr(),
                    buf_re.len(),
                    buf_im.as_mut_ptr(),
                    buf_im.len(),
                    log2_2n,
                );
            }
            true
        }
    }
}

#[cfg(not(feature = "rattle"))]
#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn try_dct_run(
    _re_in: &[f64],
    _im_in: &[f64],
    _cos_tbl: &[f64],
    _sin_tbl: &[f64],
    _fft_sin_tbl: &[f64],
    _stage_cos: &[f64],
    _stage_sin: &[f64],
    _br_a: &[usize],
    _br_b: &[usize],
    _re_out: &mut [f64],
    _im_out: &mut [f64],
    _buf_re: &mut [f64],
    _buf_im: &mut [f64],
    _log2_2n: usize,
) -> bool {
    false
}

#[cfg(feature = "rattle")]
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn try_idct_run(
    re_in: &[f64],
    im_in: &[f64],
    cos_tbl: &[f64],
    sin_tbl: &[f64],
    fft_sin_tbl: &[f64],
    stage_cos: &[f64],
    stage_sin: &[f64],
    br_a: &[usize],
    br_b: &[usize],
    re_out: &mut [f64],
    im_out: &mut [f64],
    buf_re: &mut [f64],
    buf_im: &mut [f64],
    log2_2n: usize,
) -> bool {
    if !(2..=20).contains(&log2_2n) {
        return false;
    }
    let dft_n = 1usize << log2_2n;
    let n = dft_n >> 1;
    if buf_re.len() != dft_n
        || buf_im.len() != dft_n
        || re_in.len() != n
        || im_in.len() != n
        || cos_tbl.len() != dft_n
        || sin_tbl.len() != dft_n
        || re_out.len() != n
        || im_out.len() != n
    {
        return false;
    }
    match mode() {
        RattleMode::Rust => false,
        RattleMode::Base => {
            if fft_sin_tbl.len() < dft_n - (dft_n >> 2) + 1 {
                return false;
            }
            unsafe {
                sptk_rattle_idct_base(
                    re_in.as_ptr(),
                    re_in.len(),
                    im_in.as_ptr(),
                    im_in.len(),
                    cos_tbl.as_ptr(),
                    cos_tbl.len(),
                    sin_tbl.as_ptr(),
                    sin_tbl.len(),
                    fft_sin_tbl.as_ptr(),
                    fft_sin_tbl.len(),
                    re_out.as_mut_ptr(),
                    re_out.len(),
                    im_out.as_mut_ptr(),
                    im_out.len(),
                    buf_re.as_mut_ptr(),
                    buf_re.len(),
                    buf_im.as_mut_ptr(),
                    buf_im.len(),
                    log2_2n,
                );
            }
            true
        }
        RattleMode::Opt | RattleMode::All => {
            if log2_2n < 3
                || stage_cos.len() < dft_n - 2
                || stage_sin.len() < dft_n - 2
                || br_a.len() != br_b.len()
            {
                return false;
            }
            unsafe {
                sptk_rattle_idct_opt(
                    re_in.as_ptr(),
                    re_in.len(),
                    im_in.as_ptr(),
                    im_in.len(),
                    cos_tbl.as_ptr(),
                    cos_tbl.len(),
                    sin_tbl.as_ptr(),
                    sin_tbl.len(),
                    stage_cos.as_ptr(),
                    stage_cos.len(),
                    stage_sin.as_ptr(),
                    stage_sin.len(),
                    br_a.as_ptr(),
                    br_a.len(),
                    br_b.as_ptr(),
                    br_b.len(),
                    re_out.as_mut_ptr(),
                    re_out.len(),
                    im_out.as_mut_ptr(),
                    im_out.len(),
                    buf_re.as_mut_ptr(),
                    buf_re.len(),
                    buf_im.as_mut_ptr(),
                    buf_im.len(),
                    log2_2n,
                );
            }
            true
        }
    }
}

#[cfg(not(feature = "rattle"))]
#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn try_idct_run(
    _re_in: &[f64],
    _im_in: &[f64],
    _cos_tbl: &[f64],
    _sin_tbl: &[f64],
    _fft_sin_tbl: &[f64],
    _stage_cos: &[f64],
    _stage_sin: &[f64],
    _br_a: &[usize],
    _br_b: &[usize],
    _re_out: &mut [f64],
    _im_out: &mut [f64],
    _buf_re: &mut [f64],
    _buf_im: &mut [f64],
    _log2_2n: usize,
) -> bool {
    false
}
