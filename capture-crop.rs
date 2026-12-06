// capture-crop.rs
// Reproduces the 16:9 center crop from captureSnapshot in index.html.
// Standalone: index.html does not load this file.

struct Crop {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

fn center_crop(video_width: f64, video_height: f64) -> Crop {
    let mut width = video_width;
    let mut height = (video_width * 9.0 / 16.0).round();

    if height > video_height {
        height = video_height;
        width = (video_height * 16.0 / 9.0).round();
    }

    Crop {
        x: ((video_width - width) / 2.0).round(),
        y: ((video_height - height) / 2.0).round(),
        width,
        height,
    }
}

fn main() {
    let sources = [
        (1920.0, 1080.0),
        (1280.0, 720.0),
        (640.0, 480.0),
        (1080.0, 1920.0),
    ];

    for (width, height) in sources {
        let crop = center_crop(width, height);
        println!(
            "{:.0}x{:.0} -> x={:.0} y={:.0} w={:.0} h={:.0}",
            width, height, crop.x, crop.y, crop.width, crop.height
        );
    }
}
