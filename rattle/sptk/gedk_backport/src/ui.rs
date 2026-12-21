use gedk::prelude::*;

pub struct SptkView {
    pub title: String,
    pub lpc_order: usize,
    pub dct_length: usize,
    pub gain: f64,
}

impl SptkView {
    pub fn new(title: impl Into<String>, lpc_order: usize, dct_length: usize, gain: f64) -> Self {
        Self {
            title: title.into(),
            lpc_order,
            dct_length,
            gain,
        }
    }
}

impl Render for SptkView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().child(format!(
            "{} | lpc_order={} dct={} gain={:.4}",
            self.title, self.lpc_order, self.dct_length, self.gain
        ))
    }
}
