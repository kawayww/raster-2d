mod framebuffer;
mod raster;

use framebuffer::FrameBuffer;
use raster::bresenham_line;

const W: usize = 200;
const H: usize = 200;

fn main() -> std::io::Result<()> {
    let mut fb = FrameBuffer::new(W, H, 0xFFFFFFFF);

    let red = 0xFF0000FF_u32;
    let green = 0xFF00FF00_u32;
    let blue = 0xFFFF0000_u32;
    let black = 0xFF000000_u32;

    draw_line(&mut fb, 0, 0, 99, 50, red);
    draw_line(&mut fb, 10, 10, 40, 90, green);
    draw_line(&mut fb, 150, 20, 190, 20, blue);
    draw_line(&mut fb, 160, 150, 160, 190, black);

    for (x, y) in bresenham_line(-20, -10, 50, 40) {
        let sx = x + 120;
        let sy = y + 120;
        if sx >= 0 && sx < W as i32 && sy >= 0 && sy < H as i32 {
            fb.set_pixel(sx, sy, green);
        }
    }

    draw_line(&mut fb, 199, 199, 100, 100, blue);
    draw_line(&mut fb, 5, 5, 5, 5, black);
    draw_line(&mut fb, 100, 100, 130, 100, red);

    fb.write_ppm("output.ppm")?;
    println!("output.ppm: ({} x {})", W, H);
    Ok(())

}

fn draw_line(fb: &mut FrameBuffer, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
    for (x, y) in bresenham_line(x0, y0, x1, y1) {
        if x >= 0 && x < fb.width as i32 && y >= 0 && y < fb.height as i32 {
            fb.set_pixel(x, y, color);
        }
    }
} 
