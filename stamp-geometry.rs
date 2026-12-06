// stamp-geometry.rs
// Reproduces the drawCaptureStamp layout math from index.html.
// Standalone: index.html does not load this file.

const FONT_SIZE: f64 = 26.0;
const LINE_GAP: f64 = 8.0;
const MARGIN: f64 = 28.0;
const SCRIM_PAD_X: f64 = 56.0;
const SCRIM_PAD_Y: f64 = 34.0;

struct Stamp {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    center_x: f64,
    center_y: f64,
    radius_x: f64,
    radius_y: f64,
}

fn layout(canvas_height: f64, line_widths: &[f64]) -> Stamp {
    let width = line_widths.iter().copied().fold(0.0_f64, f64::max);
    let height = if line_widths.len() > 1 {
        FONT_SIZE * 2.0 + LINE_GAP
    } else {
        FONT_SIZE
    };
    let x = MARGIN;
    let y = canvas_height - MARGIN - height;

    Stamp {
        x,
        y,
        width,
        height,
        center_x: x + width / 2.0,
        center_y: y + height / 2.0,
        radius_x: width / 2.0 + SCRIM_PAD_X,
        radius_y: height / 2.0 + SCRIM_PAD_Y,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (canvas_width, canvas_height) = match args.as_slice() {
        [] => (1280.0, 720.0),
        [width, height] => (
            width.parse().unwrap_or(1280.0),
            height.parse().unwrap_or(720.0),
        ),
        _ => {
            eprintln!("usage: stamp-geometry [canvas_width canvas_height]");
            std::process::exit(2);
        }
    };

    let line_widths = [196.0, 64.0];
    let stamp = layout(canvas_height, &line_widths);

    println!("canvas {:.0}x{:.0}", canvas_width, canvas_height);
    println!("text origin {:.1},{:.1}", stamp.x, stamp.y);
    println!("text box {:.1}x{:.1}", stamp.width, stamp.height);
    println!("scrim center {:.1},{:.1}", stamp.center_x, stamp.center_y);
    println!("scrim radii {:.1}x{:.1}", stamp.radius_x, stamp.radius_y);
    println!(
        "fits inside margins: {}",
        stamp.x + stamp.width <= canvas_width - MARGIN
    );
}
