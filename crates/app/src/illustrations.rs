//! Line illustrations for empty and milestone states (REDESIGN.md section 5e).
//! Colours come from CSS (`.ill`), so one SVG serves both themes. Sized by the caller.

/// Station name board: first open, data pack installed.
#[allow(dead_code)] // used from phase 3 and 4 screens
pub const ILL_SIGN: &str = r#"<svg class="ill" viewBox="0 0 240 160" aria-hidden="true"><path class="g" d="M8 132H232"/><path class="g" d="M8 124H232" stroke-dasharray="2 6"/><path d="M60 96V132M180 96V132"/><rect class="w" x="24" y="24" width="192" height="72" rx="6"/><path class="s" d="M24 78H216V90a6 6 0 0 1-6 6H30a6 6 0 0 1-6-6Z"/><circle cx="44" cy="44" r="10"/><text x="44" y="47.5" font-size="9" font-weight="700" text-anchor="middle">N5</text><text x="124" y="56" font-size="24" font-weight="700" text-anchor="middle">ことだま</text><text x="124" y="70" font-size="10" text-anchor="middle">kotodama</text><path d="M42 87H33M36.5 83.5L33 87L36.5 90.5" style="stroke:var(--on-primary)"/><text class="t-in" x="46" y="91" font-size="10">かな</text><text class="t-in" x="194" y="91" font-size="10" text-anchor="end">かんじ</text><path d="M198 87H207M203.5 83.5L207 87L203.5 90.5" style="stroke:var(--on-primary)"/></svg>"#;

/// Empty rail: no data yet.
#[allow(dead_code)] // used from phase 3 and 4 screens
pub const ILL_RAIL: &str = r#"<svg class="ill" viewBox="0 0 240 160" aria-hidden="true"><path class="g" d="M32 84H208"/><path d="M68.1 146H171.9"/><path d="M77.7 132H162.3"/><path d="M85.9 120H154.1"/><path d="M92.7 110H147.3"/><path d="M98.2 102H141.8"/><path d="M103.0 95H137.0"/><path d="M107.1 89H132.9"/><path d="M70 152L112 84M170 152L128 84"/><path d="M84 0V16M156 0V16"/><rect class="f" x="60" y="16" width="120" height="44" rx="4"/><path d="M72 31H128M72 45H112" stroke-dasharray="6 5"/><text x="168" y="35" font-size="11" text-anchor="end">--:--</text><text x="168" y="49" font-size="11" text-anchor="end">--</text></svg>"#;

/// Ticket without destination: unreadable file.
#[allow(dead_code)] // used from phase 3 and 4 screens
pub const ILL_TICKET: &str = r#"<svg class="ill" viewBox="0 0 240 160" aria-hidden="true"><g transform="rotate(-6 120 80)"><rect class="w" x="48" y="42" width="144" height="76" rx="6"/><path class="g" d="M152 42V118" stroke-dasharray="3 5"/><text x="64" y="74" font-size="18" font-weight="700">えき</text><path d="M106 68H130M124 62L130 68L124 74"/><text x="140" y="74" font-size="18" font-weight="700" text-anchor="middle">?</text><path class="g" d="M64 92H132M64 102H108"/><circle class="f" cx="172" cy="62" r="5"/></g><circle class="f" cx="176" cy="108" r="20" fill-opacity=".85"/><path class="w" d="M188.5 123.5l3-3 15 15a2.1 2.1 0 0 1-3 3z"/></svg>"#;

/// Arriving train: finished with no mistakes.
#[allow(dead_code)] // used from phase 3 and 4 screens
pub const ILL_TRAIN: &str = r#"<svg class="ill" viewBox="0 0 240 160" aria-hidden="true"><path d="M56 0V14"/><circle class="w" cx="56" cy="30" r="16"/><path d="M56 30V20M56 30L63 34"/><path class="g" d="M8 122H232"/><path class="w" d="M232 56H118C102 56 92 66 90 80L88 104C88 112 92 118 100 118H232Z"/><path class="s" d="M89 96H232V102H88.5Z"/><path class="f" d="M100 68H116V88H96Z"/><rect class="f" x="128" y="66" width="24" height="20" rx="3"/><rect class="f" x="160" y="66" width="24" height="20" rx="3"/><rect x="198" y="62" width="22" height="50" rx="2"/><path d="M209 62V112"/><circle class="w" cx="118" cy="120" r="5"/><circle class="w" cx="140" cy="120" r="5"/><circle class="w" cx="186" cy="120" r="5"/><rect class="f" x="8" y="126" width="224" height="16" rx="2"/><path class="g" d="M16 134H224" stroke-dasharray="2 6"/></svg>"#;

/// Open notebook: write your own story.
#[allow(dead_code)] // used from phase 3 and 4 screens
pub const ILL_BOOK: &str = r#"<svg class="ill" viewBox="0 0 240 160" aria-hidden="true"><path class="w" d="M40 50L120 58V138L40 130Z"/><path class="w" d="M120 58L200 50V130L120 138Z"/><text x="80" y="108" font-size="40" text-anchor="middle" fill-opacity=".35">言</text><path class="g" d="M132 76L188 71M132 90L188 85M132 104L176 100M132 118L168 115"/><path class="s" d="M161.3 106.2L207.3 36.2L200.7 31.8L154.7 101.8Z"/><path class="w" d="M154.7 101.8L161.3 106.2L151 116Z"/></svg>"#;
