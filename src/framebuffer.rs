use std::fs::File;
use std::io::Write;

pub struct FrameBuffer {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u32>,
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize, clear_color: u32) -> Self {
        Self { width, height, data: vec![clear_color; width * height] }
    }

    #[inline]
    pub fn set_pixel(&mut self, x: i32, y: i32, color: u32) {
        debug_assert!(x >= 0 && x < self.width as i32);
        debug_assert!(y >= 0 && y < self.height as i32);
        self.data[y as usize * self.width + x as usize] = color;
    }

    pub fn write_ppm(&self, path: &str) -> std::io::Result<()> {
        let mut f  = File::create(path)?;
        writeln!(f, "P6\n{} {} \n255", self.width, self.height)?;
        let mut buf = Vec::with_capacity(self.width * self.height * 3);
        for pixel in &self.data {
            buf.push((pixel >> 16) as u8);
            buf.push((pixel >> 8) as u8);
            buf.push((pixel & 0xFF) as u8);
        }
        f.write_all(&buf)?;
        Ok(())
    }
}


