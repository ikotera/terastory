// Tauri の窓のアイコン（icons/icon.png）は画像を commit しないため、ビルドのたびに生成する（.gitignore 済み）。
fn main() {
    let dir = std::path::Path::new("icons");
    let path = dir.join("icon.png");
    if !path.exists() {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(&path, png_rgba(32, 32, [0x7d, 0x4c, 0xdb, 0xff]));
    }
    tauri_build::build()
}

/// 単色の RGBA の PNG（無圧縮の deflate）。
fn png_rgba(w: u32, h: u32, px: [u8; 4]) -> Vec<u8> {
    // 各行の先頭にフィルターの種類（0 = なし）を置く
    let row: Vec<u8> = std::iter::once(0u8)
        .chain(std::iter::repeat_n(px, w as usize).flatten())
        .collect();
    let raw: Vec<u8> = std::iter::repeat_n(row, h as usize).flatten().collect();
    let mut z = vec![0x78, 0x01];
    for (i, chunk) in raw.chunks(65_535).enumerate() {
        let last = (i + 1) * 65_535 >= raw.len();
        z.push(u8::from(last));
        let n = chunk.len() as u16;
        z.extend_from_slice(&n.to_le_bytes());
        z.extend_from_slice(&(!n).to_le_bytes());
        z.extend_from_slice(chunk);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + u32::from(x)) % 65_521;
        b = (b + a) % 65_521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, ty: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut c = Vec::with_capacity(4 + data.len());
    c.extend_from_slice(ty);
    c.extend_from_slice(data);
    out.extend_from_slice(&c);
    let mut crc = 0xffff_ffffu32;
    for &x in &c {
        crc ^= u32::from(x);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { 0xedb8_8320 ^ (crc >> 1) } else { crc >> 1 };
        }
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}
