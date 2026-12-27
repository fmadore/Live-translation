//! Minimal streaming ZIP extractor for pinned Qualcomm NPU model archives.
//!
//! Reads the central directory from the end of the archive and extracts only an explicit
//! allow-list of `(archive_entry_name, target_filename)` pairs, verifying each entry's
//! compression method (Stored or Deflate), uncompressed byte length, and CRC-32 checksum.
//! Never trusts archive paths or creates directories from archive entries.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use crc32fast::Hasher;
use flate2::read::DeflateDecoder;

const EOCD_SIG: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
const ZIP64_EOCD_LOCATOR_SIG: [u8; 4] = [0x50, 0x4b, 0x06, 0x07];
const ZIP64_EOCD_SIG: [u8; 4] = [0x50, 0x4b, 0x06, 0x06];
const CD_HEADER_SIG: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
const LOCAL_HEADER_SIG: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];

const METHOD_STORED: u16 = 0;
const METHOD_DEFLATE: u16 = 8;
/// Maximum size of the tail scanned for the End of Central Directory record (22 + 65535 bytes).
const MAX_EOCD_TAIL: u64 = 65_557;
const COPY_BUF: usize = 64 * 1024;

#[derive(Debug, Clone)]
struct Entry {
    method: u16,
    crc32: u32,
    compressed_size: u64,
    uncompressed_size: u64,
    local_header_offset: u64,
}

/// Extract each `(archive_entry, output_name, expected_bytes)` from `archive` into `dest_dir`.
/// Every requested entry must exist, match its expected byte length and CRC-32, and use Stored
/// or Deflate compression.
pub fn extract_entries(
    archive: &Path,
    dest_dir: &Path,
    wanted: &[(&str, &str, u64)],
) -> Result<()> {
    let mut file = File::open(archive)
        .with_context(|| format!("Could not open archive {}", archive.display()))?;
    let entries = read_central_directory(&mut file)?;

    for &(archive_name, out_name, expected_bytes) in wanted {
        let entry = entries
            .get(archive_name)
            .with_context(|| format!("Archive is missing expected entry {archive_name}"))?;
        ensure!(
            entry.uncompressed_size == expected_bytes,
            "Archive entry {archive_name} has unexpected size ({} vs {expected_bytes})",
            entry.uncompressed_size
        );
        let target = dest_dir.join(out_name);
        extract_one(&mut file, entry, &target, expected_bytes)
            .with_context(|| format!("Could not extract {archive_name}"))?;
    }
    Ok(())
}

fn read_central_directory(file: &mut File) -> Result<HashMap<String, Entry>> {
    let file_len = file.metadata()?.len();
    ensure!(file_len >= 22, "Archive is too short to be a ZIP file");

    let tail_len = file_len.min(MAX_EOCD_TAIL);
    let tail_start = file_len - tail_len;
    file.seek(SeekFrom::Start(tail_start))?;
    let mut tail = vec![0u8; usize::try_from(tail_len).context("ZIP tail too large")?];
    file.read_exact(&mut tail)?;

    // Scan backwards for the End of Central Directory signature with matching comment length.
    let eocd_rel = (0..=tail.len() - 22)
        .rev()
        .find(|&pos| {
            tail[pos..pos + 4] == EOCD_SIG
                && usize::from(u16::from_le_bytes([tail[pos + 20], tail[pos + 21]]))
                    == tail.len() - pos - 22
        })
        .context("ZIP end-of-central-directory record not found")?;

    let eocd = &tail[eocd_rel..];
    let mut entry_count = u64::from(u16::from_le_bytes([eocd[10], eocd[11]]));
    let mut cd_size = u64::from(u32::from_le_bytes([eocd[12], eocd[13], eocd[14], eocd[15]]));
    let mut cd_offset = u64::from(u32::from_le_bytes([eocd[16], eocd[17], eocd[18], eocd[19]]));

    // Handle ZIP64 EOCD when any standard 16/32-bit field is saturated.
    if (entry_count == 0xffff || cd_size == 0xffff_ffff || cd_offset == 0xffff_ffff)
        && eocd_rel >= 20
        && tail[eocd_rel - 20..eocd_rel - 16] == ZIP64_EOCD_LOCATOR_SIG
    {
        let loc = &tail[eocd_rel - 20..eocd_rel];
        let z64_offset = u64::from_le_bytes(loc[8..16].try_into()?);
        file.seek(SeekFrom::Start(z64_offset))?;
        let mut z64 = [0u8; 56];
        file.read_exact(&mut z64)?;
        ensure!(z64[0..4] == ZIP64_EOCD_SIG, "Invalid ZIP64 EOCD signature");
        entry_count = u64::from_le_bytes(z64[32..40].try_into()?);
        cd_size = u64::from_le_bytes(z64[40..48].try_into()?);
        cd_offset = u64::from_le_bytes(z64[48..56].try_into()?);
    }

    ensure!(
        cd_offset
            .checked_add(cd_size)
            .is_some_and(|end| end <= file_len),
        "ZIP central directory exceeds archive bounds"
    );
    let cd_len = usize::try_from(cd_size).context("ZIP central directory too large")?;
    ensure!(cd_len <= 64 << 20, "ZIP central directory exceeds 64 MiB");

    file.seek(SeekFrom::Start(cd_offset))?;
    let mut cd = vec![0u8; cd_len];
    file.read_exact(&mut cd)?;

    let mut entries = HashMap::new();
    let mut cursor = 0usize;
    for _ in 0..entry_count {
        ensure!(cursor + 46 <= cd.len(), "Truncated ZIP central directory");
        ensure!(
            cd[cursor..cursor + 4] == CD_HEADER_SIG,
            "Invalid ZIP central directory header"
        );
        let method = u16::from_le_bytes([cd[cursor + 10], cd[cursor + 11]]);
        let crc32 = u32::from_le_bytes(cd[cursor + 16..cursor + 20].try_into()?);
        let mut compressed_size =
            u64::from(u32::from_le_bytes(cd[cursor + 20..cursor + 24].try_into()?));
        let mut uncompressed_size =
            u64::from(u32::from_le_bytes(cd[cursor + 24..cursor + 28].try_into()?));
        let name_len = usize::from(u16::from_le_bytes([cd[cursor + 28], cd[cursor + 29]]));
        let extra_len = usize::from(u16::from_le_bytes([cd[cursor + 30], cd[cursor + 31]]));
        let comment_len = usize::from(u16::from_le_bytes([cd[cursor + 32], cd[cursor + 33]]));
        let mut local_header_offset =
            u64::from(u32::from_le_bytes(cd[cursor + 42..cursor + 46].try_into()?));

        let name_start = cursor + 46;
        let extra_start = name_start + name_len;
        let next = extra_start + extra_len + comment_len;
        ensure!(next <= cd.len(), "Truncated ZIP central directory entry");

        let name = String::from_utf8_lossy(&cd[name_start..extra_start]).into_owned();
        if uncompressed_size == 0xffff_ffff
            || compressed_size == 0xffff_ffff
            || local_header_offset == 0xffff_ffff
        {
            parse_zip64_extra(
                &cd[extra_start..extra_start + extra_len],
                &mut uncompressed_size,
                &mut compressed_size,
                &mut local_header_offset,
            )?;
        }

        entries.insert(
            name,
            Entry {
                method,
                crc32,
                compressed_size,
                uncompressed_size,
                local_header_offset,
            },
        );
        cursor = next;
    }

    Ok(entries)
}

fn parse_zip64_extra(
    extra: &[u8],
    uncompressed: &mut u64,
    compressed: &mut u64,
    offset: &mut u64,
) -> Result<()> {
    let mut pos = 0;
    while pos + 4 <= extra.len() {
        let id = u16::from_le_bytes([extra[pos], extra[pos + 1]]);
        let len = usize::from(u16::from_le_bytes([extra[pos + 2], extra[pos + 3]]));
        pos += 4;
        ensure!(pos + len <= extra.len(), "Truncated ZIP extra field");
        if id == 0x0001 {
            let mut field = &extra[pos..pos + len];
            if *uncompressed == 0xffff_ffff {
                ensure!(field.len() >= 8, "Truncated ZIP64 uncompressed size");
                *uncompressed = u64::from_le_bytes(field[..8].try_into()?);
                field = &field[8..];
            }
            if *compressed == 0xffff_ffff {
                ensure!(field.len() >= 8, "Truncated ZIP64 compressed size");
                *compressed = u64::from_le_bytes(field[..8].try_into()?);
                field = &field[8..];
            }
            if *offset == 0xffff_ffff {
                ensure!(field.len() >= 8, "Truncated ZIP64 local header offset");
                *offset = u64::from_le_bytes(field[..8].try_into()?);
            }
            return Ok(());
        }
        pos += len;
    }
    bail!("Missing ZIP64 extra field for oversized entry")
}

fn extract_one(file: &mut File, entry: &Entry, target: &Path, expected_bytes: u64) -> Result<()> {
    file.seek(SeekFrom::Start(entry.local_header_offset))?;
    let mut local = [0u8; 30];
    file.read_exact(&mut local)?;
    ensure!(local[0..4] == LOCAL_HEADER_SIG, "Invalid ZIP local header");
    let name_len = u64::from(u16::from_le_bytes([local[26], local[27]]));
    let extra_len = u64::from(u16::from_le_bytes([local[28], local[29]]));
    let data_offset = entry
        .local_header_offset
        .checked_add(30)
        .and_then(|v| v.checked_add(name_len))
        .and_then(|v| v.checked_add(extra_len))
        .context("ZIP data offset overflow")?;
    file.seek(SeekFrom::Start(data_offset))?;

    let limited = file.take(entry.compressed_size);
    let mut out = File::create(target)?;
    let (written, crc) = match entry.method {
        METHOD_STORED => copy_and_hash(limited, &mut out, expected_bytes)?,
        METHOD_DEFLATE => copy_and_hash(DeflateDecoder::new(limited), &mut out, expected_bytes)?,
        other => bail!("Unsupported ZIP compression method {other}"),
    };
    out.sync_all()?;
    ensure!(
        written == expected_bytes,
        "Extracted {written} bytes, expected {expected_bytes}"
    );
    ensure!(
        crc == entry.crc32,
        "ZIP CRC-32 mismatch ({crc:#010x} vs {:#010x})",
        entry.crc32
    );
    Ok(())
}

fn copy_and_hash(mut reader: impl Read, writer: &mut impl Write, limit: u64) -> Result<(u64, u32)> {
    let mut buf = [0u8; COPY_BUF];
    let mut hasher = Hasher::new();
    let mut total = 0u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        ensure!(total <= limit, "Extracted entry exceeds declared size");
        hasher.update(&buf[..n]);
        writer.write_all(&buf[..n])?;
    }
    Ok((total, hasher.finalize()))
}

/// Write a tiny ZIP archive for tests, supporting Stored (0) and Deflate (8) entries.
#[cfg(test)]
pub(crate) fn write_test_zip(path: &Path, entries: &[(&str, &[u8], bool)]) -> std::io::Result<()> {
    use flate2::Compression;
    use flate2::write::DeflateEncoder;

    let mut out = File::create(path)?;
    let mut central = Vec::new();
    let mut count = 0u16;

    for &(name, data, deflate) in entries {
        let offset = u32::try_from(out.stream_position()?).unwrap();
        let mut hasher = Hasher::new();
        hasher.update(data);
        let crc = hasher.finalize();

        let (method, compressed): (u16, Vec<u8>) = if deflate {
            let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
            enc.write_all(data)?;
            (METHOD_DEFLATE, enc.finish()?)
        } else {
            (METHOD_STORED, data.to_vec())
        };

        let name_bytes = name.as_bytes();
        let name_len = u16::try_from(name_bytes.len()).unwrap();
        let comp_len = u32::try_from(compressed.len()).unwrap();
        let uncomp_len = u32::try_from(data.len()).unwrap();

        // Local file header.
        out.write_all(&LOCAL_HEADER_SIG)?;
        out.write_all(&20u16.to_le_bytes())?; // version needed
        out.write_all(&0u16.to_le_bytes())?; // flags
        out.write_all(&method.to_le_bytes())?;
        out.write_all(&0u32.to_le_bytes())?; // mod time/date
        out.write_all(&crc.to_le_bytes())?;
        out.write_all(&comp_len.to_le_bytes())?;
        out.write_all(&uncomp_len.to_le_bytes())?;
        out.write_all(&name_len.to_le_bytes())?;
        out.write_all(&0u16.to_le_bytes())?; // extra len
        out.write_all(name_bytes)?;
        out.write_all(&compressed)?;

        // Central directory header.
        central.extend_from_slice(&CD_HEADER_SIG);
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0u16.to_le_bytes()); // flags
        central.extend_from_slice(&method.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes()); // mod time/date
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&comp_len.to_le_bytes());
        central.extend_from_slice(&uncomp_len.to_le_bytes());
        central.extend_from_slice(&name_len.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra len
        central.extend_from_slice(&0u16.to_le_bytes()); // comment len
        central.extend_from_slice(&0u16.to_le_bytes()); // disk start
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
        count += 1;
    }

    let cd_offset = u32::try_from(out.stream_position()?).unwrap();
    let cd_size = u32::try_from(central.len()).unwrap();
    out.write_all(&central)?;

    out.write_all(&EOCD_SIG)?;
    out.write_all(&0u16.to_le_bytes())?; // disk
    out.write_all(&0u16.to_le_bytes())?; // cd start disk
    out.write_all(&count.to_le_bytes())?;
    out.write_all(&count.to_le_bytes())?;
    out.write_all(&cd_size.to_le_bytes())?;
    out.write_all(&cd_offset.to_le_bytes())?;
    out.write_all(&0u16.to_le_bytes())?; // comment len
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_stored_and_deflated_entries_and_ignores_extra_files() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("model.zip");
        let a = b"encoder onnx graph".as_slice();
        let b = vec![b'X'; 150_000];
        write_test_zip(
            &archive,
            &[
                ("pkg/encoder_onnx/encoder.onnx", a, false),
                ("pkg/encoder_onnx/encoder.bin", &b, true),
                ("pkg/README.txt", b"ignored", true),
            ],
        )
        .unwrap();

        let out = dir.path().join("out");
        std::fs::create_dir(&out).unwrap();
        extract_entries(
            &archive,
            &out,
            &[
                (
                    "pkg/encoder_onnx/encoder.onnx",
                    "encoder.onnx",
                    a.len() as u64,
                ),
                (
                    "pkg/encoder_onnx/encoder.bin",
                    "encoder.bin",
                    b.len() as u64,
                ),
            ],
        )
        .unwrap();

        assert_eq!(std::fs::read(out.join("encoder.onnx")).unwrap(), a);
        assert_eq!(std::fs::read(out.join("encoder.bin")).unwrap(), b);
        assert!(!out.join("README.txt").exists());
    }

    #[test]
    fn rejects_corrupt_crc_missing_entry_and_wrong_size() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("bad.zip");
        let payload = b"hello world".as_slice();
        write_test_zip(&archive, &[("a/file.bin", payload, false)]).unwrap();
        let out = dir.path().join("out");
        std::fs::create_dir(&out).unwrap();

        assert!(extract_entries(&archive, &out, &[("a/missing.bin", "file.bin", 11)]).is_err());
        assert!(extract_entries(&archive, &out, &[("a/file.bin", "file.bin", 99)]).is_err());

        // Flip one byte inside the stored payload to break CRC-32.
        let mut raw = std::fs::read(&archive).unwrap();
        let pos = raw
            .windows(payload.len())
            .position(|w| w == payload)
            .unwrap();
        raw[pos] ^= 0xff;
        std::fs::write(&archive, raw).unwrap();
        let err = extract_entries(
            &archive,
            &out,
            &[("a/file.bin", "file.bin", payload.len() as u64)],
        )
        .unwrap_err();
        assert!(format!("{err:#}").contains("CRC-32"), "{err:#}");
    }
}
