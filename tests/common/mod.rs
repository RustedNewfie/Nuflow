use image::{ExtendedColorType, ImageEncoder};
use std::{fs::File, io::Write, path::Path};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

pub fn tiny_png(r: u8, g: u8, b: u8, a: u8) -> Vec<u8> {
    let mut img = image::RgbaImage::new(4, 4);
    for px in img.pixels_mut() {
        *px = image::Rgba([r, g, b, a]);
    }
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(img.as_raw(), 4, 4, ExtendedColorType::Rgba8)
        .unwrap();
    out
}

#[allow(dead_code)]
pub fn build_synthetic_epub(path: &Path) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    zip.start_file(
        "mimetype",
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    )
    .unwrap();
    zip.write_all(b"application/epub+zip").unwrap();

    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("META-INF/container.xml", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )
    .unwrap();

    zip.start_file("OEBPS/package.opf", opts).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata><dc:title>Test</dc:title><dc:identifier>urn:test:1</dc:identifier><dc:language>en</dc:language></metadata>
  <manifest>
    <item id="ch1" href="Rozdzia%C5%82y/rozdzia%C5%82_%C4%85%C4%87.xhtml" media-type="application/xhtml+xml"/>
    <item id="cov" href="Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ok%C5%82adka_%C4%85%C4%87%C4%99%C5%82%C5%84%C3%B3%C5%9B%C5%BA%C5%BC.png" media-type="image/png" properties="cover-image"/>
    <item id="cov_dup" href="Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ok%C5%82adka_%C4%85%C4%87%C4%99%C5%82%C5%84%C3%B3%C5%9B%C5%BA%C5%BC.png" media-type="image/png"/>
    <item id="unused_img" href="Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/nieu%C5%BCywany_%C4%87.png" media-type="image/png"/>
  </manifest>
  <spine>
    <itemref idref="ch1"/>
  </spine>
</package>"#,
    )
    .unwrap();

    zip.start_file("OEBPS/Rozdziały/rozdział_ąć.xhtml", opts)
        .unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml">
<body>
  <img src="../Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ok%C5%82adka_%C4%85%C4%87%C4%99%C5%82%C5%84%C3%B3%C5%9B%C5%BA%C5%BC.png" alt="cover.png" style="width:100%" class="cover" id="c1" />
  <img src="../Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ilustracja_%C5%BAd%C5%BAb%C5%82o.png" alt='image.jpg' id="fig1"/>
  <img src="../Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ilustracja_%C5%BAd%C5%BAb%C5%82o.png" alt="" class="dup"/>
  <img src="../Obrazy%20%C5%BC%C3%B3%C5%82%C4%87/ilustracja_%C5%BAd%C5%BAb%C5%82o.png" class="no-alt"/>
</body>
</html>"#,
    )
    .unwrap();

    zip.start_file("OEBPS/Obrazy żółć/okładka_ąćęłńóśźż.png", opts)
        .unwrap();
    zip.write_all(&tiny_png(220, 40, 40, 255)).unwrap();

    zip.start_file("OEBPS/Obrazy żółć/ilustracja_źdźbło.png", opts)
        .unwrap();
    zip.write_all(&tiny_png(20, 120, 200, 180)).unwrap();

    zip.start_file("OEBPS/Obrazy żółć/nieużywany_ć.png", opts)
        .unwrap();
    zip.write_all(&tiny_png(10, 10, 10, 255)).unwrap();

    zip.finish().unwrap();
}

#[allow(dead_code)]
pub fn write_custom_epub(path: &Path, extra_entries: &[(&str, &[u8])]) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    zip.start_file(
        "mimetype",
        SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
    )
    .unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("META-INF/container.xml", opts).unwrap();
    zip.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
    for (name, bytes) in extra_entries {
        zip.start_file(*name, opts).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}
