//! The Word file around the text part the interface writes (`src/lib/wordDocument.ts`): the
//! parts that are always the same, its styles among them, in a ZIP archive.

use std::io;

const PARTS: [(&str, &str); 4] = [
    // First, where a reader looks for what the file is.
    (
        "[Content_Types].xml",
        include_str!("word/content-types.xml"),
    ),
    ("_rels/.rels", include_str!("word/package.rels")),
    (
        "word/_rels/document.xml.rels",
        include_str!("word/document.xml.rels"),
    ),
    ("word/styles.xml", include_str!("word/styles.xml")),
];

/// `document` as a Word file.
pub fn package(document: &str) -> io::Result<Vec<u8>> {
    let mut parts = PARTS.to_vec();
    parts.push(("word/document.xml", document));
    archive(&parts)
}

/// A ZIP archive of `files` as they are. Compressing them would need a library for what is a
/// few hundred kilobytes at most.
fn archive(files: &[(&str, &str)]) -> io::Result<Vec<u8>> {
    fn field<T: TryFrom<usize>>(value: usize) -> io::Result<T> {
        T::try_from(value).map_err(|_| io::Error::other("the document is too large"))
    }
    let mut out = Vec::new();
    let mut directory = Vec::new();
    for (name, text) in files {
        let offset: u32 = field(out.len())?;
        let (length, name_length): (u32, u16) = (field(text.len())?, field(name.len())?);
        // What the entry and its line in the directory have in common: version 2.0, no flags,
        // stored, midnight on 1 January 1980 (the format's zero), checksum, both sizes, the
        // name's length and no extra field.
        let mut entry = Vec::new();
        for half in [20u16, 0, 0, 0, 0x21] {
            entry.extend(half.to_le_bytes());
        }
        for word in [crc32fast::hash(text.as_bytes()), length, length] {
            entry.extend(word.to_le_bytes());
        }
        entry.extend(name_length.to_le_bytes());
        entry.extend([0; 2]);

        out.extend(b"PK\x03\x04");
        out.extend(&entry);
        out.extend(name.as_bytes());
        out.extend(text.as_bytes());

        directory.extend(b"PK\x01\x02");
        directory.extend(20u16.to_le_bytes());
        directory.extend(&entry);
        // No comment, the first disk, no attributes.
        directory.extend([0; 10]);
        directory.extend(offset.to_le_bytes());
        directory.extend(name.as_bytes());
    }
    let (start, length): (u32, u32) = (field(out.len())?, field(directory.len())?);
    let count = field::<u16>(files.len())?.to_le_bytes();
    out.extend(&directory);
    out.extend(b"PK\x05\x06");
    out.extend([0; 4]);
    out.extend(count);
    out.extend(count);
    out.extend(length.to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend([0; 2]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The files in a ZIP archive, read from its directory as a reader does.
    fn read_back(zip: &[u8]) -> Vec<(String, String)> {
        let half = |at: usize| u16::from_le_bytes(zip[at..at + 2].try_into().unwrap()) as usize;
        let word = |at: usize| u32::from_le_bytes(zip[at..at + 4].try_into().unwrap()) as usize;
        let end = zip.len() - 22;
        assert_eq!(&zip[end..end + 4], b"PK\x05\x06");
        let mut at = word(end + 16);
        assert_eq!(at + word(end + 12), end);
        let mut files = vec![];
        for _ in 0..half(end + 10) {
            assert_eq!(&zip[at..at + 4], b"PK\x01\x02");
            let (length, name_length) = (word(at + 24), half(at + 28));
            let name = &zip[at + 46..at + 46 + name_length];
            // The entry itself says the same as the directory, then has the name and the text.
            let entry = word(at + 42);
            assert_eq!(&zip[entry..entry + 4], b"PK\x03\x04");
            assert_eq!(zip[entry + 4..entry + 30], zip[at + 6..at + 32]);
            assert_eq!(&zip[entry + 30..entry + 30 + name_length], name);
            let text = &zip[entry + 30 + name_length..][..length];
            assert_eq!(word(at + 16), crc32fast::hash(text) as usize);
            files.push((
                String::from_utf8(name.to_vec()).unwrap(),
                String::from_utf8(text.to_vec()).unwrap(),
            ));
            at += 46 + name_length;
        }
        assert_eq!(at, end);
        files
    }

    #[test]
    fn a_word_file_holds_the_document_and_every_part_it_names() {
        let document = "<w:document>Réunion — 日本語</w:document>";
        let files = read_back(&package(document).unwrap());
        let text = |name: &str| {
            files
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, text)| text.as_str())
        };
        assert_eq!(files[0].0, "[Content_Types].xml");
        assert_eq!(text("word/document.xml"), Some(document));
        // The start of the package leads to the document, and the document to its styles.
        assert!(
            text("_rels/.rels")
                .unwrap()
                .contains(r#"Target="word/document.xml""#)
        );
        let links = text("word/_rels/document.xml.rels").unwrap();
        assert!(links.contains(r#"Target="styles.xml""#));
        // Each part the list of types names is in the archive.
        let typed: Vec<_> = files[0]
            .1
            .split("PartName=\"/")
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap())
            .collect();
        assert_eq!(typed, ["word/document.xml", "word/styles.xml"]);
        for part in typed {
            assert!(text(part).is_some(), "{part}");
        }
    }
}
