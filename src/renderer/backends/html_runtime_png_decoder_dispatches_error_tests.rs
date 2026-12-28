use super::*;

#[test]
fn dispatches_error_for_png_with_empty_inflated_scanlines() -> TestResult {
    let payload = base64::engine::general_purpose::STANDARD.encode(png_with_raw_scanlines(
        &[],
        PNG_SINGLE_PIXEL_DIMENSION,
        PNG_SINGLE_PIXEL_DIMENSION,
    ));
    assert_png_data_url_error(&payload)
}

#[test]
fn dispatches_error_for_highly_compressible_png_over_the_shared_decoder_limit() -> TestResult {
    let payload =
        base64::engine::general_purpose::STANDARD.encode(highly_compressible_16k_1bit_png()?);
    assert_png_data_url_error(&payload)
}

#[test]
fn dispatches_load_for_large_single_idat_png_data_urls() -> TestResult {
    let payload = base64::engine::general_purpose::STANDARD.encode(large_single_idat_png());
    let output = render(&format!(
        r#"<p id=status></p><img src="data:image/png;base64,{payload}" onload="document.getElementById('status').textContent = 'load'" onerror="document.getElementById('status').textContent = 'error'">"#
    ))?;

    assert!(output.contains(">load</p>"), "{output}");
    Ok(())
}

fn assert_png_data_url_error(payload: &str) -> TestResult {
    let output = render(&format!(
        r#"<p id=status></p><img src="data:image/png;base64,{payload}" onload="document.getElementById('status').textContent = 'load'" onerror="document.getElementById('status').textContent = 'error'">"#
    ))?;

    assert!(output.contains(">error</p>"), "{output}");
    assert!(!output.contains(">load</p>"), "{output}");
    Ok(())
}

fn large_single_idat_png() -> Vec<u8> {
    png_with_raw_scanlines(
        &vec![0; LARGE_IDAT_BYTES],
        LARGE_PNG_WIDTH,
        LARGE_PNG_HEIGHT,
    )
}

fn highly_compressible_16k_1bit_png() -> TestResult<Vec<u8>> {
    let decoded_len = (HIGHLY_COMPRESSIBLE_PNG_WIDTH as usize / BITS_PER_BYTE + 1)
        * HIGHLY_COMPRESSIBLE_PNG_HEIGHT as usize;
    let mut png = PNG_SIGNATURE.to_vec();
    let mut header = [0; PNG_IHDR_BYTES];
    header[PNG_WIDTH_OFFSET..PNG_WIDTH_END]
        .copy_from_slice(&HIGHLY_COMPRESSIBLE_PNG_WIDTH.to_be_bytes());
    header[PNG_IHDR_HEIGHT_OFFSET..PNG_IHDR_HEIGHT_END]
        .copy_from_slice(&HIGHLY_COMPRESSIBLE_PNG_HEIGHT.to_be_bytes());
    header[PNG_BIT_DEPTH_OFFSET] = PNG_ONE_BIT_DEPTH;
    append_png_chunk(&mut png, IHDR_CHUNK_TYPE, &header);
    append_png_chunk(
        &mut png,
        IDAT_CHUNK_TYPE,
        &compressible_zlib_payload(decoded_len)?,
    );
    append_png_chunk(&mut png, IEND_CHUNK_TYPE, &[]);
    Ok(png)
}

fn compressible_zlib_payload(decoded_len: usize) -> TestResult<Vec<u8>> {
    let mut deflate = FixedDeflateWriter::default();
    deflate.write_bits(DEFLATE_FINAL_BLOCK, DEFLATE_FINAL_BIT_COUNT);
    deflate.write_bits(DEFLATE_FIXED_HUFFMAN_BLOCK, DEFLATE_BLOCK_TYPE_BIT_COUNT);
    deflate.write_fixed_symbol(DEFLATE_FIRST_ZERO_SYMBOL)?;
    write_zero_match_run(&mut deflate, decoded_len - 1)?;
    deflate.write_fixed_symbol(DEFLATE_END_OF_BLOCK_SYMBOL)?;

    let mut zlib = ZLIB_HEADER.to_vec();
    zlib.extend(deflate.finish());
    let adler32 = (((decoded_len % ADLER32_MODULUS) as u32) << ADLER32_HIGH_SHIFT) | 1;
    zlib.extend_from_slice(&adler32.to_be_bytes());
    Ok(zlib)
}

fn png_with_raw_scanlines(raw: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut zlib = ZLIB_HEADER.to_vec();
    let mut offset = 0;
    loop {
        let remaining = raw.len() - offset;
        let block_len = remaining.min(u16::MAX as usize);
        let is_last = block_len == remaining;
        zlib.push(u8::from(is_last));
        zlib.extend_from_slice(&(block_len as u16).to_le_bytes());
        zlib.extend_from_slice(&(!(block_len as u16)).to_le_bytes());
        zlib.extend_from_slice(&raw[offset..offset + block_len]);
        offset += block_len;
        if is_last {
            break;
        }
    }
    zlib.extend_from_slice(&adler32(raw).to_be_bytes());

    let mut png = PNG_SIGNATURE.to_vec();
    let mut header = [0; PNG_IHDR_BYTES];
    header[PNG_WIDTH_OFFSET..PNG_WIDTH_END].copy_from_slice(&width.to_be_bytes());
    header[PNG_IHDR_HEIGHT_OFFSET..PNG_IHDR_HEIGHT_END].copy_from_slice(&height.to_be_bytes());
    header[PNG_BIT_DEPTH_OFFSET] = PNG_GRAYSCALE_BIT_DEPTH;
    append_png_chunk(&mut png, IHDR_CHUNK_TYPE, &header);
    append_png_chunk(&mut png, IDAT_CHUNK_TYPE, &zlib);
    append_png_chunk(&mut png, IEND_CHUNK_TYPE, &[]);
    png
}

fn adler32(bytes: &[u8]) -> u32 {
    let (low, high) = bytes.iter().fold((1_usize, 0_usize), |(low, high), byte| {
        let low = (low + usize::from(*byte)) % ADLER32_MODULUS;
        (low, (high + low) % ADLER32_MODULUS)
    });
    ((high as u32) << ADLER32_HIGH_SHIFT) | low as u32
}

fn append_png_chunk(png: &mut Vec<u8>, kind: &[u8; PNG_CHUNK_TYPE_BYTES], data: &[u8]) {
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    png.extend_from_slice(kind);
    png.extend_from_slice(data);
    let crc = png_crc32(&png[png.len() - data.len() - PNG_CHUNK_TYPE_BYTES..]);
    png.extend_from_slice(&crc.to_be_bytes());
}

fn render(html: &str) -> TestResult<String> {
    HtmlRenderer
        .render(&HtmlRenderInput {
            source: html.to_string(),
        })
        .map(|output| output.content)
        .map_err(|error| format!("HTML runtime must render test fixture: {error}"))
}
