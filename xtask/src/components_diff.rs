use anyhow::{Context, Result, bail};
use moox_components::{Side, THEMES, cell_id, preview_cell, preview_cells};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

const WIDTH: u32 = 480;
const HEIGHT: u32 = 320;
const CHANNEL_DELTA: u8 = 8;
const REGRESSION_RATIO: f64 = 0.01;

pub fn run(update: bool) -> Result<()> {
    let root = crate::targets::root()?;
    let base =
        env::var("MOOX_COMPONENTS_URL").unwrap_or_else(|_| "http://moox-test.test:8107".to_owned());
    wait_for_app(&base)?;
    let chrome = chrome_binary()?;
    let output = root.join(".xtask/components-diff");
    let baselines = root.join("crates/moox-components/visual/baselines");
    fs::create_dir_all(&output)?;
    if update {
        fs::create_dir_all(&baselines)?;
    }

    let mut regression_failed = false;
    for theme in THEMES {
        for cell in preview_cells() {
            let id = cell_id(&cell, theme);
            let admin_path = output.join(format!("admin-{id}.png"));
            capture(
                &chrome,
                &preview_url(
                    &base,
                    Side::Admin,
                    cell.name,
                    cell.variant,
                    cell.state,
                    theme,
                ),
                &admin_path,
            )?;
            if update {
                fs::copy(&admin_path, baselines.join(format!("admin-{id}.png")))?;
            } else {
                regression_failed |= report_regression(
                    "admin",
                    &id,
                    &admin_path,
                    &baselines.join(format!("admin-{id}.png")),
                    &output,
                )?;
            }

            if preview_cell(cell.name, cell.variant, cell.state, Side::Web).is_some() {
                let web_path = output.join(format!("web-{id}.png"));
                capture(
                    &chrome,
                    &preview_url(&base, Side::Web, cell.name, cell.variant, cell.state, theme),
                    &web_path,
                )?;
                if update {
                    fs::copy(&web_path, baselines.join(format!("web-{id}.png")))?;
                } else {
                    regression_failed |= report_regression(
                        "web",
                        &id,
                        &web_path,
                        &baselines.join(format!("web-{id}.png")),
                        &output,
                    )?;
                }
                let diff = compare_images(&admin_path, &web_path)?;
                let diff_path = output.join(format!("pair-{id}.png"));
                write_png(&diff_path, WIDTH, HEIGHT, &diff.pixels)?;
                println!("admin/web {id}: {:.2}% pixels differ", diff.ratio * 100.0);
            }
        }
    }

    if update {
        println!("Wrote baselines to {}", baselines.display());
        return Ok(());
    }
    if regression_failed {
        bail!("A component preview changed against its stored baseline");
    }
    println!("Regression baselines match. Admin/web differences are reported above.");
    Ok(())
}

fn wait_for_app(base: &str) -> Result<()> {
    let url = format!("{base}/admin/components/compare");
    for _ in 0..20 {
        if fetch_ok(&url) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(250));
    }
    bail!("Start moox-test and open {url} before just components-diff")
}

fn fetch_ok(url: &str) -> bool {
    Command::new("curl")
        .args(["-fsS", "-o", "/dev/null", "-H", "Host: moox-test.test", url])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn chrome_binary() -> Result<PathBuf> {
    if let Ok(path) = env::var("MOOX_CHROME") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Ok(path);
        }
        bail!("MOOX_CHROME does not point to a browser binary");
    }
    let candidates = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/usr/bin/google-chrome",
        "/usr/bin/google-chrome-stable",
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
    ];
    candidates
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
        .context("Install Chrome or set MOOX_CHROME to capture component previews")
}

fn preview_url(
    base: &str,
    side: Side,
    name: &str,
    variant: &str,
    state: &str,
    theme: &str,
) -> String {
    let path = match side {
        Side::Web => "/site/preview",
        Side::Admin | Side::Both => "/admin/components/preview",
    };
    format!("{base}{path}?name={name}&variant={variant}&state={state}&theme={theme}")
}

fn capture(chrome: &Path, url: &str, dest: &Path) -> Result<()> {
    if dest.exists() {
        fs::remove_file(dest)?;
    }
    let status = Command::new(chrome)
        .args([
            "--headless=new",
            "--disable-gpu",
            "--hide-scrollbars",
            "--force-device-scale-factor=1",
            "--window-size=480,320",
            "--virtual-time-budget=4000",
            "--host-resolver-rules=MAP moox-test.test 127.0.0.1",
            &format!("--screenshot={}", dest.display()),
            url,
        ])
        .status()
        .with_context(|| format!("Capture {url}"))?;
    if !status.success() || !dest.is_file() {
        bail!("Chrome did not write a screenshot for {url}");
    }
    Ok(())
}

fn report_regression(
    side: &str,
    id: &str,
    current: &Path,
    baseline: &Path,
    output: &Path,
) -> Result<bool> {
    if !baseline.is_file() {
        println!("{side} {id}: missing baseline");
        return Ok(true);
    }
    let diff = compare_images(current, baseline)?;
    if diff.ratio <= REGRESSION_RATIO {
        println!("{side} {id}: matches baseline");
        return Ok(false);
    }
    let path = output.join(format!("regress-{side}-{id}.png"));
    write_png(&path, WIDTH, HEIGHT, &diff.pixels)?;
    println!(
        "{side} {id}: {:.2}% pixels changed against baseline",
        diff.ratio * 100.0
    );
    Ok(true)
}

struct ImageDiff {
    ratio: f64,
    pixels: Vec<u8>,
}

fn compare_images(left: &Path, right: &Path) -> Result<ImageDiff> {
    let (lw, lh, left_px) = read_png(left)?;
    let (rw, rh, right_px) = read_png(right)?;
    if lw != rw || lh != rh {
        bail!(
            "Screenshot size mismatch: {} is {lw}x{lh}, {} is {rw}x{rh}",
            left.display(),
            right.display()
        );
    }
    let mut pixels = vec![0; left_px.len()];
    let mut changed = 0u32;
    for index in (0..left_px.len()).step_by(4) {
        let differs = (0..3).any(|channel| {
            left_px[index + channel].abs_diff(right_px[index + channel]) > CHANNEL_DELTA
        });
        if differs {
            changed += 1;
            pixels[index] = 255;
            pixels[index + 1] = 0;
            pixels[index + 2] = 80;
            pixels[index + 3] = 255;
        } else {
            pixels[index] = left_px[index] / 2;
            pixels[index + 1] = left_px[index + 1] / 2;
            pixels[index + 2] = left_px[index + 2] / 2;
            pixels[index + 3] = 255;
        }
    }
    let total = (lw * lh) as f64;
    Ok(ImageDiff {
        ratio: f64::from(changed) / total,
        pixels,
    })
}

fn read_png(path: &Path) -> Result<(u32, u32, Vec<u8>)> {
    let file = fs::File::open(path).with_context(|| format!("Read {}", path.display()))?;
    let decoder = png::Decoder::new(file);
    let mut reader = decoder.read_info()?;
    let mut buffer = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buffer)?;
    let bytes = &buffer[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => bytes
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|pixel| [pixel[0], pixel[1], pixel[2], 255])
            .collect(),
        other => bail!("Unsupported PNG color type {other:?} in {}", path.display()),
    };
    Ok((info.width, info.height, rgba))
}

fn write_png(path: &Path, width: u32, height: u32, pixels: &[u8]) -> Result<()> {
    let file = fs::File::create(path)?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    Ok(())
}
