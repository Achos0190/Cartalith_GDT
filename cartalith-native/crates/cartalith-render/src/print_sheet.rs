//! **The print sheet (PDF), step one** (Ruling JV, 2026-12-08; `EXPORT_SCOPE.md`
//! "Print sheet (PDF)"; `RUSTGIS_STUDY.md` §3 row 10 step (a)): one page in
//! millimetres carrying the map as one picture, a title block (world name, date,
//! scale), a scale bar and a legend, written with the `pdf-writer` crate.
//!
//! The map picture is **the export's own JPEG**, made by the ordinary export
//! path (`ExportOverlay.run` → `export_session_*`, the same terrain, overlays and
//! look the screen shows) and embedded here unchanged as a `DCTDecode` image
//! stream: no decode, no re-encode, so the sheet's map is byte for byte the
//! JPEG export at that width. This module only lays out the page around it.
//!
//! Godot-free on purpose: `WorldGen::export_print_sheet` (in `export_raster.rs`)
//! gathers the world's inputs and calls [`build`]; the tests below drive [`build`]
//! directly and re-read every sheet with `lopdf`, a second PDF implementation.
//!
//! What it must never do:
//!   * write a scale it cannot stand behind: the scale and the bar come from the
//!     world's `map_width_km` across the picture's drawn width, and a world map
//!     says the scale holds along the equator only;
//!   * re-encode the picture (the export's quality and colour are the user's);
//!   * invent a legend row: the caller passes only classes present in the world.
//!
//! Text is set in the PDF base-14 Helvetica with WinAnsiEncoding, so no font
//! file is embedded; a character WinAnsi cannot carry prints as `?` (see
//! [`win_ansi`]). Ponytail: embedding a subset font for full Unicode is the
//! vector sheet's job (step two), with krilla or `subsetter`.

use pdf_writer::{Content, Filter, Name, Pdf, Rect, Ref, Str, TextStr};

/// The paper sizes offered, `(name, short side mm, long side mm)`, portrait.
/// ISO 216 A4/A3/A2 and US Letter (8.5 x 11 in = 215.9 x 279.4 mm). The four the
/// owner's brief names (Ruling JV); a size is a lookup row, not a code path.
pub const PAGES: [(&str, f64, f64); 4] =
    [("a4", 210.0, 297.0), ("a3", 297.0, 420.0), ("a2", 420.0, 594.0), ("letter", 215.9, 279.4)];

/// The resolution the map picture is sized for: 300 dots per inch, the common
/// offset/inkjet print target (labelled judgement; a finer picture only costs
/// file size). [`ladder_width`] rounds up to the export's next ladder width, so
/// the delivered resolution is at least this whenever the ladder reaches it.
pub const TARGET_DPI: f64 = 300.0;

/// Page margin on every side, mm. 10 mm clears the unprintable edge of common
/// desktop printers (typically 3-6 mm; labelled judgement).
pub const MARGIN_MM: f64 = 10.0;

/// mm to PDF points (1 pt = 1/72 in, 1 in = 25.4 mm).
const PT_PER_MM: f64 = 72.0 / 25.4;

/// The title block's width, mm: title, date line, scale line and bar. Fits a
/// 40-character world name at 12 pt (a longer one is set smaller) (labelled judgement from Helvetica's mean
/// advance, about 0.55 em).
const TITLE_W_MM: f64 = 88.0;
/// The title block's height, mm: four lines and the bar.
const TITLE_H_MM: f64 = 26.0;
/// One legend column's width and one row's height, mm (7 pt text, 3 mm swatch).
const LEGEND_COL_W_MM: f64 = 46.0;
/// One legend row's height, mm: the 3 mm swatch plus 1.2 mm between rows, which
/// also clears 7 pt text (about 2.5 mm). Labelled judgement.
const LEGEND_ROW_H_MM: f64 = 4.2;
/// Gap between the bottom band and the map frame, and between band blocks, mm.
const GAP_MM: f64 = 5.0;
/// The scale bar's longest allowed length, mm (it is rounded down to 1-2-5 km).
const BAR_MAX_MM: f64 = 60.0;

/// `(width, height)` of page `name` in mm, landscape swapping the sides;
/// `None` for a name not in [`PAGES`] (the caller refuses, never defaults).
pub fn page_mm(name: &str, landscape: bool) -> Option<(f64, f64)> {
    let &(_, s, l) = PAGES.iter().find(|(n, _, _)| n.eq_ignore_ascii_case(name))?;
    Some(if landscape { (l, s) } else { (s, l) })
}

/// The export width (px) a sheet of `page_w_mm` asks for: the widest the map can
/// be drawn (page minus both margins) at [`TARGET_DPI`], rounded up to the next
/// width in `ladder` (the export only renders ladder widths,
/// `export_raster_core.rs::BAKE_WIDTHS`), or the ladder's largest when none reaches
/// it. `None` for an empty ladder. A2 landscape asks for 6 780 px, so 8 192.
pub fn ladder_width(page_w_mm: f64, ladder: &[i64]) -> Option<i64> {
    let need = (page_w_mm - 2.0 * MARGIN_MM) * TARGET_DPI / 25.4;
    ladder.iter().copied().filter(|&w| w as f64 >= need).min().or_else(|| ladder.iter().copied().max())
}

/// Everything on the sheet except the picture.
pub struct Sheet<'a> {
    /// Page size in mm, `(width, height)`, from [`page_mm`].
    pub page_mm: (f64, f64),
    /// The title line (the world's name, or its seed when it has none).
    pub title: &'a str,
    /// The second line (date, seed): passed in, never invented here.
    pub subtitle: &'a str,
    /// The world's width in km across the picture's **map** (`map_width_km`).
    pub map_width_km: f64,
    /// Ruling LA (a): the plate frame's margin, in picture pixels, on each side
    /// of the map (the export's `margin_px`); `0` for a picture with no frame.
    /// The scale is measured across the map alone, never across the frame.
    pub frame_px: u32,
    /// A whole-planet map: the scale holds along the equator only, and the sheet says so.
    pub world: bool,
    /// The legend's heading and rows `(r, g, b, label)`; empty draws no legend.
    pub legend_title: &'a str,
    pub legend: &'a [(u8, u8, u8, String)],
}

/// What [`build`] wrote, for the result dictionary and the tests.
#[derive(Debug)]
pub struct SheetOut {
    pub pdf: Vec<u8>,
    /// The picture's pixel size, read from its JPEG header.
    pub image_px: (u32, u32),
    /// The picture's drawn size on paper, mm.
    pub map_mm: (f64, f64),
    /// `1 : scale_denominator` across the map's width (the picture's less any frame).
    pub scale_denominator: f64,
    /// The scale bar's length in km (a 1-2-5 number).
    pub bar_km: f64,
    /// Effective resolution of the drawn picture, px per inch.
    pub dpi: f64,
}

/// The pixel size and component count of a baseline or progressive JPEG, read
/// from its first SOF marker; `None` when `jpeg` is not a JPEG or has no frame
/// header. The sheet embeds the bytes as they are, so the image dictionary's
/// `/Width`, `/Height` and colour space must come from the file itself.
pub fn jpeg_size(jpeg: &[u8]) -> Option<(u32, u32, u8)> {
    if jpeg.get(..2)? != [0xFF, 0xD8] {
        return None;
    }
    let mut i = 2;
    while i + 4 <= jpeg.len() {
        if jpeg[i] != 0xFF {
            return None;
        }
        let m = jpeg[i + 1];
        if m == 0xFF {
            i += 1; // fill byte
            continue;
        }
        let len = u16::from_be_bytes([jpeg[i + 2], jpeg[i + 3]]) as usize;
        // SOF0..SOF15 except DHT (C4), JPG (C8) and DAC (CC).
        if (0xC0..=0xCF).contains(&m) && !matches!(m, 0xC4 | 0xC8 | 0xCC) {
            let s = jpeg.get(i + 4..i + 10)?;
            let h = u16::from_be_bytes([s[1], s[2]]) as u32;
            let w = u16::from_be_bytes([s[3], s[4]]) as u32;
            return Some((w, h, s[5]));
        }
        i += 2 + len;
    }
    None
}

/// `s` in WinAnsiEncoding, the encoding the base-14 fonts are declared with.
/// ASCII and Latin-1 (U+00A0..U+00FF) map to themselves; the dashes, curly
/// quotes, bullet and ellipsis map to their WinAnsi codes; anything else (a
/// non-Latin world name) prints as `?`. A known ceiling: full Unicode needs an
/// embedded font, which is step two's (module doc).
pub fn win_ansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| match c as u32 {
            0x20..=0x7E | 0xA0..=0xFF => c as u32 as u8,
            0x2013 => 0x96,
            0x2014 => 0x97,
            0x2018 => 0x91,
            0x2019 => 0x92,
            0x201C => 0x93,
            0x201D => 0x94,
            0x2022 => 0x95,
            0x2026 => 0x85,
            _ => b'?',
        })
        .collect()
}

/// `s` cut to `max` characters with a trailing `...`, so a long name cannot run
/// out of its block (base-14 fonts carry no metrics here; the caps are
/// estimates from Helvetica's mean advance).
fn fit(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}...", s.chars().take(max.saturating_sub(3)).collect::<String>())
    }
}

/// The largest 1-2-5 number (…, 0.5, 1, 2, 5, 10, …) not above `x`; `x` must be > 0.
pub fn nice_floor(x: f64) -> f64 {
    let p = 10f64.powf(x.log10().floor());
    [5.0, 2.0, 1.0].into_iter().map(|m| m * p).find(|&v| v <= x * (1.0 + 1e-12)).unwrap_or(p)
}

/// `n` rounded to three significant figures with thin-space thousands, the
/// way a printed representative fraction reads ("12 300 000").
fn ratio_text(n: f64) -> String {
    let p = 10f64.powf(n.log10().floor() - 2.0).max(1.0);
    let r = ((n / p).round() * p) as u64;
    let s = r.to_string();
    let mut out = String::new();
    for (k, ch) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

/// A km figure without trailing zeros: `500`, `2.5`, `0.2`.
fn km_text(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Where everything sits on the page, mm from the bottom-left corner (PDF's y runs up).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// The map picture's left, bottom, width and height.
    pub mx: f64,
    pub my: f64,
    pub mw: f64,
    pub mh: f64,
    /// The bottom band's lower edge and height (title block and legend).
    pub base: f64,
    pub band_h: f64,
    /// Legend rows per column.
    pub rows: usize,
}

/// The page layout for a picture of `image_px` and `legend_rows` legend rows on `page_mm`. One definition shared by
/// [`build`] and the dialog's plan (`WorldGen::print_sheet_plan`, which needs the map's drawn width before the
/// export runs, to size its symbols, [`symbol_gain`]). `Err` when the page has no room for the map.
pub fn layout(page_mm: (f64, f64), image_px: (u32, u32), legend_rows: usize) -> Result<Layout, String> {
    let (pw, ph) = page_mm;
    let inner_w = pw - 2.0 * MARGIN_MM;
    // Bottom band: the title block on the left, the legend in columns to its right.
    let legend_w = (inner_w - TITLE_W_MM - GAP_MM).max(0.0);
    let cols = ((legend_w / LEGEND_COL_W_MM).floor() as usize).max(1);
    let rows = legend_rows.div_ceil(cols);
    let legend_h = if legend_rows == 0 { 0.0 } else { 6.0 + rows as f64 * LEGEND_ROW_H_MM };
    let band_h = TITLE_H_MM.max(legend_h);
    // The map frame: everything above the band, the picture fitted by aspect and centred across. A map shorter than
    // its area keeps the band right under it and the pair is centred down the page, so the spare paper is split
    // above and below rather than left as a gap between the map and its title.
    let area_w = inner_w;
    let area_h = ph - 2.0 * MARGIN_MM - band_h - GAP_MM;
    if area_w <= 0.0 || area_h <= 0.0 || image_px.0 == 0 || image_px.1 == 0 {
        return Err(format!("a {pw} x {ph} mm page has no room for the map after its margins and legend"));
    }
    let aspect = image_px.0 as f64 / image_px.1 as f64;
    let (mw, mh) = if area_w / area_h > aspect { (area_h * aspect, area_h) } else { (area_w, area_w / aspect) };
    let base = MARGIN_MM + (area_h - mh) / 2.0;
    Ok(Layout { mx: MARGIN_MM + (area_w - mw) / 2.0, my: base + band_h + GAP_MM, mw, mh, base, band_h, rows })
}

/// The screen's reference pixel on paper: CSS's 1/96 inch (W3C CSS Values 4, "the reference pixel"), the density
/// a desktop map at 100 % is drawn for. Labelled judgement that the shell's dp matches it closely enough.
pub const SCREEN_PX_PER_INCH: f64 = 96.0;

/// The overlay's symbol magnification for a print sheet: export pixels per screen pixel such that a pin, a stroke or a
/// fixed label drawn `n` px on screen prints `n` reference pixels (n / 96 in) tall on the paper, i.e. the map's
/// effective dpi on the page over [`SCREEN_PX_PER_INCH`]. **The rule** (coordinator fault 2, 2026-12-08): marks keep
/// their on-screen physical size on paper, whatever the export width; the image export's own gain (export width over
/// the live fit width, `export_overlay.gd::symbol_gain`) is unchanged.
pub fn symbol_gain(image_w_px: u32, map_w_mm: f64) -> f64 {
    image_w_px as f64 / (map_w_mm / 25.4) / SCREEN_PX_PER_INCH
}

/// Writes the sheet: `jpeg` (the export's file, embedded unchanged) laid out on
/// `sheet`'s page. Refuses a buffer that is not an RGB JPEG (a CMYK or grey one
/// would need another colour space, and the export never writes one), a page
/// smaller than its margins, and a world of no width.
pub fn build(jpeg: &[u8], sheet: &Sheet) -> Result<SheetOut, String> {
    let (iw, ih, comps) = jpeg_size(jpeg).ok_or("the map picture is not a JPEG")?;
    if comps != 3 || iw == 0 || ih == 0 {
        return Err(format!("the map picture is {iw} x {ih} px with {comps} colour components; the sheet takes RGB"));
    }
    if !(sheet.map_width_km > 0.0) {
        return Err("the world has no width in km, so no scale can be drawn".into());
    }
    let (pw, ph) = sheet.page_mm;
    let Layout { mx, my, mw, mh, base, band_h, rows } = layout(sheet.page_mm, (iw, ih), sheet.legend.len())?;

    // Scale: the map's width is the world's width. Since Ruling LA (a) the
    // picture may carry the plate frame around the map, so the map's drawn
    // width is the picture's less the frame's two margins.
    if 2 * sheet.frame_px as u64 >= iw as u64 {
        return Err(format!("a {} px frame leaves no map in a {iw} px picture", sheet.frame_px));
    }
    let map_w = mw * (iw - 2 * sheet.frame_px) as f64 / iw as f64;
    let mm_per_km = map_w / sheet.map_width_km;
    let denom = sheet.map_width_km * 1.0e6 / map_w;
    let bar_km = nice_floor(BAR_MAX_MM / mm_per_km);
    let bar_mm = bar_km * mm_per_km;

    let pt = |mm: f64| (mm * PT_PER_MM) as f32;
    let (catalog, pages, page, image, content_id, helv, bold, info) =
        (Ref::new(1), Ref::new(2), Ref::new(3), Ref::new(4), Ref::new(5), Ref::new(6), Ref::new(7), Ref::new(8));
    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(pages);
    pdf.pages(pages).kids([page]).count(1);
    {
        let mut p = pdf.page(page);
        p.media_box(Rect::new(0.0, 0.0, pt(pw), pt(ph)));
        p.parent(pages);
        p.contents(content_id);
        let mut res = p.resources();
        res.x_objects().pair(Name(b"Im1"), image);
        res.fonts().pair(Name(b"F1"), helv).pair(Name(b"F2"), bold);
    }
    {
        let mut im = pdf.image_xobject(image, jpeg);
        im.filter(Filter::DctDecode);
        im.width(iw as i32);
        im.height(ih as i32);
        im.color_space().device_rgb();
        im.bits_per_component(8);
        im.interpolate(true);
    }
    pdf.type1_font(helv).base_font(Name(b"Helvetica")).encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.type1_font(bold).base_font(Name(b"Helvetica-Bold")).encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.document_info(info).title(TextStr(sheet.title)).creator(TextStr("Cartalith print sheet"));

    let mut c = Content::new();
    // The picture, then a hairline frame around it.
    c.save_state();
    c.transform([pt(mw), 0.0, 0.0, pt(mh), pt(mx), pt(my)]);
    c.x_object(Name(b"Im1"));
    c.restore_state();
    c.set_stroke_rgb(0.0, 0.0, 0.0).set_line_width(0.6);
    c.rect(pt(mx), pt(my), pt(mw), pt(mh)).stroke();

    let text = |c: &mut Content, font: &[u8], size: f32, x: f64, y: f64, s: &str| {
        c.begin_text();
        c.set_font(Name(font), size);
        c.next_line(pt(x), pt(y));
        c.show(Str(&win_ansi(s)));
        c.end_text();
    };
    c.set_fill_rgb(0.0, 0.0, 0.0);

    // Title block, from the band's top down.
    let top = base + band_h;
    let x0 = MARGIN_MM;
    // The whole of the longest world name fits: past the 40 characters the block was sized for at 12 pt, the
    // size comes down in proportion (10 pt at 48), so the line is no wider than 40 characters were.
    let title_max = cartalith_civ::naming::WORLD_NAME_MAX_CHARS;
    let title = fit(sheet.title, title_max);
    text(&mut c, b"F2", 12.0 * 40.0 / title.chars().count().max(40) as f32, x0, top - 5.0, &title);
    text(&mut c, b"F1", 8.0, x0, top - 10.0, &fit(sheet.subtitle, 60));
    let scale_line = format!(
        "Scale 1 : {}{}  ({:.0} dpi)",
        ratio_text(denom),
        if sheet.world { " along the equator" } else { "" },
        iw as f64 / (mw / 25.4)
    );
    text(&mut c, b"F1", 8.0, x0, top - 14.5, &scale_line);
    // Scale bar: four alternating segments, 2 mm tall, labelled at both ends.
    let (by, bh) = (top - 21.0, 2.0);
    let seg = bar_mm / 4.0;
    c.set_line_width(0.4);
    for k in 0..4 {
        let v = if k % 2 == 0 { 0.0 } else { 1.0 };
        c.set_fill_rgb(v, v, v);
        c.rect(pt(x0 + seg * k as f64), pt(by), pt(seg), pt(bh)).fill_nonzero_and_stroke();
    }
    c.set_fill_rgb(0.0, 0.0, 0.0);
    text(&mut c, b"F1", 7.0, x0, by - 3.2, "0");
    text(&mut c, b"F1", 7.0, x0 + bar_mm - 4.0, by - 3.2, &format!("{} km", km_text(bar_km)));

    // Legend: a heading, then swatch + label rows, column by column.
    if !sheet.legend.is_empty() {
        let lx = MARGIN_MM + TITLE_W_MM + GAP_MM;
        text(&mut c, b"F2", 8.0, lx, top - 4.0, sheet.legend_title);
        for (k, (r, g, b, label)) in sheet.legend.iter().enumerate() {
            let (col, row) = (k / rows, k % rows);
            let x = lx + col as f64 * LEGEND_COL_W_MM;
            let y = top - 6.0 - (row as f64 + 1.0) * LEGEND_ROW_H_MM + 0.8;
            c.set_fill_rgb(*r as f32 / 255.0, *g as f32 / 255.0, *b as f32 / 255.0);
            c.set_line_width(0.3);
            c.rect(pt(x), pt(y), pt(4.0), pt(3.0)).fill_nonzero_and_stroke();
            c.set_fill_rgb(0.0, 0.0, 0.0);
            text(&mut c, b"F1", 7.0, x + 5.5, y + 0.6, &fit(label, 28));
        }
    }
    pdf.stream(content_id, &c.finish());

    Ok(SheetOut {
        pdf: pdf.finish(),
        image_px: (iw, ih),
        map_mm: (mw, mh),
        scale_denominator: denom,
        bar_km,
        dpi: iw as f64 / (mw / 25.4),
    })
}

/// Tests of the page table, the width ladder, the JPEG frame reader, the scale
/// arithmetic and the PDF itself (re-read by `lopdf`). They must never write a
/// file: every sheet is built in memory.
#[cfg(test)]
mod tests {
    use super::*;

    /// A real RGB JPEG of `w` x `h` from the same encoder the export uses
    /// (`jpeg-encoder`), so the SOF reader and the embed are tested on the
    /// bytes the app produces.
    fn jpeg(w: u16, h: u16) -> Vec<u8> {
        let px: Vec<u8> = (0..w as usize * h as usize).flat_map(|i| [(i % 251) as u8, 90, 200]).collect();
        let mut out = Vec::new();
        jpeg_encoder::Encoder::new(&mut out, 90).encode(&px, w, h, jpeg_encoder::ColorType::Rgb).unwrap();
        out
    }

    /// A three-row biome legend whose labels the parse test looks for in the
    /// content stream; one of them is white so the swatch stroke matters.
    fn legend() -> Vec<(u8, u8, u8, String)> {
        vec![(40, 120, 60, "Temperate forest".into()), (230, 210, 150, "Desert".into()), (250, 250, 250, "Ice".into())]
    }

    /// A sheet on `page` (mm) for a 4 000 km regional map (not the whole world),
    /// so the scale tests can check 1 : 4e9 mm over the drawn width by hand.
    fn sheet<'a>(page: (f64, f64), legend: &'a [(u8, u8, u8, String)]) -> Sheet<'a> {
        Sheet {
            page_mm: page,
            title: "Eldmark Reach",
            subtitle: "2026-12-08 · seed 12345",
            map_width_km: 4000.0,
            frame_px: 0,
            world: false,
            legend_title: "Biomes",
            legend,
        }
    }

    /// Protects: the page table. A4/A3/A2/Letter in mm are ISO 216 and ANSI
    /// literals, and landscape swaps the sides; an unknown name is refused.
    #[test]
    fn page_sizes_are_the_standard_ones() {
        assert_eq!(page_mm("a4", false), Some((210.0, 297.0)));
        assert_eq!(page_mm("A3", true), Some((420.0, 297.0)));
        assert_eq!(page_mm("a2", true), Some((594.0, 420.0)));
        assert_eq!(page_mm("letter", false), Some((215.9, 279.4)));
        assert_eq!(page_mm("a5", false), None);
    }

    /// Protects: the width choice. The page's map width at 300 dpi rounded UP to
    /// the export ladder (A4 landscape 277 mm = 3 272 px -> 4 096; A2 landscape
    /// 574 mm = 6 780 px -> 8 192), and the largest rung when none reaches.
    #[test]
    fn ladder_width_rounds_up_to_a_rung() {
        let ladder = [2048, 4096, 8192, 16384, 32768];
        assert_eq!(ladder_width(297.0, &ladder), Some(4096));
        assert_eq!(ladder_width(594.0, &ladder), Some(8192));
        assert_eq!(ladder_width(210.0, &ladder), Some(4096)); // 190 mm = 2 244 px
        assert_eq!(ladder_width(594.0, &[2048]), Some(2048));
        assert_eq!(ladder_width(594.0, &[]), None);
    }

    /// Protects: the SOF reader, against the encoder the export uses: width and
    /// height in the right order, three components; a non-JPEG is refused.
    #[test]
    fn jpeg_size_reads_the_frame_header() {
        assert_eq!(jpeg_size(&jpeg(37, 11)), Some((37, 11, 3)));
        assert_eq!(jpeg_size(b"\x89PNG\r\n"), None);
        assert_eq!(jpeg_size(&[]), None);
    }

    /// Protects: the 1-2-5 rounding and the ratio text the title block prints.
    #[test]
    fn scale_numbers_round_the_printed_way() {
        assert_eq!(nice_floor(737.0), 500.0);
        assert_eq!(nice_floor(199.0), 100.0);
        assert_eq!(nice_floor(2.0), 2.0);
        assert_eq!(nice_floor(0.31), 0.2);
        assert_eq!(ratio_text(14_184_397.0), "14 200 000");
        assert_eq!(ratio_text(950.0), "950");
        assert_eq!(km_text(500.0), "500");
        assert_eq!(km_text(0.2), "0.2");
    }

    /// Protects: the text encoding. Latin-1 passes, typographic dashes and dots
    /// map to WinAnsi codes, anything else is `?` (never dropped silently).
    #[test]
    fn win_ansi_maps_what_it_can() {
        assert_eq!(win_ansi("Élan – x·•"), vec![0xC9, b'l', b'a', b'n', b' ', 0x96, b' ', b'x', 0xB7, 0x95]);
        assert_eq!(win_ansi("Δ"), b"?".to_vec());
    }

    /// Protects: the PDF's structure, read back by a second implementation.
    /// The sheet re-read by `lopdf` (a second PDF implementation): the page's
    /// MediaBox is the A4 landscape size in points, the image XObject is the
    /// JPEG unchanged with its own width and height, and the content stream
    /// carries the title, the scale line, the bar's label and every legend row.
    #[test]
    fn sheet_parses_with_a_second_reader() {
        let lg = legend();
        let pic = jpeg(400, 250);
        let s = sheet(page_mm("a4", true).unwrap(), &lg);
        let out = build(&pic, &s).unwrap();
        let doc = lopdf::Document::load_mem(&out.pdf).expect("lopdf parses the sheet");
        let pages = doc.get_pages();
        assert_eq!(pages.len(), 1);
        let page_id = *pages.values().next().unwrap();
        let page = doc.get_dictionary(page_id).unwrap();
        let mb: Vec<f32> = page.get(b"MediaBox").unwrap().as_array().unwrap().iter().map(|o| o.as_float().unwrap()).collect();
        // 297 x 210 mm = 841.89 x 595.28 pt.
        assert!((mb[2] - 841.89).abs() < 0.01 && (mb[3] - 595.28).abs() < 0.01, "{mb:?}");
        let mut found_image = false;
        for (_, obj) in doc.objects.iter() {
            if let Ok(st) = obj.as_stream() {
                if st.dict.get(b"Subtype").and_then(|o| o.as_name()).ok() == Some(b"Image".as_slice()) {
                    assert_eq!(st.dict.get(b"Width").unwrap().as_i64().unwrap(), 400);
                    assert_eq!(st.dict.get(b"Height").unwrap().as_i64().unwrap(), 250);
                    assert_eq!(st.dict.get(b"Filter").unwrap().as_name().unwrap(), b"DCTDecode");
                    assert_eq!(st.content, pic, "the JPEG is embedded unchanged");
                    found_image = true;
                }
            }
        }
        assert!(found_image, "no image XObject");
        let content = doc.get_page_content(page_id);
        let text = String::from_utf8_lossy(&content);
        for want in ["(Eldmark Reach)", "(Scale 1 : ", "km)", "(Temperate forest)", "(Desert)", "(Ice)", "(Biomes)"] {
            assert!(text.contains(want), "content stream lacks {want}");
        }
    }

    /// Protects: a world name at its longest (48 characters) is printed whole, smaller instead of cut.
    #[test]
    fn the_longest_world_name_is_printed_whole() {
        let lg = legend();
        let name = "Abcdefgh Ijklmnop Qrstuvwx Yzabcdef Ghijklmn Opq";
        assert_eq!(name.len(), 48);
        let mut s = sheet(page_mm("a4", true).unwrap(), &lg);
        s.title = name;
        let out = build(&jpeg(400, 250), &s).unwrap();
        let doc = lopdf::Document::load_mem(&out.pdf).expect("lopdf parses the sheet");
        let content = doc.get_page_content(*doc.get_pages().values().next().unwrap());
        let text = String::from_utf8_lossy(&content);
        assert!(text.contains(&format!("({name})")), "the title is cut");
        assert!(text.contains("/F2 10 Tf"), "the title is not set smaller");
    }

    /// Protects: the scale's arithmetic, against an independent figure: a 4 000 km
    /// world drawn across the A4 landscape map frame (277 mm wide when the
    /// picture is width-limited, 2:1 here) is 1 : 4e9 mm / 277 mm = 1 : 14 440 433,
    /// and the bar is the largest 1-2-5 km not over 60 mm (866 km -> 500 km).
    #[test]
    fn scale_matches_the_drawn_width() {
        let lg = legend();
        let out = build(&jpeg(400, 200), &sheet(page_mm("a4", true).unwrap(), &lg)).unwrap();
        assert!((out.map_mm.0 - 277.0).abs() < 1e-9, "{:?}", out.map_mm);
        assert!((out.scale_denominator - 14_440_433.2).abs() < 1.0, "{}", out.scale_denominator);
        assert_eq!(out.bar_km, 500.0);
        // A tall picture on the same page is height-limited: narrower, so a larger denominator.
        let tall = build(&jpeg(200, 400), &sheet(page_mm("a4", true).unwrap(), &lg)).unwrap();
        assert!(tall.map_mm.0 < 277.0 && tall.scale_denominator > out.scale_denominator);
    }

    /// Protects Ruling LA (a)'s frame on a sheet: the scale is the map's, not the
    /// picture's. A 440 x 220 picture whose map is 400 px with a 20 px frame each
    /// side draws 277 mm wide, so the map is 277 * 400 / 440 = 251.818 mm and the
    /// scale 1 : 4e9 / 251.818 = 1 : 15 884 476.6. A frame that leaves no map is refused.
    #[test]
    fn the_scale_is_measured_across_the_map_not_the_frame() {
        let lg = legend();
        let mut s = sheet(page_mm("a4", true).unwrap(), &lg);
        s.frame_px = 20;
        let out = build(&jpeg(440, 220), &s).unwrap();
        assert!((out.map_mm.0 - 277.0).abs() < 1e-9, "{:?}", out.map_mm);
        assert!((out.scale_denominator - 15_884_476.6).abs() < 1.0, "{}", out.scale_denominator);
        s.frame_px = 220;
        assert!(build(&jpeg(440, 220), &s).is_err(), "a frame as wide as the picture leaves no map");
    }

    /// Protects: the print sheet's symbol rule, against hand arithmetic: an 8 192 x 4 096 map with 13 legend rows on A3
    /// landscape is width-limited at 400 mm (the band is 26 mm, the area 246 mm tall), so 8 192 px over 15.748 in is
    /// 520.2 dpi and the gain is 520.2 / 96 = 5.419; on A4 landscape a 4 096 x 2 620 map is height-limited (159 mm tall,
    /// 248.6 mm wide), 418.5 dpi, gain 4.359.
    #[test]
    fn symbol_gain_keeps_screen_size_on_paper() {
        let a3 = layout(page_mm("a3", true).unwrap(), (8192, 4096), 13).unwrap();
        assert!((a3.mw - 400.0).abs() < 1e-9 && (a3.band_h - 26.0).abs() < 1e-9, "{a3:?}");
        assert!((symbol_gain(8192, a3.mw) - 5.419).abs() < 0.001, "{}", symbol_gain(8192, a3.mw));
        let a4 = layout(page_mm("a4", true).unwrap(), (4096, 2620), 13).unwrap();
        assert!((a4.mh - 159.0).abs() < 1e-9, "{a4:?}");
        assert!((symbol_gain(4096, a4.mw) - 4.359).abs() < 0.001, "{}", symbol_gain(4096, a4.mw));
    }

    /// Protects: the refusals. No PNG passed off as a JPEG, no zero-width world,
    /// no page too small for its margins.
    #[test]
    fn refuses_what_it_cannot_draw() {
        let lg = legend();
        assert!(build(b"not a jpeg", &sheet((210.0, 297.0), &lg)).is_err());
        let mut s = sheet((210.0, 297.0), &lg);
        s.map_width_km = 0.0;
        assert!(build(&jpeg(10, 10), &s).is_err());
        assert!(build(&jpeg(10, 10), &sheet((15.0, 20.0), &lg)).is_err());
        // A one-component (grey) JPEG would be declared DeviceRGB and print wrong: refused.
        let mut grey = Vec::new();
        jpeg_encoder::Encoder::new(&mut grey, 90).encode(&[128u8; 100], 10, 10, jpeg_encoder::ColorType::Luma).unwrap();
        assert_eq!(jpeg_size(&grey), Some((10, 10, 1)));
        assert!(build(&grey, &sheet((210.0, 297.0), &lg)).is_err());
    }
}
