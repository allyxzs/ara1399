//! Deterministic SVG: agents per theme, gold bars on black (gallery plaque style).
use crate::nucleo::themes;
const GOLDS: &[&str] = &["#f6d365","#e8b64c","#d4af37","#c9971f","#f9e08a","#b8860b"];
pub fn chart_svg() -> String {
    let th = themes(); let (w, rowh) = (1020, 34); let h = 100 + th.len() as i32 * rowh;
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#0a0906\"/>\n<rect x=\"14\" y=\"14\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#d4af37\" stroke-width=\"2\"/>\n<text x=\"40\" y=\"52\" fill=\"#f6d365\" font-family=\"Georgia,serif\" font-size=\"25\" font-weight=\"bold\">ARA 13xx — agents per theme / agentes por tema</text>\n", w, h, w, h, w - 28, h - 28);
    for (i, (theme, count)) in th.iter().enumerate() {
        let y = 78 + i as i32 * rowh; let bw = (*count as i32) * 90; let c = GOLDS[i % GOLDS.len()];
        s += &format!("<text x=\"40\" y=\"{}\" fill=\"#f3ead2\" font-family=\"Georgia,serif\" font-size=\"15\">{}</text><rect x=\"400\" y=\"{}\" width=\"{}\" height=\"20\" rx=\"4\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"bold\">{}</text>\n",
            y + 16, theme, y, bw, c, 412 + bw, y + 16, count);
    }
    s += "</svg>\n"; s
}
