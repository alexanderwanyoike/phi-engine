pub(crate) fn make_mips(mut width: u32, mut height: u32, mut pixels: Vec<u8>) -> Vec<Vec<u8>> {
    let mut levels = Vec::new();
    while width > 1 || height > 1 {
        let next_width = (width / 2).max(1);
        let next_height = (height / 2).max(1);
        let mut next = Vec::with_capacity(next_width as usize * next_height as usize * 4);
        for y in 0..next_height {
            for x in 0..next_width {
                let mut sum = [0_u16; 4];
                for dy in 0..2 {
                    for dx in 0..2 {
                        let sx = (2 * x + dx).min(width - 1);
                        let sy = (2 * y + dy).min(height - 1);
                        let offset = (sy as usize * width as usize + sx as usize) * 4;
                        for (value, pixel) in sum.iter_mut().zip(&pixels[offset..offset + 4]) {
                            *value += u16::from(*pixel);
                        }
                    }
                }
                next.extend(sum.map(|value| (value / 4) as u8));
            }
        }
        levels.push(pixels);
        pixels = next;
        width = next_width;
        height = next_height;
    }
    levels.push(pixels);
    levels
}
