//! the icon: a 16×16 drawing from web/icon.txt. build.rs makes the exe icon out of it too.

const MAP: &str = include_str!("../web/icon.txt");

fn color(c: u8) -> [u8; 4] {
    match c {
        b'.' => [17, 17, 17, 255],
        b'w' => [255, 255, 255, 255],
        b'o' => [255, 92, 40, 255],
        _ => [0; 4],
    }
}

/// rgba pixels, top to bottom. the side is 16 × scale
#[allow(dead_code)]
pub fn rgba(scale: usize) -> Vec<u8> {
    let rows: Vec<&[u8]> = MAP.lines().map(|l| l.as_bytes()).collect();
    let n = 16 * scale;
    (0..n * n).flat_map(|i| color(rows[i / n / scale][i % n / scale])).collect()
}

#[allow(dead_code)]
pub fn svg() -> String {
    let mut o =
        String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\" shape-rendering=\"crispEdges\">");
    for (y, l) in MAP.lines().enumerate() {
        for (x, c) in l.bytes().enumerate() {
            let [r, g, b, a] = color(c);
            if a > 0 {
                o += &format!("<path fill=\"#{r:02x}{g:02x}{b:02x}\" d=\"M{x} {y}h1v1h-1z\"/>");
            }
        }
    }
    o + "</svg>"
}
