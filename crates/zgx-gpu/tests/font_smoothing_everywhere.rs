//! `text::set_font_smoothing(Some(true))` thickens text on every platform,
//! at 1x and 2x, and a renderer that has drawn its text already draws it
//! again at the new weight, plain and rich alike: off macOS in place of
//! firming a 1x glyph's coverage, not as well. A binary of its own: the
//! setting is the process's.
use zgx::{compose::prelude::*, style::rgb, widgets::Ui};
use zgx_gpu::{GpuRenderer, text, text::FontData};

const GEIST: &[u8] = include_bytes!("fonts/GeistVariable-subset.ttf");
const W: f32 = 400.;
const H: f32 = 80.;

/// The ink of white text on black in the top half (plain) and the bottom
/// half (rich, two spans).
fn ink(gpu: &mut GpuRenderer, ui: &Ui, scale: f32) -> (f32, f32) {
    gpu.render(&ui.scene.borrow(), &[zgx::scene::Rect::new(0., 0., W, H)])
        .unwrap();
    let pixels = gpu.readback().unwrap();
    let row = (W * scale) as usize * 4;
    let half = row * (H * scale / 2.) as usize;
    let sum = |px: &[u8]| -> f32 { px.chunks(4).map(|p| f32::from(p[0]) / 255.).sum() };
    (sum(&pixels[..half]), sum(&pixels[half..]))
}

#[test]
fn smoothing_on_draws_text_heavier_at_every_scale_on_a_renderer_drawn_already() {
    for scale in [1., 2.] {
        text::set_font_smoothing(Some(false));
        let mut gpu = GpuRenderer::new((W * scale) as u32, (H * scale) as u32).unwrap();
        gpu.set_scale_factor(scale);
        FontData::new(GEIST.to_vec())
            .unwrap()
            .install(&mut gpu.text_system().borrow_mut());
        let mut ui = Ui::new(W, H);
        gpu.install_text(&mut ui.scene.borrow_mut());
        ui.mount(
            column()
                .size(W, H)
                .bg(rgb(0x000000))
                .child(
                    column().h(H / 2.).child(
                        text("minimum illicit filling")
                            .text_size(13.)
                            .text_color(rgb(0xffffff)),
                    ),
                )
                .child(
                    column().h(H / 2.).child(
                        rich_text()
                            .child(text_span("minimum illicit ").text_color(rgb(0xffffff)))
                            .child(text_span("filling").text_color(rgb(0xfefefe)))
                            .text_size(13.),
                    ),
                ),
        );
        ui.prepare_frame();
        ui.scene.borrow_mut().flush();
        let off = ink(&mut gpu, &ui, scale);
        text::set_font_smoothing(Some(true));
        let on = ink(&mut gpu, &ui, scale);
        text::set_font_smoothing(Some(false));
        let again = ink(&mut gpu, &ui, scale);
        for (what, off, on, again) in [
            ("plain", off.0, on.0, again.0),
            ("rich", off.1, on.1, again.1),
        ] {
            assert!(on > off * 1.1, "{what}: {on} on, {off} off at {scale}x");
            // Not firmed too (off macOS): a third heavier than plain outlines.
            assert!(on < off * 1.5, "{what}: {on} on, {off} off at {scale}x");
            assert!(
                (again - off).abs() < off * 0.002,
                "{what}: {again} off again, {off} before at {scale}x"
            );
        }
    }
    text::set_font_smoothing(None);
}
