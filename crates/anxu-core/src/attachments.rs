//! M3.3: 附件与缩略图。
//!
//! 原版把知识库附件存在数据目录的 `attachments/` 里：正文里引用 `attachments/<name>`，
//! 由 `kb_save_bytes` / `kb_import_files` 落盘，`kb_prune_attachments` 清理没人引用的文件。
//! 缩略图（`fs_image_thumbnail`）用 image crate 解码后缩到长边 200px 的 PNG。
//!
//! 本模块给 anxu-core 提供：
//! - `save_bytes(dir, data, ext)` —— 按内容 sha 命名写进 attachments/（幂等，同内容同文件）
//! - `import_file(dir, src)` —— 把外部文件复制进 attachments/
//! - `prune_attachments(dir, referenced)` —— 删除不在 referenced 集合里的附件
//! - `image_thumbnail(src, dir)` —— 生成/读取缩略图缓存（长边 max 200px，PNG）
use crate::error::{AnxuError, Result};
use std::path::{Path, PathBuf};

/// 缩略图最长边（与原版 fs_image_thumbnail 的默认尺寸一致）。
pub const THUMB_MAX: u32 = 200;

/// 16 进制 sha256（不引入 sha2 crate，用 std 里的简单实现）。
fn sha256_hex(data: &[u8]) -> String {
    // 最小实现的 SHA-256（FIPS 180-4）。避免引入外部依赖。
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|x| format!("{x:08x}")).collect::<String>()
}

/// 内容指纹（hex sha256）。
pub fn fingerprint(data: &[u8]) -> String {
    sha256_hex(data)
}

/// 把字节存进 attachments 目录：文件名 `<sha前16位><.ext>`（同内容同文件，幂等）。
/// 返回相对名（如 `a1b2c3d4e5f6a7b8.png`）。
pub fn save_bytes(dir: &Path, data: &[u8], ext: Option<&str>) -> Result<String> {
    let hash = sha256_hex(data);
    let e = ext
        .map(|s| s.trim_start_matches('.').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "bin".to_string());
    let name = format!("{}.{}", &hash[..16], e);
    std::fs::create_dir_all(dir)
        .map_err(|e| AnxuError::Invalid(format!("建目录 {} 失败: {e}", dir.display())))?;
    let p = dir.join(&name);
    if !p.exists() {
        std::fs::write(&p, data)
            .map_err(|e| AnxuError::Invalid(format!("写 {} 失败: {e}", p.display())))?;
    }
    Ok(name)
}

/// 把外部文件导入 attachments/（读字节 → save_bytes）。
pub fn import_file(dir: &Path, src: &Path) -> Result<String> {
    let data = std::fs::read(src)
        .map_err(|e| AnxuError::Invalid(format!("读 {} 失败: {e}", src.display())))?;
    let ext = src.extension().and_then(|s| s.to_str());
    save_bytes(dir, &data, ext)
}

/// 清理：删除 attachments/ 里文件名不在 referenced 里的文件。返回删掉的文件名。
pub fn prune_attachments(dir: &Path, referenced: &[String]) -> Result<Vec<String>> {
    let mut removed = Vec::new();
    if !dir.exists() {
        return Ok(removed);
    }
    for ent in std::fs::read_dir(dir).map_err(|e| AnxuError::Invalid(format!("列目录失败: {e}")))?
    {
        let ent = ent.map_err(|e| AnxuError::Invalid(e.to_string()))?;
        let p = ent.path();
        if !p.is_file() {
            continue;
        }
        let name = ent.file_name().to_string_lossy().to_string();
        if !referenced.iter().any(|r| r == &name) {
            std::fs::remove_file(&p).map_err(|e| AnxuError::Invalid(e.to_string()))?;
            removed.push(name);
        }
    }
    removed.sort();
    Ok(removed)
}

/// 生成缩略图：把图片缩到长边 ≤ THUMB_MAX 存成 PNG，放 `<dir>/<sha16>.thumb.png`。
/// 返回缩略图的路径（已存在则直接返回）。
pub fn image_thumbnail(src: &Path, dir: &Path) -> Result<PathBuf> {
    let data = std::fs::read(src)
        .map_err(|e| AnxuError::Invalid(format!("读 {} 失败: {e}", src.display())))?;
    let key = sha256_hex(&data);
    std::fs::create_dir_all(dir).map_err(|e| AnxuError::Invalid(format!("建目录失败: {e}")))?;
    let out = dir.join(format!("{}.thumb.png", &key[..16]));
    if out.exists() {
        return Ok(out);
    }
    let img = image::load_from_memory(&data)
        .map_err(|e| AnxuError::Invalid(format!("不是图片或解码失败: {e}")))?;
    let t = img.thumbnail(THUMB_MAX, THUMB_MAX);
    t.save(&out)
        .map_err(|e| AnxuError::Invalid(format!("写缩略图失败: {e}")))?;
    Ok(out)
}

/// 缩略图多大（字节），可能用于返回摘要。
pub fn thumbnail_size(p: &Path) -> Option<u64> {
    std::fs::metadata(p).ok().map(|m| m.len())
}
