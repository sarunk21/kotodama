# Open-licensed icon/illustration sets for Kotodama vocab cards (concrete nouns, single indigo #234AA0 on light-indigo tile, 48-88px)

Research date: 2026-12-08. The licences, counts and coverage checks below come from official repos/sites fetched in this session. Counts come from the GitHub git-tree API (`git/trees/main?recursive=1`) unless noted otherwise.

## Q1. Which candidate sets are licence-compatible with bundling in an open-source app + APK, and what are the obligations?

### Takeaway
Safe to bundle (permissive, no share-alike): **Microsoft Fluent Emoji (MIT)**, **Google Noto Emoji images (Apache-2.0)**, **Tabler (MIT)**, **Phosphor (MIT)**, **Material Symbols (Apache-2.0)**, **Iconoir (MIT)**. **Twemoji graphics, Font Awesome Free icons, Game-icons and Streamline's open-source sets** are CC-BY (4.0 or 3.0): they need a credit line in About/Settings but have no share-alike. **OpenMoji and Mulberry are CC BY-SA 4.0**: recoloured derivatives must stay CC BY-SA. **ARASAAC (CC BY-NC-SA)** and **Sclera (CC BY-NC 2.0 BE)** are non-commercial. **Irasutoya** is a proprietary free-use licence (21+ items needs payment, redistribution banned), so it does not fit an open-source repo. **Noun Project** is per-icon CC BY or paid royalty-free (its help page could not be fetched).

### Cited Findings
- **Microsoft Fluent Emoji**: MIT License, "Copyright (c) Microsoft Corporation." — [LICENSE](https://raw.githubusercontent.com/microsoft/fluentui-emoji/main/LICENSE)
- **Google Noto Emoji**: fonts are under "SIL Open Font License, version 1.1". Tools and *most* image resources are under Apache License 2.0. Flag images in `third_party/region-flags` are public domain/exempt. The README gives no explicit licence for the monochrome font. — [googlefonts/noto-emoji](https://github.com/googlefonts/noto-emoji)
- **Twemoji (jdecked community fork, maintained after Twitter/X dropped it)**: "Code licensed under the MIT License"; "Graphics licensed under CC-BY 4.0". The project accepts attribution in a README, About section or footer, and for mobile apps a Settings/About section. Latest is v17.0 (Unicode/Emoji 17.0). — [jdecked/twemoji](https://github.com/jdecked/twemoji)
- **OpenMoji**: CC BY-SA 4.0. Suggested credit: "All emojis designed by OpenMoji – the open-source emoji and icon project. License: CC BY-SA 4.0". Adaptations must be distributed under the same licence. "Black" SVG/PNG variants are offered. The fonts are beta/proof-of-concept and not meant for production. — [OpenMoji FAQ](https://openmoji.org/faq/); the licence text is CC BY-SA 4.0 — [LICENSE.txt](https://raw.githubusercontent.com/hfg-gmuend/openmoji/master/LICENSE.txt)
- CC BY-SA 4.0 obligations: credit the creator, keep the notice, link the licence, indicate modifications, and license adapted material under "a Creative Commons license with the same License Elements, this version or later" (or a BY-SA-compatible licence). — [OpenMoji LICENSE.txt](https://raw.githubusercontent.com/hfg-gmuend/openmoji/master/LICENSE.txt)
- **Tabler Icons**: "A set of 6916 free, MIT-licensed, high-quality SVG icons", including a filled version of 1373 icons. — [tabler/tabler-icons](https://github.com/tabler/tabler-icons)
- **Phosphor**: "MIT © Phosphor Icons". — [phosphor-icons/core](https://github.com/phosphor-icons/core)
- **Material Symbols/Icons**: Apache License 2.0, "attribution is appreciated but not required". Symbols come in Outlined/Rounded/Sharp variable fonts with a FILL axis 0–100. The classic Material Icons (Filled/Two-tone etc.) are no longer updated. — [google/material-design-icons](https://github.com/google/material-design-icons)
- **Font Awesome Free**: icons (.svg/.js) are CC BY 4.0, fonts SIL OFL 1.1, code MIT. Attribution is satisfied by the embedded comments in the files, which must not be removed. — [FA Free License](https://fontawesome.com/license/free)
- **Iconoir**: MIT, 1,383 icons, 288 of them also solid (1,671 SVGs). — [iconoir-icons/iconoir](https://github.com/iconoir-icons/iconoir)
- **Streamline**: the open-source sets (Core styles, Guidance, Covid, Nasty, Logos, Typeface) are CC BY 4.0, may be redistributed in software and have no quantity limit. Other free sets (UI Icons Line, Kawaii Emoji, Freemoji) use the proprietary Streamline Free License: 50 icons/25 illustrations per project and no redistribution. Every free asset needs the credit "Free icons from Streamline" with a followed link to streamlinehq.com. Making lookalikes or training AI on the assets is banned. — [Streamline Free License](https://support.streamlinehq.com/licenses/free-license)
- **Game-icons.net**: CC BY 3.0 with a credit like "Icons made by {author}. Available on https://game-icons.net". Monochrome icons, about 4,180 total by my sum of the authors table (Lorc 1,429, Delapouite 2,022, …). The style is inspired by Team Fortress 2/Dungeon Keeper 2 HUDs. — [game-icons.net/about](https://game-icons.net/about.html)
- **ARASAAC**: resources are CC BY-NC-SA, and use "within any product or publication for commercial purposes is therefore excluded". Derivatives need the same licence plus credit to the author/ARASAAC. — [ARASAAC Aula Abierta terms](https://aulaabierta.arasaac.org/en/terms-of-use). The Global Symbols terms broadly say share-alike sets can go into commercial products. That is a third-party summary and does not override ARASAAC's NC clause. — [Global Symbols T&C](https://globalsymbols.com/about/terms-and-conditions?locale=en)
- **Mulberry Symbols**: the official site states CC BY-SA 4.0 (any project, commercial or not, with attribution and share-alike for derived symbols). SVGs are available as a zip. — [mulberrysymbols.org](https://mulberrysymbols.org/). Older releases were widely cited as CC BY-SA 2.0 UK; the current site says 4.0.
- **Sclera**: CC BY-NC 2.0 (Belgium). Credit www.sclera.be. Commercial use needs a written agreement signed by both parties. — [sclera.be copyright](https://www.sclera.be/en/picto/copyright)
- **Irasutoya (いらすとや)**: free for personal and commercial use within the terms, but commercial designs using 21 or more items need a paid arrangement ("素材を21点以上使った商用デザイン"). Redistributing or selling content made mainly from the materials is banned ("素材を主体としたコンテンツ・商品の再配布・販売"). The author keeps copyright ("著作権は放棄しておりません"). The terms do not mention apps. — [Irasutoya terms](https://www.irasutoya.com/p/terms.html)

### Inferences
- Hundreds of nouns means Irasutoya hits the 21-item paid threshold. Shipping its PNGs in a public GitHub repo/APK would also look like the banned "redistribution of materials as the main content". **Exclude it.**
- ARASAAC and Sclera are NC. An open-source repo lets anyone fork it commercially, and NC assets are generally not "open source" (OSI/DFSG). **Exclude them.**
- CC BY-SA (OpenMoji, Mulberry) can be bundled. The recoloured SVGs (an adaptation) must stay CC BY-SA 4.0, which should be stated in `docs/SOURCES.md` next to the existing CC BY-SA content (OpenJLPT/EDRDG). The app code can keep its own licence because the icons are separate works ("aggregation"), though this is a common interpretation, not legal advice. The project already accepts CC BY-SA data, so this is workable, just one more obligation.
- The fewest obligations come from MIT/Apache sets: keep the licence text in an About/Licences screen. CC BY sets add a visible credit line.

### Gaps
- Noun Project licence page returned HTTP 403, so I could not verify the current terms (historically: free use requires CC BY 3.0 attribution per icon/creator, or paid "royalty-free" via subscription; each icon has a different creator, so the style is inconsistent). Treat it as unverified and not recommended.
- Openclipart: not fetched in this session. Historically all uploads are CC0/public domain, but quality and style vary and the site has had long outages. Unverified for 2026.
- Fluent UI System Icons (`microsoft/fluentui-system-icons`, the UI set as opposed to the emoji): not fetched. I believe it is MIT, but that is unverified.
- Licence for the Noto monochrome emoji font is not stated in the README (presumably OFL like the other fonts, unverified).

## Q2. Icon count, style, recolourability (single indigo, currentColor) per set

### Takeaway
For one-colour indigo glyphs of *objects*, the best raw material is **Fluent Emoji High Contrast**: 1,595 emoji as single-fill SVGs (`#212121`), so recolouring is one find/replace to `currentColor`. Next is **OpenMoji Black** (4,570 entries, stroke-only `#000000`, but CC BY-SA), then the UI icon sets (Tabler filled/Phosphor fill/duotone). The UI sets recolour trivially but cover far fewer everyday nouns.

### Comparison table

| Set | SPDX / licence | Obligations | Bundle in OSS repo + APK? | Count (verified) | Styles | Recolour to 1–2 colours | Everyday-noun coverage |
|---|---|---|---|---|---|---|---|
| Microsoft Fluent Emoji | MIT | Keep MIT notice | Yes | 1,595 emoji folders; 3,145 Flat SVGs (incl. skin tones); 1,595 High Contrast SVGs | 3D (PNG), Color, Flat, High Contrast (SVG) | **HC = 1 path, `fill="#212121"`, swap to currentColor/indigo.** Flat is multi-colour (e.g. umbrella has 3 fills), so it needs a duotone remap | Excellent (full Unicode emoji: food, transport, animals, places, weather, objects) |
| Google Noto Emoji (colour SVG) | Apache-2.0 (images); OFL-1.1 (fonts) | Keep NOTICE/licence | Yes | Full Unicode emoji (count not verified) | Colour SVG; monochrome variable font | Colour only, multi-fill. Mono needs font→SVG extraction (font licence unclear) | Excellent |
| Twemoji (jdecked) | CC-BY-4.0 (graphics), MIT (code) | Credit in About/Settings is accepted | Yes | Emoji 17.0 (count not stated) | Flat colour | Multi-colour, needs a remap | Excellent |
| OpenMoji | CC-BY-SA-4.0 | Credit + share-alike on recoloured SVGs | Yes, with SA | 4,570 entries (2,430 people-body, 161 animals-nature, 132 food-drink, 268 objects, 221 travel-places, 445 OpenMoji extras) | Colour & **Black** (outline line-art) | Black SVG = `stroke="#000000"`, `fill="none"`: one swap. Line weight is thin at 48px | Excellent + extras (beyond Unicode) |
| Tabler Icons | MIT | Keep notice | Yes | 6,916 total: 5,543 outline, 1,373 filled | Outline (stroke 2) / filled | Uses currentColor natively | Medium: UI/tech heavy; many nouns outline-only |
| Phosphor | MIT | Keep notice | Yes | 1,512 per weight (fill, duotone, regular… verified in repo) | thin/light/regular/bold/fill/duotone | currentColor; duotone = 2nd layer at opacity 0.2, a natural indigo + light-indigo pair | Medium |
| Material Symbols | Apache-2.0 | None required (attribution appreciated) | Yes | Not verified (several thousand) | Outlined/Rounded/Sharp + FILL axis | currentColor via font or SVG | Medium-good (many food/transport/place glyphs), UI-flavoured |
| Font Awesome Free | CC-BY-4.0 (icons), OFL-1.1, MIT | Keep embedded credit comments | Yes | Not verified | Solid (free), regular subset | currentColor | Medium |
| Iconoir | MIT | Keep notice | Yes | 1,383 regular, 288 solid | Line (mostly) | currentColor | Low-medium |
| Streamline open-source sets | CC-BY-4.0 (only those sets) | "Free icons from Streamline" + followed link | Only the CC BY sets | Not verified | Line/solid (Core) | SVG | Medium; style-clone/AI-training bans |
| Game-icons.net | CC-BY-3.0 | Per-author credit | Yes | ~4,180 (sum of authors table) | Monochrome silhouette, game HUD look | Single colour, easy | Skewed to weapons/fantasy; some animals/food |
| Mulberry Symbols | CC-BY-SA-4.0 (per site) | Credit + SA | Yes, with SA | Not verified | Flat colour AAC, adult-oriented | Multi-colour | Good for everyday AAC nouns |
| ARASAAC | CC-BY-NC-SA (version per terms page) | NC + SA | **No** (NC) | — | Colour AAC | — | Very good, but excluded |
| Sclera | CC-BY-NC-2.0-BE | NC; commercial needs signed agreement | **No** | — | B/W pictograms | — | Excluded |
| Irasutoya | Proprietary free-use terms | 21+ items in a commercial design = paid; no redistribution | **No** | — | Colour raster illustrations | Raster; not recolourable | Excellent for Japan, but excluded |
| Noun Project | CC-BY (per icon) or paid; **unverified** | Per-creator credit | Risky, mixed | — | Mixed creators | Varies | Huge but inconsistent |
| Openclipart | CC0 (historical, **unverified**) | None | Likely | — | Mixed | Varies | Inconsistent |

Sources for the table: see the Q1 citations, plus the counts I derived in-session from the GitHub git-tree API for [tabler-icons](https://github.com/tabler/tabler-icons), [phosphor-icons/core](https://github.com/phosphor-icons/core), [fluentui-emoji](https://github.com/microsoft/fluentui-emoji), and [openmoji data/openmoji.json](https://raw.githubusercontent.com/hfg-gmuend/openmoji/master/data/openmoji.json). Sample SVGs inspected: [Fluent umbrella HC](https://raw.githubusercontent.com/microsoft/fluentui-emoji/main/assets/Umbrella/High%20Contrast/umbrella_high_contrast.svg) (1 × `fill="#212121"`), [Fluent umbrella Flat](https://raw.githubusercontent.com/microsoft/fluentui-emoji/main/assets/Umbrella/Flat/umbrella_flat.svg) (3 colours: #433B6B, #8C5543, #8D65C5), [OpenMoji black 2602](https://raw.githubusercontent.com/hfg-gmuend/openmoji/master/black/svg/2602.svg) (5 × `stroke="#000000"`, `fill="none"`).

### Inferences
- Fluent HC glyphs are drawn on a 32×32 grid as filled silhouettes with interior cut-outs, so they should stay legible at 48–88px in indigo on a light tile. Visual inspection was not done in this session.
- One-colour recolouring loses information in the multi-colour sets (Twemoji/Noto/Fluent Flat). Remapping them to an indigo duotone (dark indigo + mid indigo) would mean per-icon work across hundreds of SVGs, which is not practical.
- OpenMoji Black strokes are thin line-art and may look weak at 48px next to the filled Indigo Ink style. Its CC BY-SA also adds an obligation. Its advantage is the 445 "extras-openmoji" non-Unicode objects.
- Mixing sets (e.g. Fluent HC as the base, Tabler/Phosphor filled for gaps) gives visual inconsistency. Fluent HC alone covers almost all of the test list.

### Gaps
- Material Symbols, Font Awesome Free and Noto counts not verified in-session.
- The Noto `svg/` path check returned 404 (`raw.githubusercontent.com/googlefonts/noto-emoji/main/svg/emoji_u2614.svg`). The repo layout/branch may differ, so the location of Noto's colour SVGs is unverified.

## Q3. Coverage spot-check of the 20 test nouns (best candidates)

### Takeaway
**Fluent Emoji (Flat and High Contrast)** covers all 20: river is approximated by "National park"/"Water wave", and Teacher HC exists under `Default/High Contrast`. Unicode-based sets (OpenMoji, Twemoji, Noto) cover the same via the same codepoints. **Tabler filled** has only about 11/20 as *filled* glyphs (more as outline). **Phosphor fill** covers about 17/20 but has no fruit "apple" (only `apple-logo`), no station and no rice bowl.

### Cited Findings (file existence checked against repo trees)

| Noun | Fluent Emoji (Flat/HC folder) | Tabler filled (F) / outline (O) | Phosphor fill |
|---|---|---|---|
| station | Station ✓ | none (only gas-station, bus-stop O) | none (only charging-station) |
| umbrella | Umbrella ✓ | umbrella F ✓ | umbrella ✓ |
| bicycle | Bicycle ✓ | bike F ✓ | bicycle ✓ |
| apple | Red apple ✓ | apple F ✓ | ✗ (only apple-logo brand) |
| book | Closed book ✓ | book F ✓ | book ✓ |
| mountain | Mountain ✓ | mountain F ✓ | mountains ✓ |
| river | National park / Water wave (approx.) | ripple O (approx.) | waves (approx.) |
| tree | Deciduous tree ✓ | tree O only | tree ✓ |
| rice bowl | Cooked rice ✓ | bowl-chopsticks F ✓ | bowl-food / bowl-steam (approx.) |
| chopsticks | Chopsticks ✓ | via bowl-chopsticks | ✗ |
| train | Train, High-speed train ✓ | train F ✓ | train ✓ |
| shoe | Mans shoe, Running shoe ✓ | shoe O only | sneaker, boot ✓ |
| teacher | Teacher ✓ (Default/HC) | chalkboard-teacher O only | chalkboard-teacher ✓ |
| school | School ✓ | school F ✓ (graduation-cap style) | student / graduation-cap (approx.) |
| dog | Dog ✓ | dog O only | dog ✓ |
| cat | Cat ✓ | cat O only | cat ✓ |
| rain | Cloud with rain ✓ | cloud-rain O only | cloud-rain ✓ |
| money | Yen banknote ✓ | coin-yen F ✓ | money, coins ✓ |
| clock | Mantelpiece clock ✓ | clock F ✓ | clock ✓ |
| telephone | Telephone, Mobile phone ✓ | phone F ✓ | phone ✓ |

Sources: the repo trees of [microsoft/fluentui-emoji](https://github.com/microsoft/fluentui-emoji), [tabler/tabler-icons](https://github.com/tabler/tabler-icons) and [phosphor-icons/core](https://github.com/phosphor-icons/core), fetched via the GitHub API on 2026-12-08. OpenMoji covers these via the standard Unicode codepoints (e.g. 🚉 U+1F689, ☂ U+2602, 🍚 U+1F35A, 🥢 U+1F962, 🧑‍🏫, 🏫, 💴) — [openmoji.json](https://raw.githubusercontent.com/hfg-gmuend/openmoji/master/data/openmoji.json) (only the umbrella file 2602 was checked individually).

### Inferences
- Recommendation: **Fluent Emoji High Contrast (MIT)** as the primary source, recoloured `#212121` → `currentColor` (#234AA0) on a light-indigo tile. It is permissive, single-fill, and has Japan-relevant emoji (🍙 🍱 🍣 🏯 ⛩ 🗾 🎏 🚅 💴). Fallback for nouns with no emoji: **Phosphor fill/duotone (MIT)** or **Tabler filled (MIT)**. Add **OpenMoji** only if the CC BY-SA obligation is accepted for the extras.
- Abstract N5 nouns (e.g. 意味, 時間, 天気) have no good emoji. Expect a non-trivial share of the vocab list to need a text-only or kanji tile, whichever set is chosen.

### Gaps
- Visual legibility at 48px was not rendered/inspected this session.
- Only 20 nouns were checked. Full mapping of the N5 noun list to emoji was not done.
- Coverage of Material Symbols, Noto and Mulberry was not spot-checked.
