#!/usr/bin/env node
/**
 * Kotodama Design System & 9-Screen Prototype Generator for FigCraft 0.18.1
 * Zero runtime dependencies. Outputs a FigCraft CLI script JSON and validates
 * WCAG 2.1 contrast ratios + mobile safe-area layout constraints.
 *
 * Usage:
 *   node design/build-figcraft.js
 *   "C:\Program Files\ArtCraft\FigCraft\figcraft-cli.exe" run "%TEMP%\kotodama-figcraft-script.json"
 */

'use strict';

const fs = require('fs');
const os = require('os');
const path = require('path');

// ---------------------------------------------------------------------------
// 1. Design Tokens (Indigo Ink — Indigo Terang + Indigo Gelap, v0.5.0 Final)
// ---------------------------------------------------------------------------

const TOKENS = {
  washi: {
    'bg/canvas': '#F4F6FA',
    'bg/surface': '#FFFFFF',
    'bg/surface-alt': '#E8EDF5',
    'text/ink': '#111827',
    'text/muted': '#526077',
    'accent/primary': '#2B57B8',
    'accent/on-primary': '#FFFFFF',
    'accent/text': '#234AA0',
    'accent/indicator': '#3666CF',
    'border/subtle': '#DCE3EE',
    'status/success': '#1E7A56',
    'status/success-bg': '#E4F4ED',
    'status/success-text': '#14533A',
    'status/error': '#C63636',
    'status/error-bg': '#FBEAEA',
    'status/error-text': '#8F1F1F',
  },
  dusk: {
    'bg/canvas': '#0E131D',
    'bg/surface': '#161E2E',
    'bg/surface-alt': '#202B40',
    'text/ink': '#F1F5FB',
    'text/muted': '#96A6C0',
    'accent/primary': '#3D6EE6',
    'accent/on-primary': '#FFFFFF',
    'accent/text': '#8AB0FF',
    'accent/indicator': '#6B9BFF',
    'border/subtle': '#26334B',
    'status/success': '#2FA372',
    'status/success-bg': '#132B23',
    'status/success-text': '#7BE0B3',
    'status/error': '#E05252',
    'status/error-bg': '#2D171A',
    'status/error-text': '#FFA0A0',
  },
};

const C = TOKENS.washi;

const SAFE = {
  width: 390,
  height: 844,
  top: 48,
  appBar: 56,
  bottomNav: 64,
  bottom: 34,
  gutter: 20,
  contentW: 350, // 390 - 20*2
  contentTop: 104, // 48 + 56
  contentBottomWithNav: 746, // 844 - 34 - 64
  contentBottomNoNav: 810, // 844 - 34
  minTouch: 44,
};

const FONT_UI = 'Inter';
const FONT_JP = 'Yu Gothic UI';

// ---------------------------------------------------------------------------
// 2. WCAG 2.1 Contrast Verification (Automated Gate)
// ---------------------------------------------------------------------------

function hexToRgb(hex) {
  const clean = hex.replace('#', '');
  return [
    parseInt(clean.slice(0, 2), 16) / 255,
    parseInt(clean.slice(2, 4), 16) / 255,
    parseInt(clean.slice(4, 6), 16) / 255,
  ];
}

function luminance(hex) {
  const [r, g, b] = hexToRgb(hex).map((c) =>
    c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4)
  );
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrastRatio(fg, bg) {
  const l1 = luminance(fg);
  const l2 = luminance(bg);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

const CONTRAST_CHECKS = [
  ['text/ink', 'bg/canvas', 7.0, 'AAA'],
  ['text/ink', 'bg/surface', 7.0, 'AAA'],
  ['text/muted', 'bg/canvas', 4.5, 'AA'],
  ['text/muted', 'bg/surface', 4.5, 'AA'],
  ['accent/text', 'bg/canvas', 4.5, 'AA'],
  ['accent/text', 'bg/surface', 4.5, 'AA'],
  ['accent/text', 'bg/surface-alt', 4.5, 'AA'],
  ['accent/on-primary', 'accent/primary', 4.5, 'AA'],
  ['status/success-text', 'status/success-bg', 4.5, 'AA'],
  ['status/error-text', 'status/error-bg', 4.5, 'AA'],
  ['accent/indicator', 'bg/canvas', 3.0, 'UI/Non-text'],
];

function runContrastAudit() {
  const report = [];
  let failed = 0;
  for (const mode of ['washi', 'dusk']) {
    const palette = TOKENS[mode];
    for (const [fgKey, bgKey, minRatio, level] of CONTRAST_CHECKS) {
      const ratio = contrastRatio(palette[fgKey], palette[bgKey]);
      const ok = ratio >= minRatio;
      if (!ok) failed++;
      report.push({
        mode,
        fgKey,
        bgKey,
        fg: palette[fgKey],
        bg: palette[bgKey],
        ratio: Number(ratio.toFixed(2)),
        minRatio,
        level,
        ok,
      });
    }
  }
  if (failed > 0) {
    console.error('WCAG CONTRAST AUDIT FAILED:');
    for (const r of report.filter((x) => !x.ok)) {
      console.error(
        `  [${r.mode}] ${r.fgKey} (${r.fg}) on ${r.bgKey} (${r.bg}) = ${r.ratio}:1 < ${r.minRatio}:1`
      );
    }
    process.exit(1);
  }
  return report;
}

// ---------------------------------------------------------------------------
// 3. Clean 24x24 Outline Vector Icon Paths (Lucide-style, 1.8px stroke)
// ---------------------------------------------------------------------------

const ICONS = {
  'Icon/Home':
    'M3 10.5L12 3L21 10.5V20A1 1 0 0 1 20 21H15V14H9V21H4A1 1 0 0 1 3 20Z',
  'Icon/BookOpen':
    'M2 5H8A4 4 0 0 1 12 9V20A3 3 0 0 0 9 17H2ZM22 5H16A4 4 0 0 0 12 9V20A3 3 0 0 1 15 17H22Z',
  'Icon/Settings':
    'M12 8.5A3.5 3.5 0 1 0 12 15.5A3.5 3.5 0 1 0 12 8.5ZM12 2V4.5M12 19.5V22M4.93 4.93L6.7 6.7M17.3 17.3L19.07 19.07M2 12H4.5M19.5 12H22M4.93 19.07L6.7 17.3M17.3 6.7L19.07 4.93',
  'Icon/ArrowLeft': 'M19 12H5M12 19L5 12L12 5',
  'Icon/X': 'M18 6L6 18M6 6L18 18',
  'Icon/CheckCircle':
    'M12 22A10 10 0 1 0 12 2A10 10 0 1 0 12 22ZM8.5 12.5L11 15L15.5 9.5',
  'Icon/XCircle':
    'M12 22A10 10 0 1 0 12 2A10 10 0 1 0 12 22ZM15 9L9 15M9 9L15 15',
  'Icon/Flame':
    'M12 2C12 2 7 7.2 7 12.5A5 5 0 0 0 17 12.5C17 9.8 15.5 7.5 14 6C14 8 12.8 9.2 11.5 9.2C11.5 7.2 12 4.5 12 2Z',
  'Icon/Search': 'M11 19A8 8 0 1 0 11 3A8 8 0 1 0 11 19ZM21 21L16.65 16.65',
  'Icon/ChevronRight': 'M9 6L15 12L9 18',
  'Icon/Upload':
    'M21 15V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V15M17 8L12 3L7 8M12 3V15',
  'Icon/AlertTriangle':
    'M10.29 3.86L1.82 18A2 2 0 0 0 3.53 21H20.47A2 2 0 0 0 22.18 18L13.71 3.86A2 2 0 0 0 10.29 3.86ZM12 9V13M12 17H12.01',
};

// ---------------------------------------------------------------------------
// 4. Script Builder & Safe-Layout Audit Tracker
// ---------------------------------------------------------------------------

const steps = [];
let seq = 0;
const interactiveChecks = [];

function nextId(prefix = 'n') {
  seq += 1;
  return `${prefix}_${seq}`;
}

function ref(asName) {
  return { $ref: asName };
}

function cmd(command, params, asName) {
  const as = asName || nextId('s');
  steps.push({ command, params, as });
  return as;
}

function trackTouchTarget(screenName, label, x, y, w, h) {
  interactiveChecks.push({ screenName, label, x, y, w, h });
}

function runSafeLayoutAudit() {
  const errors = [];
  for (const t of interactiveChecks) {
    if (t.w < SAFE.minTouch || t.h < SAFE.minTouch) {
      errors.push(
        `[${t.screenName}] Touch target "${t.label}" terlalu kecil: ${t.w}x${t.h} (min ${SAFE.minTouch}x${SAFE.minTouch})`
      );
    }
    if (t.y < SAFE.top) {
      errors.push(
        `[${t.screenName}] "${t.label}" masuk Top Safe Area: y=${t.y} < ${SAFE.top}`
      );
    }
    if (t.y + t.h > SAFE.height - SAFE.bottom) {
      errors.push(
        `[${t.screenName}] "${t.label}" masuk Bottom Safe Area: bottom=${t.y + t.h} > ${SAFE.height - SAFE.bottom}`
      );
    }
  }
  if (errors.length > 0) {
    console.error('SAFE LAYOUT AUDIT FAILED:');
    for (const e of errors) console.error('  ' + e);
    process.exit(1);
  }
}

// ---------------------------------------------------------------------------
// 5. Drawing Primitives
// ---------------------------------------------------------------------------

function makeFrame({ parent, x, y, w, h, name, fill, stroke, radius, clip = true }, asName) {
  const props = {};
  if (fill !== undefined) props.fill = fill;
  if (stroke !== undefined) {
    props.stroke = stroke;
    props.strokeWeight = 1;
    props.strokeAlign = 'inside';
  }
  if (radius !== undefined) props.cornerRadius = radius;
  if (clip !== undefined) props.clip = clip;
  return cmd(
    'frame.create',
    {
      ...(parent ? { parent: ref(parent) } : {}),
      x,
      y,
      width: w,
      height: h,
      name,
      props,
      select: false,
    },
    asName
  );
}

function makeRect({ parent, x, y, w, h, name, fill, stroke, strokeWeight = 1, radius, opacity }, asName) {
  const props = {};
  if (fill !== undefined) props.fill = fill;
  if (stroke !== undefined) {
    props.stroke = stroke;
    props.strokeWeight = strokeWeight;
    props.strokeAlign = 'inside';
  }
  if (radius !== undefined) props.cornerRadius = radius;
  if (opacity !== undefined) props.opacity = opacity;
  return cmd(
    'shape.rectangle',
    {
      parent: ref(parent),
      x,
      y,
      width: w,
      height: h,
      name: name || 'Rect',
      props,
      select: false,
    },
    asName
  );
}

function makeEllipse({ parent, x, y, w, h, name, fill, stroke, strokeWeight = 1, dashes }, asName) {
  const props = {};
  if (fill !== undefined) props.fill = fill;
  if (stroke !== undefined) {
    props.stroke = stroke;
    props.strokeWeight = strokeWeight;
  }
  if (dashes) props.dashes = dashes;
  return cmd(
    'shape.ellipse',
    {
      parent: ref(parent),
      x,
      y,
      width: w,
      height: h,
      name: name || 'Ellipse',
      props,
      select: false,
    },
    asName
  );
}

function makeText({
  parent,
  text,
  x,
  y,
  w,
  size = 15,
  weight = 'Regular',
  family = FONT_UI,
  color = C['text/ink'],
  align = 'left',
  lineHeight,
  name,
}, asName) {
  const props = {
    fontFamily: family,
    fontStyle: weight,
    fontSize: size,
    fill: color,
    textAlign: align,
  };
  if (lineHeight) props.lineHeight = lineHeight;
  if (w) props.textAutoResize = 'height';
  return cmd(
    'text.create',
    {
      parent: ref(parent),
      text,
      x,
      y,
      ...(w ? { width: w } : {}),
      name: name || text.slice(0, 28),
      props,
      select: false,
    },
    asName
  );
}

function makeIcon({ parent, iconName, x, y, size = 20, color = C['text/ink'], strokeWeight = 1.8 }) {
  const svgPath = ICONS[iconName];
  if (!svgPath) throw new Error(`Unknown icon: ${iconName}`);
  const isNarrow = iconName === 'Icon/ChevronRight';
  const dim = isNarrow
    ? { x: x + Math.round(size * 0.25), y: y + Math.round(size * 0.12), height: Math.round(size * 0.76) }
    : { x, y, width: size, height: size };
  return cmd('vector.create', {
    parent: ref(parent),
    path: svgPath,
    ...dim,
    name: iconName,
    props: {
      fill: 'none',
      stroke: color,
      strokeWeight,
      strokeCap: 'round',
      strokeJoin: 'round',
    },
    select: false,
  });
}

// ---------------------------------------------------------------------------
// 6. Reusable Mobile UI Builders
// ---------------------------------------------------------------------------

function addStatusBar(screen, screenName) {
  // Subtle status bar indicators inside Top Safe Area (non-interactive!)
  makeText({
    parent: screen,
    text: '9:41',
    x: 24,
    y: 16,
    size: 12,
    weight: 'SemiBold',
    color: C['text/muted'],
    name: 'Status/Time',
  });
  // Minimal battery/signal pill on right
  makeRect({
    parent: screen,
    x: 340,
    y: 19,
    w: 22,
    h: 10,
    radius: 3,
    fill: 'none',
    stroke: C['text/muted'],
    name: 'Status/Battery',
  });
  makeRect({
    parent: screen,
    x: 342,
    y: 21,
    w: 15,
    h: 6,
    radius: 1.5,
    fill: C['text/muted'],
    name: 'Status/BatteryFill',
  });
  // Bottom home indicator inside Bottom Safe Area (non-interactive!)
  makeRect({
    parent: screen,
    x: 131,
    y: 826,
    w: 128,
    h: 4,
    radius: 999,
    fill: C['border/subtle'],
    name: `${screenName}/HomeIndicator`,
  });
}

function addAppBar(screen, screenName, { title, leftIcon, rightBadge, leftTargetAs }) {
  // AppBar sits at y = 48..104 (height 56)
  let leftBtn = null;
  if (leftIcon) {
    leftBtn = makeFrame(
      {
        parent: screen,
        x: 12,
        y: 54,
        w: 44,
        h: 44,
        name: `${screenName}/BackOrClose`,
        fill: 'none',
        radius: 10,
      },
      leftTargetAs
    );
    trackTouchTarget(screenName, `AppBar:${leftIcon}`, 12, 54, 44, 44);
    makeIcon({
      parent: leftBtn,
      iconName: leftIcon,
      x: 13,
      y: 13,
      size: 16,
      color: C['text/ink'],
    });
  }
  makeText({
    parent: screen,
    text: title,
    x: leftIcon ? 62 : 20,
    y: 63,
    w: rightBadge ? 190 : 280,
    size: 20,
    weight: 'SemiBold',
    color: C['text/ink'],
    name: `${screenName}/Title`,
  });
  if (rightBadge) {
    const badgeW = Math.max(72, rightBadge.length * 7.2 + 20);
    const bx = 370 - badgeW;
    const badge = makeFrame({
      parent: screen,
      x: bx,
      y: 63,
      w: badgeW,
      h: 26,
      name: `${screenName}/Badge`,
      fill: C['bg/surface-alt'],
      radius: 999,
    });
    makeText({
      parent: badge,
      text: rightBadge,
      x: 0,
      y: 5,
      w: badgeW,
      size: 11,
      weight: 'SemiBold',
      color: C['text/muted'],
      align: 'center',
    });
  }
  return leftBtn;
}

function addBottomNav(screen, screenName, activeTab) {
  // Bottom Nav sits at y = 746..810 (height 64) above 34px bottom safe area
  const nav = makeFrame({
    parent: screen,
    x: 0,
    y: 746,
    w: 390,
    h: 64,
    name: `${screenName}/BottomNav`,
    fill: C['bg/surface'],
  });
  makeRect({
    parent: nav,
    x: 0,
    y: 0,
    w: 390,
    h: 1,
    fill: C['border/subtle'],
    name: 'Nav/TopDivider',
  });

  const tabs = [
    { key: 'home', label: 'Beranda', icon: 'Icon/Home', x: 15 },
    { key: 'browse', label: 'Telusuri', icon: 'Icon/BookOpen', x: 135 },
    { key: 'settings', label: 'Pengaturan', icon: 'Icon/Settings', x: 255 },
  ];
  const refs = {};
  for (const t of tabs) {
    const isActive = t.key === activeTab;
    const col = isActive ? C['accent/text'] : C['text/muted'];
    const tabBox = makeFrame({
      parent: nav,
      x: t.x,
      y: 4,
      w: 120,
      h: 56,
      name: `Nav/${t.label}`,
      fill: 'none',
      radius: 10,
    });
    trackTouchTarget(screenName, `Nav:${t.label}`, t.x, 750, 120, 56);
    makeIcon({
      parent: tabBox,
      iconName: t.icon,
      x: 50,
      y: 8,
      size: 20,
      color: col,
      strokeWeight: isActive ? 2.1 : 1.7,
    });
    makeText({
      parent: tabBox,
      text: t.label,
      x: 0,
      y: 33,
      w: 120,
      size: 11,
      weight: isActive ? 'SemiBold' : 'Medium',
      color: col,
      align: 'center',
    });
    if (isActive) {
      makeRect({
        parent: tabBox,
        x: 48,
        y: 50,
        w: 24,
        h: 3,
        radius: 999,
        fill: C['accent/indicator'],
        name: 'Nav/ActiveBar',
      });
    }
    refs[t.key] = tabBox;
  }
  return refs;
}

function addButton(parent, screenName, { label, x, y, w = 350, h = 52, variant = 'primary' }, asName) {
  const styles = {
    primary: { fill: C['accent/primary'], stroke: undefined, text: C['accent/on-primary'] },
    secondary: { fill: C['bg/surface'], stroke: C['border/subtle'], text: C['text/ink'] },
    ghost: { fill: 'none', stroke: undefined, text: C['accent/text'] },
    destructive: { fill: C['status/error'], stroke: undefined, text: C['accent/on-primary'] },
  };
  const st = styles[variant];
  const btn = makeFrame(
    {
      parent,
      x,
      y,
      w,
      h,
      name: `Button/${variant}/${label}`,
      fill: st.fill,
      stroke: st.stroke,
      radius: 10,
    },
    asName
  );
  if (screenName) trackTouchTarget(screenName, `Btn:${label}`, x, y, w, h);
  makeText({
    parent: btn,
    text: label,
    x: 12,
    y: Math.round((h - 20) / 2),
    w: w - 24,
    size: 15,
    weight: 'SemiBold',
    color: st.text,
    align: 'center',
  });
  return btn;
}

function addStageDots(parent, x, y, stage, labelText) {
  // Renders "Belajar · ●●○○○" with crisp vector dots
  makeText({
    parent,
    text: labelText,
    x,
    y,
    size: 11,
    weight: 'Medium',
    color: stage >= 3 ? C['status/success-text'] : C['text/muted'],
  });
  const dotStartX = x + labelText.length * 6.3 + 8;
  for (let i = 0; i < 5; i++) {
    makeEllipse({
      parent,
      x: dotStartX + i * 9,
      y: y + 4,
      w: 6,
      h: 6,
      fill:
        i < stage
          ? stage >= 3
            ? C['status/success']
            : C['accent/indicator']
          : C['border/subtle'],
      name: `Dot_${i + 1}`,
    });
  }
}

function addPitchAccent(parent, x, y, morae) {
  // morae: [{ text: 'が', high: false, drop: false }, ...]
  let curX = x;
  for (const m of morae) {
    const mw = m.text.length > 1 ? 26 : 18;
    if (m.high) {
      makeRect({
        parent,
        x: curX,
        y,
        w: mw,
        h: 2,
        fill: C['accent/indicator'],
        name: 'Pitch/Top',
      });
    }
    if (m.drop) {
      makeRect({
        parent,
        x: curX + mw - 2,
        y,
        w: 2,
        h: 14,
        fill: C['accent/indicator'],
        name: 'Pitch/Drop',
      });
    }
    makeText({
      parent,
      text: m.text,
      x: curX,
      y: y + 3,
      w: mw,
      size: 13,
      weight: 'Medium',
      family: FONT_JP,
      color: C['text/ink'],
      align: 'center',
    });
    curX += mw + 1;
  }
}

// ---------------------------------------------------------------------------
// 7. Build Document
// ---------------------------------------------------------------------------

const contrastReport = runContrastAudit();

const outFilePath = path.resolve(__dirname, 'kotodama.figcraft');

cmd('file.new', { name: 'Kotodama — Design System & Prototype' });
cmd('page.rename', { id: 1, name: 'Design System' });
cmd('page.setBackground', { id: 1, color: '#E5E0D6' });

const screensPage = cmd('page.add', { name: 'Screens' }, 'screensPage');
cmd('page.setBackground', { id: ref(screensPage), color: '#E5E0D6' });

// --- Variable Collections ---
const colColor = cmd(
  'variable.createCollection',
  { name: 'Color', modes: ['Washi Soft', 'Warm Dusk'] },
  'colColor'
);
for (const tokenName of Object.keys(TOKENS.washi)) {
  cmd('variable.create', {
    collection: ref(colColor),
    name: tokenName,
    type: 'color',
    values: {
      'Washi Soft': TOKENS.washi[tokenName],
      'Warm Dusk': TOKENS.dusk[tokenName],
    },
  });
}

const colSpace = cmd('variable.createCollection', { name: 'Space', modes: ['Default'] }, 'colSpace');
for (const [k, v] of Object.entries({ xs: 4, sm: 8, md: 12, lg: 16, gutter: 20, xl: 24, '2xl': 32, '3xl': 48 })) {
  cmd('variable.create', { collection: ref(colSpace), name: `space/${k}`, type: 'number', value: v });
}

const colRadius = cmd('variable.createCollection', { name: 'Radius', modes: ['Default'] }, 'colRadius');
for (const [k, v] of Object.entries({ sm: 6, md: 10, lg: 14, pill: 999 })) {
  cmd('variable.create', { collection: ref(colRadius), name: `radius/${k}`, type: 'number', value: v });
}

const colSafe = cmd('variable.createCollection', { name: 'SafeArea', modes: ['Mobile 390x844'] }, 'colSafe');
for (const [k, v] of Object.entries({ top: 48, appBar: 56, bottomNav: 64, bottom: 34, gutter: 20, minTouch: 44 })) {
  cmd('variable.create', { collection: ref(colSafe), name: `safe/${k}`, type: 'number', value: v });
}

// ===========================================================================
// PAGE 1: DESIGN SYSTEM
// ===========================================================================
cmd('page.select', { id: 1 });

// --- Artboard DS-01: Tokens & Typography ---
const ds01 = makeFrame({
  x: 0,
  y: 0,
  w: 1120,
  h: 1060,
  name: 'DS-01 Tokens & Typography',
  fill: C['bg/canvas'],
  radius: 16,
});

makeText({
  parent: ds01,
  text: 'KOTODAMA DESIGN SYSTEM',
  x: 40,
  y: 36,
  size: 12,
  weight: 'SemiBold',
  color: C['accent/text'],
});
makeText({
  parent: ds01,
  text: 'Palet Seimbang (Washi Soft & Warm Dusk) + Tipografi',
  x: 40,
  y: 56,
  size: 26,
  weight: 'Bold',
  color: C['text/ink'],
});
makeText({
  parent: ds01,
  text: 'Dirancang tanpa putih silau (#FFFFFF) dan tanpa hitam pekat (#000000). Seluruh pasangan teks lulus WCAG AA/AAA.',
  x: 40,
  y: 92,
  w: 880,
  size: 14,
  color: C['text/muted'],
});

// Swatch rows for Washi Soft & Warm Dusk
const swatchKeys = Object.keys(TOKENS.washi);
function drawPaletteSection(title, palette, startY, cardBg, labelCol, mutedCol) {
  const box = makeFrame({
    parent: ds01,
    x: 40,
    y: startY,
    w: 1040,
    h: 250,
    name: `Palette/${title}`,
    fill: cardBg,
    stroke: palette['border/subtle'],
    radius: 14,
  });
  makeText({
    parent: box,
    text: title,
    x: 20,
    y: 16,
    size: 15,
    weight: 'SemiBold',
    color: labelCol,
  });
  swatchKeys.forEach((key, idx) => {
    const col = idx % 8;
    const row = Math.floor(idx / 8);
    const sx = 20 + col * 126;
    const sy = 50 + row * 94;
    makeRect({
      parent: box,
      x: sx,
      y: sy,
      w: 114,
      h: 46,
      radius: 8,
      fill: palette[key],
      stroke: palette['border/subtle'],
      name: `Swatch/${key}`,
    });
    makeText({
      parent: box,
      text: key,
      x: sx,
      y: sy + 52,
      w: 114,
      size: 10,
      weight: 'SemiBold',
      color: labelCol,
    });
    makeText({
      parent: box,
      text: palette[key],
      x: sx,
      y: sy + 67,
      w: 114,
      size: 10,
      color: mutedCol,
    });
  });
}

drawPaletteSection(
  'Mode 1: Washi Soft (Default — Low-Glare Light)',
  TOKENS.washi,
  132,
  TOKENS.washi['bg/surface'],
  TOKENS.washi['text/ink'],
  TOKENS.washi['text/muted']
);
drawPaletteSection(
  'Mode 2: Warm Dusk (Mid-Dark — Tanpa Hitam Pekat)',
  TOKENS.dusk,
  402,
  TOKENS.dusk['bg/canvas'],
  TOKENS.dusk['text/ink'],
  TOKENS.dusk['text/muted']
);

// Typography specimen card
const typoBox = makeFrame({
  parent: ds01,
  x: 40,
  y: 676,
  w: 1040,
  h: 344,
  name: 'Typography Specimen',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({
  parent: typoBox,
  text: 'Tipografi — Inter (UI Latin) + Font Sistem Jepang (Q-02)',
  x: 24,
  y: 20,
  size: 16,
  weight: 'SemiBold',
  color: C['text/ink'],
});

// Left side: Hero JP + ruby + pitch accent
makeText({
  parent: typoBox,
  text: 'がくせい',
  x: 24,
  y: 66,
  w: 220,
  size: 16,
  weight: 'Medium',
  family: FONT_JP,
  color: C['text/muted'],
  align: 'center',
});
makeText({
  parent: typoBox,
  text: '学生',
  x: 24,
  y: 90,
  w: 220,
  size: 72,
  weight: 'Bold',
  family: FONT_JP,
  color: C['text/ink'],
  align: 'center',
});
makeText({
  parent: typoBox,
  text: 'Hero Kanji/Kana · 64–72 px · Bold',
  x: 24,
  y: 190,
  w: 220,
  size: 12,
  color: C['text/muted'],
  align: 'center',
});
addPitchAccent(typoBox, 94, 224, [
  { text: 'が', high: false },
  { text: 'く', high: true },
  { text: 'せ', high: true },
  { text: 'い', high: true },
]);
makeText({
  parent: typoBox,
  text: 'Pitch Accent (Umpan Balik & Detail)',
  x: 24,
  y: 256,
  w: 220,
  size: 11,
  color: C['text/muted'],
  align: 'center',
});

// Right side: Type scale list
const typeRows = [
  ['Display / Angka Stat', '32 px Bold', 32, 'Bold', '14 Kartu Due'],
  ['Judul Layar', '20 px SemiBold', 20, 'SemiBold', 'Telusuri Kartu N5 & N4'],
  ['Body Utama', '16 px Regular', 16, 'Regular', 'Pak / Bu / Mas / Mbak ~ (panggilan sopan)'],
  ['Body Kecil / Romaji', '14 px Medium', 14, 'Medium', 'gakusei · Pelajaran 06 わたしは リンです'],
  ['Label & Badge', '11–12 px SemiBold', 12, 'SemiBold', 'KOTOBA · N5 · NTJ · DIKUASAI'],
];
typeRows.forEach(([role, spec, sz, wt, sample], i) => {
  const ry = 66 + i * 52;
  makeText({ parent: typoBox, text: role, x: 290, y: ry + 4, w: 180, size: 12, weight: 'SemiBold', color: C['accent/text'] });
  makeText({ parent: typoBox, text: spec, x: 290, y: ry + 21, w: 180, size: 11, color: C['text/muted'] });
  makeText({ parent: typoBox, text: sample, x: 486, y: ry + (sz > 24 ? -2 : 6), w: 520, size: Math.min(sz, 24), weight: wt, color: C['text/ink'] });
});

// --- Artboard DS-02: Vector Icons & Safe Layout Blueprint ---
const ds02 = makeFrame({
  x: 1180,
  y: 0,
  w: 1120,
  h: 1060,
  name: 'DS-02 Icons & Safe Layout',
  fill: C['bg/canvas'],
  radius: 16,
});

makeText({ parent: ds02, text: 'IKON VEKTOR & SAFE LAYOUT', x: 40, y: 36, size: 12, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: ds02, text: '12 Ikon SVG 24×24 px, App Icon (Q-06), & Zona Aman 390×844', x: 40, y: 56, size: 24, weight: 'Bold', color: C['text/ink'] });

// Icon sheet
const iconSheet = makeFrame({
  parent: ds02,
  x: 40,
  y: 108,
  w: 610,
  h: 440,
  name: 'Vector Icon Sheet',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: iconSheet, text: 'Ikon Vektor Outline (stroke 1.8 px, ujung membulat)', x: 24, y: 20, size: 15, weight: 'SemiBold', color: C['text/ink'] });

Object.keys(ICONS).forEach((iconName, idx) => {
  const col = idx % 4;
  const row = Math.floor(idx / 4);
  const ix = 24 + col * 144;
  const iy = 64 + row * 116;
  const tile = makeFrame({
    parent: iconSheet,
    x: ix,
    y: iy,
    w: 132,
    h: 100,
    name: `Tile/${iconName}`,
    fill: C['bg/canvas'],
    stroke: C['border/subtle'],
    radius: 10,
  });
  makeIcon({ parent: tile, iconName, x: 54, y: 24, size: 24, color: C['text/ink'], strokeWeight: 1.8 });
  makeText({ parent: tile, text: iconName.replace('Icon/', ''), x: 8, y: 66, w: 116, size: 11, weight: 'Medium', color: C['text/muted'], align: 'center' });
});

// App Launcher Icon card (Q-06)
const appIconBox = makeFrame({
  parent: ds02,
  x: 40,
  y: 568,
  w: 610,
  h: 452,
  name: 'App Icon (Q-06) & Touch Rules',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: appIconBox, text: 'App Launcher Icon — Q-06 (Android Adaptive Safe Zone 66%)', x: 24, y: 20, size: 15, weight: 'SemiBold', color: C['text/ink'] });

const launcherSq = makeFrame({
  parent: appIconBox,
  x: 40,
  y: 72,
  w: 168,
  h: 168,
  name: 'AppIcon/Kotodama',
  fill: C['accent/primary'],
  radius: 38,
});
makeEllipse({
  parent: launcherSq,
  x: 28,
  y: 28,
  w: 112,
  h: 112,
  fill: 'none',
  stroke: '#FAF8F4',
  strokeWeight: 1.2,
  dashes: [5, 4],
  name: 'AdaptiveSafeZone66%',
});
makeText({
  parent: launcherSq,
  text: 'あ',
  x: 0,
  y: 36,
  w: 168,
  size: 84,
  weight: 'Bold',
  family: FONT_JP,
  color: '#FAF8F4',
  align: 'center',
});
makeText({
  parent: appIconBox,
  text: '• Latar: Vermilion lembut #AE3B20\n• Glif: あ krem #FAF8F4 di dalam lingkaran safe zone 66%\n• Aman untuk masker bulat, squircle, dan teardrop Android\n\nAturan Aksesibilitas & Sentuh:\n• Target sentuh minimum: 44 × 44 px\n• Tombol CTA utama: tinggi 52 px, di bawah layar\n• Jarak antar-target interaktif: ≥ 8–12 px\n• Umpan balik benar/salah: Ikon + Teks + Warna',
  x: 236,
  y: 76,
  w: 350,
  size: 13,
  lineHeight: 22,
  color: C['text/ink'],
});

// Safe Layout Blueprint (390x844 diagram)
const blueprintWrap = makeFrame({
  parent: ds02,
  x: 684,
  y: 108,
  w: 396,
  h: 912,
  name: 'Safe Layout Blueprint',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: blueprintWrap, text: 'Blueprint Safe Area (390 × 844 px)', x: 20, y: 16, size: 14, weight: 'SemiBold', color: C['text/ink'] });

const bp = makeFrame({
  parent: blueprintWrap,
  x: 3,
  y: 52,
  w: 390,
  h: 844,
  name: 'BlueprintPhone',
  fill: C['bg/canvas'],
  stroke: C['border/subtle'],
  radius: 24,
});
// Top safe zone
makeRect({ parent: bp, x: 0, y: 0, w: 390, h: 48, fill: C['status/error-bg'], stroke: C['status/error'], name: 'Zone/TopSafe48' });
makeText({ parent: bp, text: 'TOP SAFE AREA · 48 px (Status Bar / Notch)', x: 0, y: 16, w: 390, size: 11, weight: 'SemiBold', color: C['status/error-text'], align: 'center' });
// App bar
makeRect({ parent: bp, x: 0, y: 48, w: 390, h: 56, fill: C['bg/surface'], stroke: C['border/subtle'], name: 'Zone/AppBar56' });
makeText({ parent: bp, text: 'APP BAR · 56 px (Back/Close ≥ 44×44)', x: 0, y: 69, w: 390, size: 11, weight: 'SemiBold', color: C['text/ink'], align: 'center' });
// Left & Right 20px gutters
makeRect({ parent: bp, x: 0, y: 104, w: 20, h: 642, fill: C['status/success-bg'], name: 'Zone/GutterLeft20' });
makeRect({ parent: bp, x: 370, y: 104, w: 20, h: 642, fill: C['status/success-bg'], name: 'Zone/GutterRight20' });
// Content safe zone
makeRect({ parent: bp, x: 20, y: 116, w: 350, h: 618, radius: 10, fill: C['bg/surface'], stroke: C['status/success'], name: 'Zone/ContentSafe350' });
makeText({
  parent: bp,
  text: 'CONTENT SAFE ZONE\n\nLebar efektif: 350 px\nGutter kiri-kanan: 20 px\nScrollable, tinggi kartu otomatis\nCTA utama di bawah (thumb zone)',
  x: 40,
  y: 340,
  w: 310,
  size: 13,
  lineHeight: 22,
  weight: 'Medium',
  color: C['status/success-text'],
  align: 'center',
});
// Bottom nav
makeRect({ parent: bp, x: 0, y: 746, w: 390, h: 64, fill: C['bg/surface'], stroke: C['border/subtle'], name: 'Zone/BottomNav64' });
makeText({ parent: bp, text: 'BOTTOM NAV · 64 px (3 Tab · Hilang saat Drill)', x: 0, y: 770, w: 390, size: 11, weight: 'SemiBold', color: C['text/ink'], align: 'center' });
// Bottom safe zone
makeRect({ parent: bp, x: 0, y: 810, w: 390, h: 34, fill: C['status/error-bg'], stroke: C['status/error'], name: 'Zone/BottomSafe34' });
makeText({ parent: bp, text: 'BOTTOM SAFE AREA · 34 px (Gesture Bar)', x: 0, y: 820, w: 390, size: 11, weight: 'SemiBold', color: C['status/error-text'], align: 'center' });

// --- Artboard DS-03: Reusable Components ---
const ds03 = makeFrame({
  x: 2360,
  y: 0,
  w: 1120,
  h: 1060,
  name: 'DS-03 Components',
  fill: C['bg/canvas'],
  radius: 16,
});
makeText({ parent: ds03, text: 'KOMPONEN UI', x: 40, y: 36, size: 12, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: ds03, text: 'Komponen Utama Kotodama (Siap Handoff ke Leptos)', x: 40, y: 56, size: 24, weight: 'Bold', color: C['text/ink'] });

// Create real FigCraft components for the 4 button variants
const btnSpecs = [
  ['Button/Primary', 'Mulai Drill (20 soal)', 'primary', 40, 120],
  ['Button/Secondary', 'Ulangi yang Salah', 'secondary', 40, 188],
  ['Button/Ghost', 'Batal', 'ghost', 40, 256],
  ['Button/Destructive', 'Hapus Progres Lokal', 'destructive', 40, 324],
];
for (const [compName, label, variant, bx, by] of btnSpecs) {
  const bFrame = addButton(ds03, null, { label, x: bx, y: by, w: 350, h: 52, variant });
  cmd('node.set', { ids: [ref(bFrame)], name: compName });
  cmd('component.create', { ids: [ref(bFrame)] });
}

// OptionCard states
const optStates = [
  ['OptionCard/Default', '1', 'pelajar, mahasiswa', C['bg/surface'], C['border/subtle'], C['text/ink'], null],
  ['OptionCard/Correct', '1', 'pelajar, mahasiswa · Benar', C['status/success-bg'], C['status/success'], C['status/success-text'], 'Icon/CheckCircle'],
  ['OptionCard/Wrong', '2', 'karyawan kantor · Salah', C['status/error-bg'], C['status/error'], C['status/error-text'], 'Icon/XCircle'],
];
optStates.forEach(([name, num, text, fill, stroke, col, iconName], i) => {
  const oy = 120 + i * 72;
  const opt = makeFrame({ parent: ds03, x: 430, y: oy, w: 350, h: 58, name, fill, stroke, radius: 10 });
  const badge = makeFrame({ parent: opt, x: 14, y: 15, w: 28, h: 28, fill: C['bg/surface-alt'], radius: 6, name: 'Num' });
  makeText({ parent: badge, text: num, x: 0, y: 6, w: 28, size: 12, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
  makeText({ parent: opt, text, x: 54, y: 19, w: 256, size: 15, weight: 'Medium', color: col });
  if (iconName) {
    makeIcon({ parent: opt, iconName, x: 314, y: 19, size: 20, color: stroke });
  }
});

// StatTile & CardRow & StageDots preview
const statDemo = makeFrame({ parent: ds03, x: 430, y: 360, w: 350, h: 92, name: 'StatTile Group', fill: 'none' });
[
  ['Jatuh Tempo', '14', 'siap diulang'],
  ['Kartu Baru', '10', 'kuota hari ini'],
  ['Streak', '6', 'hari beruntun'],
].forEach(([lbl, val, sub], i) => {
  const tile = makeFrame({
    parent: statDemo,
    x: i * 120,
    y: 0,
    w: 110,
    h: 92,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
    name: `StatTile/${lbl}`,
  });
  makeText({ parent: tile, text: lbl, x: 12, y: 12, w: 86, size: 11, weight: 'Medium', color: C['text/muted'] });
  makeText({ parent: tile, text: val, x: 12, y: 31, w: 86, size: 28, weight: 'Bold', color: i === 0 ? C['accent/text'] : C['text/ink'] });
  makeText({ parent: tile, text: sub, x: 12, y: 68, w: 86, size: 10, color: C['text/muted'] });
});

const rowDemo = makeFrame({
  parent: ds03,
  x: 430,
  y: 476,
  w: 350,
  h: 78,
  name: 'CardRow/Sample',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
makeText({ parent: rowDemo, text: '学生', x: 16, y: 14, size: 22, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
makeText({ parent: rowDemo, text: 'がくせい · pelajar, mahasiswa', x: 76, y: 18, w: 230, size: 14, weight: 'Medium', color: C['text/ink'] });
addStageDots(rowDemo, 76, 46, 3, 'Dikuasai');
makeIcon({ parent: rowDemo, iconName: 'Icon/ChevronRight', x: 318, y: 29, size: 18, color: C['text/muted'] });

// Kanji-in-Word (D-017) prompt card specimen in DS-03
const kanjiCtxDemo = makeFrame({
  parent: ds03,
  x: 40,
  y: 416,
  w: 350,
  h: 226,
  name: 'DrillCard/KanjiInWord (D-017)',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: kanjiCtxDemo, text: 'KANJI DALAM KATA · PILIH BACAAN UTUH', x: 0, y: 18, w: 350, size: 10, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
// Highlighted target kanji 学 in accent/text + 生 in text/ink
makeText({ parent: kanjiCtxDemo, text: '学', x: 112, y: 50, w: 64, size: 60, weight: 'Bold', family: FONT_JP, color: C['accent/text'], align: 'right' });
makeText({ parent: kanjiCtxDemo, text: '生', x: 176, y: 50, w: 64, size: 60, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'left' });
makeText({ parent: kanjiCtxDemo, text: 'Arti kata: pelajar, mahasiswa', x: 0, y: 132, w: 350, size: 13, weight: 'Medium', color: C['text/muted'], align: 'center' });
makeRect({ parent: kanjiCtxDemo, x: 24, y: 164, w: 302, h: 1, fill: C['border/subtle'] });
makeText({ parent: kanjiCtxDemo, text: 'Kotoba terkait 学:  学生 · 留学生 · 学校', x: 0, y: 182, w: 350, size: 12, weight: 'Medium', family: FONT_JP, color: C['accent/text'], align: 'center' });

// ===========================================================================
// PAGE 2: 9 MOBILE SCREENS (390 × 844) + PROTOTYPE FLOW
// ===========================================================================
cmd('page.select', { id: ref(screensPage) });
cmd('proto.settings', { width: 390, height: 844, background: '#1C1917' });

const SCREEN_GAP = 60;
const sx = (idx) => idx * (SAFE.width + SCREEN_GAP);

// Pre-create all 9 screen frames so we can wire prototype interactions cleanly
const screenDefs = [
  ['s01', '01 Beranda'],
  ['s02', '02 Drill'],
  ['s03', '03 Drill — Umpan Balik'],
  ['s04', '04 Ringkasan Sesi'],
  ['s05', '05 Telusuri'],
  ['s06', '06 Detail Kartu'],
  ['s07', '07 Pengaturan'],
  ['s08', '08 Impor CSV'],
  ['s09', '09 Impor Selesai'],
];

const S = {};
screenDefs.forEach(([key, title], idx) => {
  S[key] = makeFrame(
    {
      x: sx(idx),
      y: 0,
      w: SAFE.width,
      h: SAFE.height,
      name: title,
      fill: C['bg/canvas'],
      radius: 28,
    },
    key
  );
  addStatusBar(S[key], title);
});

// Flow starting point on 01 Beranda
cmd('proto.flow.add', { start: ref(S.s01), name: 'Alur Utama Kotodama' });

const links = []; // { from, to }

// ---------------------------------------------------------------------------
// SCREEN 01: BERANDA
// ---------------------------------------------------------------------------
addAppBar(S.s01, '01 Beranda', { title: 'Kotodama', rightBadge: 'N5 · N4' });

// Resume session banner (F-05)
const resumeBanner = makeFrame({
  parent: S.s01,
  x: 20,
  y: 112,
  w: 350,
  h: 64,
  name: 'Beranda/ResumeBanner',
  fill: C['bg/surface'],
  stroke: C['accent/indicator'],
  radius: 12,
});
trackTouchTarget('01 Beranda', 'ResumeBanner', 20, 112, 350, 64);
makeText({ parent: resumeBanner, text: 'LANJUTKAN SESI', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: resumeBanner, text: 'Drill Campur · Soal 7 dari 20', x: 16, y: 29, w: 280, size: 15, weight: 'SemiBold', color: C['text/ink'] });
makeIcon({ parent: resumeBanner, iconName: 'Icon/ChevronRight', x: 316, y: 22, size: 18, color: C['accent/text'] });
links.push({ from: resumeBanner, to: S.s02 });

// 3 Stat Tiles
[
  ['Jatuh Tempo', '14', 'siap diulang', true],
  ['Kartu Baru', '10', 'kuota hari ini', false],
  ['Streak', '6', 'hari beruntun', false],
].forEach(([lbl, val, sub, accent], i) => {
  const tile = makeFrame({
    parent: S.s01,
    x: 20 + i * 120,
    y: 196,
    w: 110,
    h: 102,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
    name: `Beranda/Stat/${lbl}`,
  });
  makeText({ parent: tile, text: lbl, x: 12, y: 12, w: 86, size: 11, weight: 'Medium', color: C['text/muted'] });
  makeText({ parent: tile, text: val, x: 12, y: 34, w: 60, size: 30, weight: 'Bold', color: accent ? C['accent/text'] : C['text/ink'] });
  if (lbl === 'Streak') {
    makeIcon({ parent: tile, iconName: 'Icon/Flame', x: 46, y: 42, size: 18, color: C['accent/indicator'] });
  }
  makeText({ parent: tile, text: sub, x: 12, y: 74, w: 86, size: 10, color: C['text/muted'] });
});

// Mode selector card (1 CTA + 4 clean mode pills)
const startCard = makeFrame({
  parent: S.s01,
  x: 20,
  y: 322,
  w: 350,
  h: 228,
  name: 'Beranda/StartCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: startCard, text: 'SESI HARIAN', x: 18, y: 18, size: 11, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: startCard, text: 'Siap latihan 20 soal hari ini', x: 18, y: 38, w: 314, size: 18, weight: 'SemiBold', color: C['text/ink'] });
makeText({ parent: startCard, text: '14 kartu due + 6 kartu baru · Offline penuh', x: 18, y: 66, w: 314, size: 13, color: C['text/muted'] });

const s01StartBtn = addButton(startCard, null, { label: 'Mulai Drill (Campur)', x: 18, y: 102, w: 314, h: 52, variant: 'primary' });
trackTouchTarget('01 Beranda', 'Mulai Drill', 38, 424, 314, 52);
links.push({ from: s01StartBtn, to: S.s02 });

// 4 mode pills inside startCard
const modes = ['Campur', 'Kana', 'Kanji', 'Kotoba'];
modes.forEach((m, i) => {
  const isAct = i === 0;
  const px = 18 + i * 80;
  const pill = makeFrame({
    parent: startCard,
    x: px,
    y: 168,
    w: 74,
    h: 44,
    name: `Mode/${m}`,
    fill: isAct ? C['bg/surface-alt'] : 'none',
    stroke: isAct ? C['accent/indicator'] : C['border/subtle'],
    radius: 999,
  });
  trackTouchTarget('01 Beranda', `Mode:${m}`, 20 + px, 322 + 168, 74, 44);
  makeText({ parent: pill, text: m, x: 0, y: 13, w: 74, size: 12, weight: isAct ? 'SemiBold' : 'Medium', color: isAct ? C['accent/text'] : C['text/muted'], align: 'center' });
});

// Subtle mastery summary strip
const progressCard = makeFrame({
  parent: S.s01,
  x: 20,
  y: 570,
  w: 350,
  h: 92,
  name: 'Beranda/ProgressSummary',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
makeText({ parent: progressCard, text: 'Progres Koleksi', x: 16, y: 16, size: 13, weight: 'SemiBold', color: C['text/ink'] });
makeText({ parent: progressCard, text: '148 dikuasai · 831 kartu aktif', x: 16, y: 38, size: 12, color: C['text/muted'] });
makeRect({ parent: progressCard, x: 16, y: 66, w: 318, h: 8, radius: 999, fill: C['bg/surface-alt'], name: 'Progress/Track' });
makeRect({ parent: progressCard, x: 16, y: 66, w: 96, h: 8, radius: 999, fill: C['accent/indicator'], name: 'Progress/Fill' });

const s01Nav = addBottomNav(S.s01, '01 Beranda', 'home');
links.push({ from: s01Nav.browse, to: S.s05 }, { from: s01Nav.settings, to: S.s07 });

// ---------------------------------------------------------------------------
// SCREEN 02: DRILL (No bottom nav, clean card, NO romaji, 1-col 4 options)
// ---------------------------------------------------------------------------
const s02Close = addAppBar(S.s02, '02 Drill', { title: '7 / 20', leftIcon: 'Icon/X', rightBadge: 'Kotoba · N5 · NTJ' });
links.push({ from: s02Close, to: S.s01 });

// Progress bar
makeRect({ parent: S.s02, x: 20, y: 110, w: 350, h: 6, radius: 999, fill: C['bg/surface-alt'], name: 'Drill/Track' });
makeRect({ parent: S.s02, x: 20, y: 110, w: 122, h: 6, radius: 999, fill: C['accent/indicator'], name: 'Drill/Fill' });

// Clean Prompt Card (term + furigana only — NO romaji!)
const promptCard = makeFrame({
  parent: S.s02,
  x: 20,
  y: 136,
  w: 350,
  h: 232,
  name: 'Drill/PromptCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 16,
});
makeText({ parent: promptCard, text: 'PILIH ARTI YANG TEPAT', x: 0, y: 24, w: 350, size: 11, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
makeText({ parent: promptCard, text: 'がくせい', x: 0, y: 62, w: 350, size: 17, weight: 'Medium', family: FONT_JP, color: C['text/muted'], align: 'center' });
makeText({ parent: promptCard, text: '学生', x: 0, y: 88, w: 350, size: 68, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: promptCard, text: 'Pelajaran 06 · わたしは リンです', x: 0, y: 192, w: 350, size: 12, color: C['text/muted'], align: 'center' });

// 4 Full-Width 1-Column Vertical Option Cards (comfortable for long Indonesian meanings!)
const drillOpts = [
  ['1', 'pelajar, mahasiswa'],
  ['2', 'karyawan kantor (pegawai perusahaan)'],
  ['3', 'guru'],
  ['4', 'pelajar asing (mahasiswa internasional)'],
];
drillOpts.forEach(([num, label], i) => {
  const oy = 400 + i * 74;
  const opt = makeFrame({
    parent: S.s02,
    x: 20,
    y: oy,
    w: 350,
    h: 62,
    name: `Drill/Option_${num}`,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
  });
  trackTouchTarget('02 Drill', `Option_${num}`, 20, oy, 350, 62);
  const nb = makeFrame({ parent: opt, x: 14, y: 17, w: 28, h: 28, fill: C['bg/surface-alt'], radius: 6, name: 'Num' });
  makeText({ parent: nb, text: num, x: 0, y: 6, w: 28, size: 12, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
  makeText({ parent: opt, text: label, x: 54, y: 20, w: 282, size: 15, weight: 'Medium', color: C['text/ink'] });
  links.push({ from: opt, to: S.s03 });
});

// ---------------------------------------------------------------------------
// SCREEN 03: DRILL — UMPAN BALIK (Feedback + Romaji + Pitch Accent + Example)
// ---------------------------------------------------------------------------
const s03Close = addAppBar(S.s03, '03 Drill — Umpan Balik', { title: '7 / 20', leftIcon: 'Icon/X', rightBadge: 'Kotoba · N5 · NTJ' });
links.push({ from: s03Close, to: S.s01 });

makeRect({ parent: S.s03, x: 20, y: 110, w: 350, h: 6, radius: 999, fill: C['bg/surface-alt'] });
makeRect({ parent: S.s03, x: 20, y: 110, w: 122, h: 6, radius: 999, fill: C['accent/indicator'] });

// Non-color-only feedback banner (Icon + Text + Color)
const fbBanner = makeFrame({
  parent: S.s03,
  x: 20,
  y: 132,
  w: 350,
  h: 64,
  name: 'Feedback/SuccessBanner',
  fill: C['status/success-bg'],
  stroke: C['status/success'],
  radius: 12,
});
makeIcon({ parent: fbBanner, iconName: 'Icon/CheckCircle', x: 16, y: 21, size: 22, color: C['status/success'] });
makeText({ parent: fbBanner, text: 'Benar', x: 48, y: 12, size: 15, weight: 'Bold', color: C['status/success-text'] });
makeText({ parent: fbBanner, text: 'Jawaban: pelajar, mahasiswa', x: 48, y: 34, w: 286, size: 13, weight: 'Medium', color: C['status/success-text'] });

// Card Breakdown (Romaji + Pitch Accent + Example Sentence from NTJ CSV)
const fbCard = makeFrame({
  parent: S.s03,
  x: 20,
  y: 212,
  w: 350,
  h: 416,
  name: 'Feedback/CardDetail',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: fbCard, text: 'がくせい', x: 20, y: 18, size: 14, family: FONT_JP, color: C['text/muted'] });
makeText({ parent: fbCard, text: '学生', x: 20, y: 38, size: 44, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
makeText({ parent: fbCard, text: 'gakusei', x: 124, y: 60, size: 15, weight: 'Medium', color: C['text/muted'] });

// Pitch accent row
makeText({ parent: fbCard, text: 'PITCH ACCENT', x: 20, y: 114, size: 10, weight: 'SemiBold', color: C['text/muted'] });
addPitchAccent(fbCard, 20, 134, [
  { text: 'が', high: false },
  { text: 'く', high: true },
  { text: 'せ', high: true },
  { text: 'い', high: true },
]);

makeRect({ parent: fbCard, x: 20, y: 174, w: 310, h: 1, fill: C['border/subtle'] });

// Example sentence
makeText({ parent: fbCard, text: 'CONTOH KALIMAT', x: 20, y: 190, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: fbCard, text: '学生（がくせい）ですか。', x: 20, y: 212, w: 310, size: 17, weight: 'Medium', family: FONT_JP, color: C['text/ink'] });
makeText({ parent: fbCard, text: 'Apakah (dia) pelajar?', x: 20, y: 244, w: 310, size: 14, color: C['text/muted'] });

makeRect({ parent: fbCard, x: 20, y: 282, w: 310, h: 1, fill: C['border/subtle'] });

// SRS update strip
makeText({ parent: fbCard, text: 'STATUS SRS', x: 20, y: 298, size: 10, weight: 'SemiBold', color: C['text/muted'] });
addStageDots(fbCard, 20, 322, 3, 'Dikuasai');
makeText({ parent: fbCard, text: 'Review berikutnya: 7 hari lagi · Sumber: NTJ', x: 20, y: 350, w: 310, size: 12, color: C['text/muted'] });

const s03Next = addButton(S.s03, '03 Drill — Umpan Balik', { label: 'Lanjut ke Ringkasan', x: 20, y: 742, w: 350, h: 52, variant: 'primary' });
links.push({ from: s03Next, to: S.s04 });

// ---------------------------------------------------------------------------
// SCREEN 04: RINGKASAN SESI
// ---------------------------------------------------------------------------
addAppBar(S.s04, '04 Ringkasan Sesi', { title: 'Ringkasan Sesi', rightBadge: 'Selesai' });

const sumHero = makeFrame({
  parent: S.s04,
  x: 20,
  y: 116,
  w: 350,
  h: 152,
  name: 'Summary/Hero',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeIcon({ parent: sumHero, iconName: 'Icon/CheckCircle', x: 161, y: 18, size: 28, color: C['status/success'] });
makeText({ parent: sumHero, text: '18 / 20 Benar', x: 0, y: 56, w: 350, size: 28, weight: 'Bold', color: C['text/ink'], align: 'center' });
makeText({ parent: sumHero, text: 'Akurasi 90% · Streak naik ke 7 hari', x: 0, y: 98, w: 350, size: 13, color: C['text/muted'], align: 'center' });
makeText({ parent: sumHero, text: 'Semua jawaban tersimpan aman di perangkat', x: 0, y: 120, w: 350, size: 11, color: C['status/success-text'], align: 'center' });

makeText({ parent: S.s04, text: 'PERLU DIULANG (2)', x: 20, y: 292, size: 11, weight: 'SemiBold', color: C['text/muted'] });

const missedCards = [
  ['〜さん', '-san', 'Pak / Bu / Mas / Mbak ~ (panggilan sopan)', 1],
  ['会社員', 'かいしゃいん', 'karyawan kantor (pegawai perusahaan)', 1],
];
missedCards.forEach(([term, read, mean, stg], i) => {
  const my = 316 + i * 88;
  const row = makeFrame({
    parent: S.s04,
    x: 20,
    y: my,
    w: 350,
    h: 76,
    name: `Summary/Missed_${i + 1}`,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
  });
  trackTouchTarget('04 Ringkasan Sesi', `Missed_${i + 1}`, 20, my, 350, 76);
  makeText({ parent: row, text: term, x: 14, y: 14, size: 20, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: row, text: read, x: 14, y: 46, size: 11, color: C['text/muted'] });
  makeText({ parent: row, text: mean, x: 112, y: 16, w: 200, size: 13, weight: 'Medium', color: C['text/ink'] });
  addStageDots(row, 112, 48, stg, 'Belajar');
  makeIcon({ parent: row, iconName: 'Icon/ChevronRight', x: 320, y: 29, size: 18, color: C['text/muted'] });
  links.push({ from: row, to: S.s06 });
});

const s04Retry = addButton(S.s04, '04 Ringkasan Sesi', { label: 'Ulangi 2 Kartu Salah', x: 20, y: 676, w: 350, h: 52, variant: 'secondary' });
const s04Home = addButton(S.s04, '04 Ringkasan Sesi', { label: 'Kembali ke Beranda', x: 20, y: 740, w: 350, h: 52, variant: 'primary' });
links.push({ from: s04Retry, to: S.s02 }, { from: s04Home, to: S.s01 });

// ---------------------------------------------------------------------------
// SCREEN 05: TELUSURI (Search + 1-row filter pills + Level/NTJ chip + SRS dots)
// ---------------------------------------------------------------------------
addAppBar(S.s05, '05 Telusuri', { title: 'Telusuri', rightBadge: '831 kartu' });

// Search bar
const searchBox = makeFrame({
  parent: S.s05,
  x: 20,
  y: 110,
  w: 350,
  h: 46,
  name: 'Browse/SearchInput',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 10,
});
trackTouchTarget('05 Telusuri', 'SearchInput', 20, 110, 350, 46);
makeIcon({ parent: searchBox, iconName: 'Icon/Search', x: 14, y: 14, size: 18, color: C['text/muted'] });
makeText({ parent: searchBox, text: 'Cari kata, romaji, arti, atau pelajaran…', x: 42, y: 14, w: 294, size: 14, color: C['text/muted'] });

// 1-row filter pills + compact Level/NTJ chip
const filterPills = [
  ['Semua', 64, true],
  ['Kana', 58, false],
  ['Kanji', 58, false],
  ['Kotoba', 68, false],
  ['N5 · NTJ ▾', 82, false],
];
let fx = 20;
filterPills.forEach(([lbl, fw, act]) => {
  const pill = makeFrame({
    parent: S.s05,
    x: fx,
    y: 168,
    w: fw,
    h: 44,
    name: `Filter/${lbl}`,
    fill: act ? C['accent/primary'] : C['bg/surface'],
    stroke: act ? undefined : C['border/subtle'],
    radius: 999,
  });
  trackTouchTarget('05 Telusuri', `Filter:${lbl}`, fx, 168, fw, 44);
  makeText({ parent: pill, text: lbl, x: 0, y: 13, w: fw, size: 12, weight: 'SemiBold', color: act ? C['accent/on-primary'] : C['text/muted'], align: 'center' });
  fx += fw + 5;
});

// Paginated CardRow list (authentic NTJ CSV + Kana data)
const browseItems = [
  ['学生', 'がくせい', 'pelajar, mahasiswa', 'Dikuasai', 3, 'N5 · NTJ'],
  ['先生', 'せんせい', 'guru', 'Dikuasai', 4, 'N5 · NTJ'],
  ['〜さん', '-san', 'Pak / Bu / Mas / Mbak ~', 'Belajar', 1, 'N5 · NTJ'],
  ['こんにちは', 'konnichiwa', 'Halo / Selamat siang', 'Belajar', 2, 'N5 · NTJ'],
  ['ゆ', 'yu', 'air panas (tirai pemandian)', 'Baru', 0, 'N5 · NTJ'],
];
browseItems.forEach(([term, read, mean, stgLbl, stg, tag], i) => {
  const ry = 226 + i * 96;
  const row = makeFrame({
    parent: S.s05,
    x: 20,
    y: ry,
    w: 350,
    h: 84,
    name: `Browse/Row_${i + 1}`,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
  });
  trackTouchTarget('05 Telusuri', `CardRow_${i + 1}`, 20, ry, 350, 84);
  makeText({ parent: row, text: term, x: 14, y: 12, size: term.length > 3 ? 17 : 21, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: row, text: read, x: 14, y: 46, size: 11, color: C['text/muted'] });
  makeText({ parent: row, text: mean, x: 116, y: 14, w: 196, size: 14, weight: 'Medium', color: C['text/ink'] });
  addStageDots(row, 116, 46, stg, stgLbl);
  makeText({ parent: row, text: tag, x: 256, y: 62, w: 58, size: 10, color: C['text/muted'], align: 'right' });
  makeIcon({ parent: row, iconName: 'Icon/ChevronRight', x: 320, y: 33, size: 18, color: C['text/muted'] });
  links.push({ from: row, to: S.s06 });
});

const s05Nav = addBottomNav(S.s05, '05 Telusuri', 'browse');
links.push({ from: s05Nav.home, to: S.s01 }, { from: s05Nav.settings, to: S.s07 });

// ---------------------------------------------------------------------------
// SCREEN 06: DETAIL KARTU (Full breakdown + Pitch Accent + Note + History)
// ---------------------------------------------------------------------------
const s06Back = addAppBar(S.s06, '06 Detail Kartu', { title: 'Detail Kartu', leftIcon: 'Icon/ArrowLeft', rightBadge: 'N5 · NTJ' });
links.push({ from: s06Back, to: S.s05 });

const detHero = makeFrame({
  parent: S.s06,
  x: 20,
  y: 114,
  w: 350,
  h: 178,
  name: 'Detail/Hero',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: detHero, text: 'せんせい', x: 0, y: 16, w: 350, size: 15, family: FONT_JP, color: C['text/muted'], align: 'center' });
makeText({ parent: detHero, text: '先生', x: 0, y: 38, w: 350, size: 54, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: detHero, text: 'sensei', x: 0, y: 108, w: 350, size: 14, weight: 'Medium', color: C['text/muted'], align: 'center' });
addPitchAccent(detHero, 138, 134, [
  { text: 'せ', high: false },
  { text: 'ん', high: true },
  { text: 'せ', high: true, drop: true },
  { text: 'い', high: false },
]);

// Meaning + Example + Note card
const detInfo = makeFrame({
  parent: S.s06,
  x: 20,
  y: 306,
  w: 350,
  h: 278,
  name: 'Detail/InfoCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: detInfo, text: 'ARTI (SUMBER: NTJ)', x: 18, y: 16, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: detInfo, text: 'guru', x: 18, y: 36, size: 18, weight: 'Bold', color: C['text/ink'] });

makeRect({ parent: detInfo, x: 18, y: 70, w: 314, h: 1, fill: C['border/subtle'] });
makeText({ parent: detInfo, text: 'CONTOH KALIMAT', x: 18, y: 84, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: detInfo, text: 'ねこ先生（せんせい）は ねこです。', x: 18, y: 104, w: 314, size: 15, family: FONT_JP, color: C['text/ink'] });
makeText({ parent: detInfo, text: 'Guru Kucing adalah kucing.', x: 18, y: 130, w: 314, size: 13, color: C['text/muted'] });

makeRect({ parent: detInfo, x: 18, y: 162, w: 314, h: 1, fill: C['border/subtle'] });
makeText({ parent: detInfo, text: 'CATATAN', x: 18, y: 176, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({
  parent: detInfo,
  text: 'Dipakai untuk guru/dokter. Setelah nama jadi panggilan hormat; さん tidak dipakai untuk nama sendiri.',
  x: 18,
  y: 196,
  w: 314,
  size: 13,
  lineHeight: 20,
  color: C['text/ink'],
});

// SRS Card
const detSrs = makeFrame({
  parent: S.s06,
  x: 20,
  y: 598,
  w: 350,
  h: 64,
  name: 'Detail/SrsCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
addStageDots(detSrs, 18, 16, 4, 'Dikuasai');
makeText({ parent: detSrs, text: '4 benar · 0 salah · Review berikutnya 14 hari', x: 18, y: 38, w: 314, size: 12, color: C['text/muted'] });

const s06Drill = addButton(S.s06, '06 Detail Kartu', { label: 'Latih Kartu Ini', x: 20, y: 740, w: 350, h: 52, variant: 'primary' });
links.push({ from: s06Drill, to: S.s02 });

// ---------------------------------------------------------------------------
// SCREEN 07: PENGATURAN
// ---------------------------------------------------------------------------
addAppBar(S.s07, '07 Pengaturan', { title: 'Pengaturan', rightBadge: 'v0.1.0' });

function addSettingsGroup(parent, title, y, rows) {
  makeText({ parent, text: title, x: 20, y, size: 11, weight: 'SemiBold', color: C['text/muted'] });
  const h = rows.length * 56;
  const box = makeFrame({
    parent,
    x: 20,
    y: y + 20,
    w: 350,
    h,
    name: `Settings/${title}`,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
  });
  const rowRefs = {};
  rows.forEach(([key, label, value, hasChevron], i) => {
    const row = makeFrame({ parent: box, x: 0, y: i * 56, w: 350, h: 56, name: `Row/${key}`, fill: 'none' });
    trackTouchTarget('07 Pengaturan', `Setting:${key}`, 20, y + 20 + i * 56, 350, 56);
    makeText({ parent: row, text: label, x: 16, y: 18, w: 210, size: 14, weight: 'Medium', color: C['text/ink'] });
    if (value) {
      makeText({ parent: row, text: value, x: 210, y: 18, w: hasChevron ? 104 : 124, size: 13, weight: 'SemiBold', color: C['accent/text'], align: 'right' });
    }
    if (hasChevron) {
      makeIcon({ parent: row, iconName: 'Icon/ChevronRight', x: 320, y: 19, size: 18, color: C['text/muted'] });
    }
    if (i < rows.length - 1) {
      makeRect({ parent: row, x: 16, y: 55, w: 318, h: 1, fill: C['border/subtle'] });
    }
    rowRefs[key] = row;
  });
  return rowRefs;
}

addSettingsGroup(S.s07, 'SESI HARIAN', 114, [
  ['new_per_day', 'Kartu baru per hari', '10 kartu', true],
  ['session_size', 'Ukuran sesi drill', '20 soal', true],
  ['theme', 'Tema warna', 'Washi Soft', true],
]);

const dataRows = addSettingsGroup(S.s07, 'DATA & BACKUP', 322, [
  ['export', 'Ekspor Backup JSON', '', true],
  ['import', 'Impor Backup JSON', '', true],
  ['csv', 'Impor CSV Anki (Lokal)', 'NTJ N5', true],
]);
links.push({ from: dataRows.csv, to: S.s08 });

addSettingsGroup(S.s07, 'TENTANG APLIKASI', 530, [
  ['about', 'Atribusi & Lisensi Data', 'EDRDG · OpenJLPT', true],
  ['offline', 'Mode penyimpanan', 'Offline penuh', false],
]);

const s07Nav = addBottomNav(S.s07, '07 Pengaturan', 'settings');
links.push({ from: s07Nav.home, to: S.s01 }, { from: s07Nav.browse, to: S.s05 });

// ---------------------------------------------------------------------------
// SCREEN 08: IMPOR CSV (NTJ_N5_anki_id.csv preview + license warning)
// ---------------------------------------------------------------------------
const s08Back = addAppBar(S.s08, '08 Impor CSV', { title: 'Impor CSV Anki', leftIcon: 'Icon/ArrowLeft', rightBadge: 'Lokal' });
links.push({ from: s08Back, to: S.s07 });

const fileCard = makeFrame({
  parent: S.s08,
  x: 20,
  y: 116,
  w: 350,
  h: 94,
  name: 'Csv/FileCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
makeIcon({ parent: fileCard, iconName: 'Icon/Upload', x: 16, y: 20, size: 22, color: C['accent/text'] });
makeText({ parent: fileCard, text: 'NTJ_N5_anki_id.csv', x: 50, y: 18, w: 280, size: 15, weight: 'SemiBold', color: C['text/ink'] });
makeText({ parent: fileCard, text: '477 KB · 698 baris data · 47 pelajaran (L02–L49)', x: 50, y: 42, w: 284, size: 12, color: C['text/muted'] });
makeText({ parent: fileCard, text: 'Format Anki CSV terverifikasi (RFC 4180)', x: 50, y: 64, w: 284, size: 11, color: C['status/success-text'] });

// 3 preview stats
[
  ['Kartu Unik', '623', 'term + arti'],
  ['Digabung', '75', 'duplikat sama'],
  ['Error', '0', 'valid semua'],
].forEach(([lbl, val, sub], i) => {
  const tile = makeFrame({
    parent: S.s08,
    x: 20 + i * 120,
    y: 226,
    w: 110,
    h: 92,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
  });
  makeText({ parent: tile, text: lbl, x: 12, y: 12, size: 11, color: C['text/muted'] });
  makeText({ parent: tile, text: val, x: 12, y: 32, size: 26, weight: 'Bold', color: i === 2 ? C['status/success-text'] : C['text/ink'] });
  makeText({ parent: tile, text: sub, x: 12, y: 66, size: 10, color: C['text/muted'] });
});

// License warning card
const warnCard = makeFrame({
  parent: S.s08,
  x: 20,
  y: 336,
  w: 350,
  h: 136,
  name: 'Csv/LicenseWarning',
  fill: C['status/error-bg'],
  stroke: C['status/error'],
  radius: 12,
});
makeIcon({ parent: warnCard, iconName: 'Icon/AlertTriangle', x: 16, y: 18, size: 20, color: C['status/error'] });
makeText({ parent: warnCard, text: 'Pemakaian Pribadi Saja', x: 46, y: 18, w: 286, size: 14, weight: 'Bold', color: C['status/error-text'] });
makeText({
  parent: warnCard,
  text: 'Lisensi berkas NTJ belum diverifikasi untuk distribusi publik. Kartu diimpor sebagai tambahan (badge NTJ) dan tidak menimpa progres lama.',
  x: 46,
  y: 44,
  w: 286,
  size: 12,
  lineHeight: 19,
  color: C['status/error-text'],
});

// Sample parsed card preview
const sampleCsv = makeFrame({
  parent: S.s08,
  x: 20,
  y: 488,
  w: 350,
  h: 104,
  name: 'Csv/SamplePreview',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
makeText({ parent: sampleCsv, text: 'PRATINJAU PARSING', x: 16, y: 14, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: sampleCsv, text: '学生 (がくせい) → pelajar, mahasiswa', x: 16, y: 36, w: 318, size: 14, weight: 'Medium', family: FONT_JP, color: C['text/ink'] });
makeText({ parent: sampleCsv, text: 'GUID: kotodama:kotoba:ntj:sentence:v.gakusei:id', x: 16, y: 66, w: 318, size: 11, color: C['text/muted'] });

const s08Import = addButton(S.s08, '08 Impor CSV', { label: 'Impor 623 Kartu Lokal', x: 20, y: 676, w: 350, h: 52, variant: 'primary' });
const s08Cancel = addButton(S.s08, '08 Impor CSV', { label: 'Batal', x: 20, y: 740, w: 350, h: 48, variant: 'ghost' });
links.push({ from: s08Import, to: S.s09 }, { from: s08Cancel, to: S.s07 });

// ---------------------------------------------------------------------------
// SCREEN 09: IMPOR SELESAI
// ---------------------------------------------------------------------------
addAppBar(S.s09, '09 Impor Selesai', { title: 'Impor Selesai', rightBadge: 'NTJ N5' });

const doneHero = makeFrame({
  parent: S.s09,
  x: 20,
  y: 126,
  w: 350,
  h: 176,
  name: 'CsvDone/Hero',
  fill: C['status/success-bg'],
  stroke: C['status/success'],
  radius: 14,
});
makeIcon({ parent: doneHero, iconName: 'Icon/CheckCircle', x: 159, y: 24, size: 32, color: C['status/success'] });
makeText({ parent: doneHero, text: '623 Kartu Ditambahkan', x: 0, y: 68, w: 350, size: 22, weight: 'Bold', color: C['status/success-text'], align: 'center' });
makeText({ parent: doneHero, text: 'Tersimpan lokal dengan tag sumber NTJ.\nProgres belajar lama tetap utuh.', x: 24, y: 106, w: 302, size: 13, lineHeight: 20, color: C['status/success-text'], align: 'center' });

const doneSummary = makeFrame({
  parent: S.s09,
  x: 20,
  y: 324,
  w: 350,
  h: 224,
  name: 'CsvDone/Summary',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
[
  ['Sumber berkas', 'NTJ_N5_anki_id.csv'],
  ['Total baris dibaca', '698 baris'],
  ['Kartu baru ditambahkan', '623 kartu'],
  ['Duplikat term+arti digabung', '75 baris'],
  ['Baris dilewati / error', '0 baris'],
].forEach(([k, v], i) => {
  const ry = 18 + i * 40;
  makeText({ parent: doneSummary, text: k, x: 16, y: ry, w: 200, size: 13, color: C['text/muted'] });
  makeText({ parent: doneSummary, text: v, x: 190, y: ry, w: 144, size: 13, weight: 'SemiBold', color: C['text/ink'], align: 'right' });
  if (i < 4) makeRect({ parent: doneSummary, x: 16, y: ry + 28, w: 318, h: 1, fill: C['border/subtle'] });
});

const s09Browse = addButton(S.s09, '09 Impor Selesai', { label: 'Lihat di Telusuri', x: 20, y: 676, w: 350, h: 52, variant: 'primary' });
const s09Home = addButton(S.s09, '09 Impor Selesai', { label: 'Kembali ke Beranda', x: 20, y: 740, w: 350, h: 52, variant: 'secondary' });
links.push({ from: s09Browse, to: S.s05 }, { from: s09Home, to: S.s01 });

// Wire all prototype interactions
for (const { from, to } of links) {
  cmd('proto.interaction.add', {
    id: ref(from),
    dest: ref(to),
    transition: { type: 'dissolve' },
    durationMs: 140,
    easing: 'easeOut',
  });
}

// Save native .figcraft file
cmd('file.saveAs', { path: outFilePath });

// ---------------------------------------------------------------------------
// 8. Run Audits & Write Script JSON
// ---------------------------------------------------------------------------

runSafeLayoutAudit();

const scriptPath = path.join(os.tmpdir(), 'kotodama-figcraft-script.json');
fs.writeFileSync(scriptPath, JSON.stringify(steps, null, 1), 'utf8');

console.log(`OK: WCAG 2.1 contrast audit passed (${contrastReport.length} pairs across Washi Soft & Warm Dusk).`);
console.log(`OK: Safe layout audit passed (${interactiveChecks.length} interactive targets verified >= 44x44 and inside safe area).`);
console.log(`OK: Wrote ${steps.length} FigCraft steps to: ${scriptPath}`);
console.log(`Target .figcraft output: ${outFilePath}`);
console.log('\nWCAG Contrast Summary:');
for (const r of contrastReport) {
  console.log(`  [${r.mode.padEnd(5)}] ${r.fgKey.padEnd(20)} on ${r.bgKey.padEnd(18)} = ${String(r.ratio).padStart(5)}:1 (${r.level})`);
}
