//! App icon drawn in code (a blue chat bubble), so there are no asset files.

/// RGBA pixels for a `size`×`size` icon. `badge` adds a red unread dot.
pub fn rgba(size: u32, badge: bool) -> Vec<u8> {
    let s = size as f32;
    let mut px = vec![0u8; (size * size * 4) as usize];
    let (cx, cy, r) = (s * 0.5, s * 0.46, s * 0.40);
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            // Bubble tail, bottom-left.
            let tail = fx > s * 0.18 && fx < s * 0.42 && fy > s * 0.70 && fy < s * 0.94
                && (fx - s * 0.18) > (fy - s * 0.70) * 0.9;
            let mut c = [0u8; 4];
            if d <= r || tail {
                let a = if d > r - 1.0 && !tail { ((r - d + 1.0).clamp(0.0, 1.0) * 255.0) as u8 } else { 255 };
                c = [26, 115, 232, a];
                // Three white dots.
                for dx in [-0.17f32, 0.0, 0.17] {
                    let dd = ((fx - (cx + dx * s)).powi(2) + (fy - cy).powi(2)).sqrt();
                    if dd <= s * 0.055 {
                        c = [255, 255, 255, 255];
                    }
                }
            }
            if badge {
                let bd = ((fx - s * 0.80).powi(2) + (fy - s * 0.20).powi(2)).sqrt();
                if bd <= s * 0.19 {
                    c = [217, 48, 37, 255];
                }
            }
            let i = ((y * size + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&c);
        }
    }
    px
}

#[cfg(test)]
mod tests {
    #[test]
    fn right_length_and_has_pixels() {
        let p = super::rgba(32, true);
        assert_eq!(p.len(), 32 * 32 * 4);
        assert!(p.chunks(4).any(|c| c == [26, 115, 232, 255]));
        assert!(p.chunks(4).any(|c| c == [217, 48, 37, 255]));
    }
}
