pub fn bresenham_line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let dx = x1 - x0;
    let dy = y1 - y0;

    let adx = dx.abs();
    let ady = dy.abs();

    let sx = dx.signum();
    let sy = dx.signum();

    let (mut x, mut y) = (x0, y0);
    let n = (adx.max(ady) + 1) as usize;
    let mut pts = Vec::with_capacity(n);

    if adx >= ady {
        let mut d = 2 * ady - adx;
        let delta_e = 2 * ady;
        let delta_ne = 2 * ady - 2 * adx;

        for _ in 0..=adx {
            pts.push((x, y));
            if d > 0 {
                y += sy;
                d += delta_ne;
            } else {
                d += delta_e;
            }
            x += sx;
        }
    } else {
        let mut d = 2 * adx - ady;
        let delta_e = 2 * adx;
        let delta_ne = 2 * adx - 2 * ady;

        for _ in 0..=ady {
            pts.push((x, y));
            if d > 0 {
                x += sx;
                d += delta_ne;
            } else {
                d += delta_e;
            }
            y += sy;
        }
    }
    
    pts
}
