//! A frame rendered smaller than its export predicts the export averaged down
//! to its size (`Pipeline::with_pixel_scale`, `spektrafilm_model::preview_scale`).

use spektrafilm_core::{
    grain,
    params::RuntimeParams,
    pipeline::Pipeline,
    preview::{downsample_area, export_scale},
    profile,
};
use spektrafilm_gpu::{ComputeBackend, cpu_backend::CpuBackend};
use spektrafilm_math::{image::ImageBuf, precision::from_f64, precision::to_f64};
use spektrafilm_model::grain::{GrainSettings, apply_grain, apply_grain_tiled};
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn load(name: &str) -> profile::Profile {
    profile::resolve_for_render(profile::load_profile_by_name(&data(), name).unwrap(), None)
}

fn flat(w: u32, h: u32, v: f64) -> ImageBuf {
    ImageBuf::from_data(w, h, vec![from_f64(v); (w * h * 3) as usize])
}

/// RMS of channel 1 and its correlation at `lag` pixels, across and down.
fn noise(img: &ImageBuf, lag: usize) -> (f64, f64) {
    let (w, h) = (img.width as usize, img.height as usize);
    let at = |x: usize, y: usize| to_f64(img.data[(y * w + x) * 3 + 1]);
    let margin = 8;
    let (xs, ys) = (margin..w - margin - lag, margin..h - margin - lag);
    let n = (xs.len() * ys.len()) as f64;
    let points = || ys.clone().flat_map(|y| xs.clone().map(move |x| (x, y)));
    let mean = points().map(|(x, y)| at(x, y)).sum::<f64>() / n;
    let var = points().map(|(x, y)| (at(x, y) - mean).powi(2)).sum::<f64>() / n;
    let cov = points()
        .map(|(x, y)| (at(x, y) - mean) * (at(x + lag, y) + at(x, y + lag) - 2.0 * mean) / 2.0)
        .sum::<f64>()
        / n;
    (var.sqrt(), cov / var)
}

const REDUCTION: u32 = 3;

#[test]
fn reduced_grain_matches_the_averaged_export() {
    let film = load("kodak_portra_400");
    let curves = grain::grain_curves(&film);
    let (w, h) = (240, 240);
    let export = grain::grain_settings(&film, &Default::default());
    let reduced = GrainSettings { pixel_scale: 1.0 / REDUCTION as f64, ..export.clone() };
    let full = flat(w * REDUCTION, h * REDUCTION, 0.9);
    let small = flat(w, h, 0.9);
    let export_frame = apply_grain(full, 6.0, &export, &curves, false, false, false);
    let reduced_frame = apply_grain(small.clone(), 18.0, &reduced, &curves, false, false, false);
    let tiled_frame = apply_grain_tiled(small, 18.0, &reduced, &curves, false, false, (0, 0, w), None);
    let (want, _) = noise(&downsample_area(&export_frame, (w, h)), 1);
    for (label, frame) in [("CPU", &reduced_frame), ("CPU tile", &tiled_frame)] {
        let (got, _) = noise(frame, 1);
        assert!((got / want - 1.0).abs() < 0.06, "{label}: RMS {got:.5}, export {want:.5}");
    }
}

fn pipeline(params: RuntimeParams) -> Pipeline {
    let named = |name| profile::load_profile_by_name(&data(), name).unwrap();
    Pipeline::new_with_spectral(named("kodak_portra_400"), named("kodak_portra_endura"), params, &data()).unwrap()
}

#[test]
fn the_exports_own_size_renders_as_without_a_scale() {
    let mut params = RuntimeParams::default();
    params.camera.auto_exposure = false;
    params.io.output_cctf_encoding = false;
    params.print_render.glare.active = true;
    params.scanner.lens_blur = 0.6;
    let pipe = pipeline(params);
    let image = flat(96, 64, 0.18);
    let backend: &dyn ComputeBackend = &CpuBackend;
    let plain = pipe.process(image.clone(), backend);
    // A frame larger than the export never enlarges anything either.
    for scale in [1.0, 1.5, f64::NAN] {
        let scaled = pipe.clone().with_pixel_scale(scale).process(image.clone(), backend);
        assert!(
            plain.data.iter().zip(&scaled.data).all(|(a, b)| a.to_bits() == b.to_bits()),
            "at {scale}"
        );
    }
    let reduced = pipe.clone().with_pixel_scale(0.5).process(image.clone(), backend);
    assert_ne!(plain.data, reduced.data);
}

#[test]
fn a_limited_preview_is_scaled_from_the_whole_export() {
    let working = (6000, 4000);
    assert_eq!(export_scale(working, working), 1.0);
    assert!((export_scale((4243, 2828), working) - 0.707).abs() < 0.001);
    // Turned frames count by their longer side.
    assert_eq!(export_scale((1000, 1500), (4000, 6000)), 0.25);
    // Larger than the export stays at one.
    assert_eq!(export_scale((9000, 6000), working), 1.0);
}