use crate::state::DesignState;

/// Generates a crisp, CAD-grade parametric sewing pattern SVG string for both live preview and download.
pub fn build_pattern_svg_string(state: &DesignState) -> String {
    let (bust, waist, hip, scale) = state.size.measurements();
    let sa = if state.show_seam_allowance { 10.0 } else { 0.0 };
    let skirt_h = (150.0 * state.skirt_length).clamp(95.0, 210.0);
    let bw = 82.0 * scale;
    let ww = 60.0 * scale;
    let hw = 92.0 * scale * (0.75 + state.pleat_depth * 0.55);

    let accent = &state.accent_hex;
    let primary = &state.primary_hex;

    let seam_attrs = if state.show_seam_allowance {
        format!(
            r#"stroke="{accent}" stroke-dasharray="5 5" stroke-opacity="0.65" stroke-width="1.2""#
        )
    } else {
        r#"stroke="none""#.to_string()
    };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 920 460" width="100%" height="100%">
  <defs>
    <marker id="arrow" viewBox="0 0 10 10" refX="5" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 10 5 L 0 9 z" fill="{accent}" />
    </marker>
  </defs>

  <!-- Title Block -->
  <text x="28" y="34" fill="{accent}" font-family="Georgia, serif" font-size="18" letter-spacing="2">LUISE LANNE • PATTERN {code}</text>
  <text x="28" y="54" fill="#b9ae9d" font-family="monospace" font-size="11">SIZE {size} | BUST {bust:.0}cm • WAIST {waist:.0}cm • HIP {hip:.0}cm | {fabric}</text>

  <!-- Piece 1: Front Bodice -->
  <g transform="translate(80, 96)">
    <text x="0" y="-12" fill="#f6f0e6" font-family="monospace" font-size="11" letter-spacing="1.5">01 FRONT BODICE (CUT 1 ON FOLD)</text>
    <path d="M {sa_neg} {sa_neg} L {bw_p} {sa_neg} L {bw_p} {b_arm} Q {ww_mid} {b_mid} {ww_p} {b_waist} L {sa_neg} {b_waist} Z" fill="none" {seam_attrs} />
    <path d="M 0 0 L {bw:.1} 0 Q {bw:.1} 52 {bw_arm:.1} 68 L {ww:.1} 152 L 0 152 Z" fill="{primary}" fill-opacity="0.18" stroke="#f6f0e6" stroke-width="1.6" />
    <!-- Bust Dart -->
    <path d="M {dart_l:.1} 152 L {dart_x:.1} 92 L {dart_r:.1} 152" fill="none" stroke="{accent}" stroke-width="1.1" stroke-dasharray="3 3" />
    <!-- Grainline -->
    <line x1="22" y1="24" x2="22" y2="128" stroke="{accent}" stroke-width="1" marker-start="url(#arrow)" marker-end="url(#arrow)" />
    <text x="28" y="78" fill="{accent}" font-family="monospace" font-size="9">GRAINLINE</text>
  </g>

  <!-- Piece 2: Back Bodice -->
  <g transform="translate(275, 96)">
    <text x="0" y="-12" fill="#f6f0e6" font-family="monospace" font-size="11" letter-spacing="1.5">02 BACK BODICE (CUT 2)</text>
    <path d="M {sa_neg} {sa_neg} L {bw_p} {sa_neg} L {bw_p} {b_arm} L {ww_p} {b_waist} L {sa_neg} {b_waist} Z" fill="none" {seam_attrs} />
    <path d="M 0 0 L {bw_b:.1} 0 Q {bw_b:.1} 44 {bw_arm:.1} 62 L {ww:.1} 152 L 0 152 Z" fill="{primary}" fill-opacity="0.15" stroke="#f6f0e6" stroke-width="1.6" />
    <line x1="22" y1="24" x2="22" y2="128" stroke="{accent}" stroke-width="1" marker-start="url(#arrow)" marker-end="url(#arrow)" />
    <text x="28" y="78" fill="{accent}" font-family="monospace" font-size="9">CB ZIP 18cm</text>
  </g>

  <!-- Piece 3: Sculpted Skirt Panel -->
  <g transform="translate(475, 96)">
    <text x="0" y="-12" fill="#f6f0e6" font-family="monospace" font-size="11" letter-spacing="1.5">03 DRAPE SKIRT PANEL (CUT 2 • PLEATS {pleats})</text>
    <path d="M {sa_neg} {sa_neg} L {ww_top_p:.1} {sa_neg} L {hw_p:.1} {sh_p:.1} Q {hw_half:.1} {sh_curve:.1} {sa_neg} {sh_p:.1} Z" fill="none" {seam_attrs} />
    <path d="M 0 0 L {ww_top:.1} 0 L {hw:.1} {skirt_h:.1} Q {hw_half:.1} {skirt_curve:.1} 0 {skirt_h:.1} Z" fill="{primary}" fill-opacity="0.22" stroke="#f6f0e6" stroke-width="1.6" />
    <!-- Pleat Fold Lines -->
    <line x1="{p1:.1}" y1="0" x2="{hp1:.1}" y2="{skirt_h:.1}" stroke="{accent}" stroke-opacity="0.65" stroke-dasharray="6 4" stroke-width="1" />
    <line x1="{p2:.1}" y1="0" x2="{hp2:.1}" y2="{skirt_h:.1}" stroke="{accent}" stroke-opacity="0.65" stroke-dasharray="6 4" stroke-width="1" />
    <line x1="{p3:.1}" y1="0" x2="{hp3:.1}" y2="{skirt_h:.1}" stroke="{accent}" stroke-opacity="0.65" stroke-dasharray="6 4" stroke-width="1" />
    <line x1="18" y1="22" x2="18" y2="{grain_end:.1}" stroke="{accent}" stroke-width="1" marker-start="url(#arrow)" marker-end="url(#arrow)" />
    <text x="24" y="{grain_mid:.1}" fill="{accent}" font-family="monospace" font-size="9">BIAS 45° / {skirt_cm:.0}cm</text>
  </g>

  <!-- Piece 4: Waistband & Collar -->
  <g transform="translate(80, 318)">
    <text x="0" y="-12" fill="#f6f0e6" font-family="monospace" font-size="11" letter-spacing="1.5">04 CONTOUR WAISTBAND (CUT 2 INTERFACED)</text>
    <rect x="0" y="0" width="{wb_w:.1}" height="46" rx="4" fill="{primary}" fill-opacity="0.2" stroke="#f6f0e6" stroke-width="1.6" />
    <line x1="0" y1="23" x2="{wb_w:.1}" y2="23" stroke="{accent}" stroke-dasharray="4 4" stroke-width="1" />
    <text x="16" y="16" fill="{accent}" font-family="monospace" font-size="9.5">LENGTH {waist_len:.1}cm • WIDTH 4.5cm • +1.5cm SEAM</text>
  </g>
</svg>"##,
        code = state.silhouette.code(),
        size = state.size.label(),
        bust = bust,
        waist = waist,
        hip = hip,
        fabric = state.fabric.label().to_uppercase(),
        accent = accent,
        primary = primary,
        seam_attrs = seam_attrs,
        sa_neg = -sa,
        bw_p = bw + sa,
        b_arm = 68.0,
        ww_mid = (bw + ww) * 0.5 + sa,
        b_mid = 108.0,
        ww_p = ww + sa,
        b_waist = 152.0 + sa,
        bw = bw,
        bw_b = bw * 0.94,
        bw_arm = bw * 0.92,
        ww = ww,
        dart_l = ww * 0.38,
        dart_r = ww * 0.68,
        dart_x = ww * 0.53,
        pleats = (state.pleat_depth * 18.0).round() as usize,
        ww_top = ww * 1.15,
        ww_top_p = ww * 1.15 + sa,
        hw = hw * 2.15,
        hw_p = hw * 2.15 + sa,
        hw_half = hw * 1.075,
        skirt_h = skirt_h,
        sh_p = skirt_h + sa,
        skirt_curve = skirt_h + 18.0,
        sh_curve = skirt_h + 18.0 + sa,
        p1 = ww * 0.28,
        p2 = ww * 0.58,
        p3 = ww * 0.88,
        hp1 = hw * 0.55,
        hp2 = hw * 1.12,
        hp3 = hw * 1.65,
        grain_end = (skirt_h - 20.0).max(40.0),
        grain_mid = skirt_h * 0.5,
        skirt_cm = state.skirt_length * 108.0,
        wb_w = 270.0 * scale,
        waist_len = waist + 3.0,
    )
}
