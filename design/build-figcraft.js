#!/usr/bin/env node
/**
 * Kotodama v0.12.1 (redesign Papan Stasiun) Design System & 22-Screen Prototype Generator for FigCraft 0.18.1
 * 1:1 mirror of the shipped Kotodama v0.12.1 UI (crates/app/src/main.rs + i18n.rs).
 * Zero runtime dependencies. Validates WCAG 2.1 contrast + mobile safe-area layout.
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

// Papan Stasiun additions (app --band, --line-strong, --weak, --st0..st4). Kept outside TOKENS so the DS swatch grid is unchanged.
const X = {
  washi: { band: '#234AA0', lineStrong: '#C7D2E3', weak: '#8F1F1F', weakSoft: '#FBEBEB', onBandMuted: '#D9E2F5', st: ['#DCE3EE', '#B9C8E6', '#86A2DA', '#3666CF', '#234AA0'] },
  dusk: { band: '#2B57B8', lineStrong: '#34415E', weak: '#FFA0A0', weakSoft: '#2D171A', onBandMuted: '#D9E2F5', st: ['#26334B', '#2E4470', '#4A6BB0', '#6B9BFF', '#8AB0FF'] },
};
const XL = X.washi;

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

const FONT_UI = 'Roboto'; // system font on Android (D-034)
const EDGE_PRIMARY = '#1C3D8A'; // --primary-edge
const EDGE_SURFACE = '#C7D2E3'; // --surface-edge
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
// 3. Clean 24x24 Outline Vector Icon Paths (matches main.rs SVG icons)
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
  'Icon/Check': 'M5 12L9 16L19 6',
  'Icon/CheckCircle':
    'M12 22A10 10 0 1 0 12 2A10 10 0 1 0 12 22ZM8.5 12.5L11 15L15.5 9.5',
  'Icon/XCircle':
    'M12 22A10 10 0 1 0 12 2A10 10 0 1 0 12 22ZM15 9L9 15M9 9L15 15',
  'Icon/Flame':
    'M12 2C12 2 7 7.2 7 12.5A5 5 0 0 0 17 12.5C17 9.8 15.5 7.5 14 6C14 8 12.8 9.2 11.5 9.2C11.5 7.2 12 4.5 12 2Z',
  'Icon/Search': 'M11 19A8 8 0 1 0 11 3A8 8 0 1 0 11 19ZM21 21L16.65 16.65',
  'Icon/ChevronRight': 'M9 6L15 12L9 18',
  'Icon/Volume':
    'M11 5L6 9H2V15H6L11 19V5ZM15.54 8.46A5 5 0 0 1 15.54 15.54M19.07 4.93A10 10 0 0 1 19.07 19.07',
  'Icon/AlertTriangle':
    'M10.29 3.86L1.82 18A2 2 0 0 0 3.53 21H20.47A2 2 0 0 0 22.18 18L13.71 3.86A2 2 0 0 0 10.29 3.86ZM12 9V13M12 17H12.01',
  // Proposal-only icons (page "Usulan"); not yet in main.rs.
  'Icon/BarChart': 'M6 20V12M12 20V4M18 20V9M3 20H21',
  'Icon/Headphones':
    'M3 18V12A9 9 0 0 1 21 12V18M21 19A2 2 0 0 1 19 21H18V15H21ZM3 19A2 2 0 0 0 5 21H6V15H3Z',
  'Icon/Bolt': 'M13 2L4 14H12L11 22L20 10H12Z',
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

function makeFrame({ parent, x, y, w, h, name, fill, stroke, strokeWeight = 1, radius, clip = true }, asName) {
  const edge = null; // Papan Stasiun: flat modules, no pressed-edge shadow
  if (parent && edge) makeRect({ parent, x, y: y + 3, w, h, radius, fill: edge, name: `${name || 'Frame'}/Edge` });
  const props = {};
  if (fill !== undefined) props.fill = fill;
  if (stroke !== undefined) {
    props.stroke = stroke;
    props.strokeWeight = strokeWeight;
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
// 6. Reusable Mobile UI Builders (1:1 with main.rs CSS)
// ---------------------------------------------------------------------------

function addStatusBar(screen, screenName) {
  makeText({
    parent: screen,
    text: '11:13',
    x: 24,
    y: 16,
    size: 12,
    weight: 'SemiBold',
    color: C['text/muted'],
    name: 'Status/Time',
  });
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
    w: 17,
    h: 6,
    radius: 1.5,
    fill: C['text/muted'],
    name: 'Status/BatteryFill',
  });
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
      size: 18,
      color: C['text/ink'],
    });
  }
  const tx = leftIcon ? 62 : 20;
  makeText({
    parent: screen,
    text: title,
    x: tx,
    y: 63,
    w: rightBadge ? 200 : 280,
    size: 20,
    weight: 'Bold',
    color: C['text/ink'],
    name: `${screenName}/Title`,
  });
  if (rightBadge) {
    const badgeW = Math.max(66, Math.round(rightBadge.length * 7.2 + 22));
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
  makeRect({ parent: screen, x: 0, y: 104, w: 390, h: 1, fill: C['border/subtle'], name: `${screenName}/AppBarBorder` });
  return leftBtn;
}

const NAV_TABS = [
  { key: 'home', label: 'Beranda', icon: 'Icon/Home', x: 3, w: 93 },
  { key: 'browse', label: 'Telusuri', icon: 'Icon/BookOpen', x: 100, w: 93 },
  { key: 'progress', label: 'Progres', icon: 'Icon/BarChart', x: 197, w: 93 },
  { key: 'settings', label: 'Pengaturan', icon: 'Icon/Settings', x: 294, w: 93 },
];
const navs = [];

function addBottomNav(screen, screenName, activeTab) {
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

  const refs = {};
  for (const t of NAV_TABS) {
    const isActive = t.key === activeTab;
    const col = isActive ? C['accent/text'] : C['text/muted'];
    const tabBox = makeFrame({
      parent: nav,
      x: t.x,
      y: 4,
      w: t.w,
      h: 56,
      name: `Nav/${t.label}`,
      fill: 'none',
      radius: 10,
    });
    trackTouchTarget(screenName, `Nav:${t.label}`, t.x, 750, t.w, 56);
    makeIcon({
      parent: tabBox,
      iconName: t.icon,
      x: Math.round((t.w - 20) / 2),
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
      w: t.w,
      size: 11,
      weight: isActive ? 'SemiBold' : 'Medium',
      color: col,
      align: 'center',
    });
    if (isActive) {
      makeRect({
        parent: tabBox,
        x: Math.round((t.w - 24) / 2),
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
  navs.push({ activeTab, refs });
  return refs;
}

function addButton(parent, screenName, { label, x, y, w = 350, h = 50, variant = 'primary', fontSize = 14 }, asName) {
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
    x: 8,
    y: Math.round((h - 19) / 2),
    w: w - 16,
    size: fontSize,
    weight: 'SemiBold',
    color: st.text,
    align: 'center',
  });
  return btn;
}

function addSegmentedControl(parent, screenName, { items, activeIndex, x, y, w, h = 44, absX = 0, absY = 0 }) {
  const wrap = makeFrame({
    parent,
    x,
    y,
    w,
    h,
    name: `SegGroup/${items.join('_')}`,
    fill: C['bg/surface-alt'],
    radius: 10,
  });
  const pad = 3;
  const innerW = w - pad * 2;
  const segW = Math.floor(innerW / items.length);
  items.forEach((lbl, idx) => {
    const isAct = idx === activeIndex;
    const sx = pad + idx * segW;
    const sw = idx === items.length - 1 ? innerW - idx * segW : segW;
    const seg = makeFrame({
      parent: wrap,
      x: sx,
      y: pad,
      w: sw,
      h: h - pad * 2,
      name: `Seg/${lbl}`,
      fill: isAct ? C['bg/surface'] : 'none',
      stroke: isAct ? C['accent/text'] : undefined,
      strokeWeight: 2,
      radius: 8,
    });
    makeText({
      parent: seg,
      text: lbl,
      x: 2,
      y: Math.round((h - pad * 2 - 16) / 2),
      w: sw - 4,
      size: 12,
      weight: isAct ? 'SemiBold' : 'Medium',
      color: isAct ? C['accent/text'] : C['text/muted'],
      align: 'center',
    });
  });
  if (screenName) trackTouchTarget(screenName, `SegGroup:${items[0]}`, absX || x, absY || y, w, h);
  return wrap;
}

function addSpeakPill(parent, screenName, { x, y, w = 104, h = 36, label = 'Dengar' }) {
  const pill = makeFrame({
    parent,
    x,
    y,
    w,
    h,
    name: `SpeakPill/${label}`,
    fill: C['bg/surface-alt'],
    stroke: C['border/subtle'],
    radius: 999,
  });
  makeIcon({ parent: pill, iconName: 'Icon/Volume', x: 15, y: 10, size: 16, color: C['accent/text'] });
  makeText({
    parent: pill,
    text: label,
    x: 38,
    y: 10,
    w: w - 46,
    size: 13,
    weight: 'SemiBold',
    color: C['accent/text'],
    align: 'left',
  });
  return pill;
}

function addStageDots(parent, x, y, stage, labelText) {
  makeText({ parent, text: labelText, x, y, size: 11, weight: 'Medium', color: stage >= 3 ? XL.band : C['text/muted'] });
  const dotStartX = x + labelText.length * 6.3 + 8;
  for (let i = 0; i < 5; i++) {
    makeRect({ parent, x: dotStartX + i * 10, y: y + 3, w: 8, h: 8, radius: 2, fill: i < stage ? XL.st[Math.min(stage, 4)] : XL.st[0], name: `Stage_${i + 1}` });
  }
}

function addToggleSwitch(parent, x, y, isOn = true) {
  const track = makeFrame({
    parent,
    x,
    y,
    w: 44,
    h: 26,
    name: 'Switch/Track',
    fill: isOn ? C['accent/primary'] : C['bg/surface-alt'],
    stroke: isOn ? undefined : C['border/subtle'],
    radius: 999,
  });
  makeEllipse({
    parent: track,
    x: isOn ? 21 : 3,
    y: 3,
    w: 20,
    h: 20,
    fill: '#FFFFFF',
    name: 'Switch/Knob',
  });
}

// ---------------------------------------------------------------------------
// 7. Build Document
// ---------------------------------------------------------------------------

const contrastReport = runContrastAudit();

const outFilePath = path.resolve(__dirname, 'kotodama.figcraft');

cmd('file.new', { name: 'Kotodama v0.12.1 — Design System & Prototype' });
cmd('page.rename', { id: 1, name: 'Design System' });
cmd('page.setBackground', { id: 1, color: '#DCE3EE' });

const screensPage = cmd('page.add', { name: 'Screens' }, 'screensPage');
cmd('page.setBackground', { id: ref(screensPage), color: '#DCE3EE' });

// --- Variable Collections ---
const colColor = cmd(
  'variable.createCollection',
  { name: 'Color', modes: ['Indigo Terang', 'Indigo Gelap'] },
  'colColor'
);
for (const tokenName of Object.keys(TOKENS.washi)) {
  cmd('variable.create', {
    collection: ref(colColor),
    name: tokenName,
    type: 'color',
    values: {
      'Indigo Terang': TOKENS.washi[tokenName],
      'Indigo Gelap': TOKENS.dusk[tokenName],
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
  text: 'Kotodama v0.12.1 · Design system',
  x: 40,
  y: 36,
  size: 12,
  weight: 'SemiBold',
  color: C['accent/text'],
});
makeText({
  parent: ds01,
  text: 'Indigo Ink (Indigo Terang & Indigo Gelap) + Tipografi',
  x: 40,
  y: 56,
  size: 26,
  weight: 'Bold',
  color: C['text/ink'],
});
makeText({
  parent: ds01,
  text: 'Palet biru indigo (Ai / 藍) bersih & ramah mata. Seluruh 22 pasangan warna lulus WCAG 2.1 AA/AAA.',
  x: 40,
  y: 92,
  w: 880,
  size: 14,
  color: C['text/muted'],
});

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
  'Mode 1: Indigo Terang (Default — Cool Clean Light)',
  TOKENS.washi,
  132,
  TOKENS.washi['bg/surface'],
  TOKENS.washi['text/ink'],
  TOKENS.washi['text/muted']
);
drawPaletteSection(
  'Mode 2: Indigo Gelap (Deep Indigo Dark)',
  TOKENS.dusk,
  402,
  TOKENS.dusk['bg/canvas'],
  TOKENS.dusk['text/ink'],
  TOKENS.dusk['text/muted']
);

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
  text: 'Tipografi — Inter (UI Latin) + Font Sistem Jepang + Ruby Furigana',
  x: 24,
  y: 20,
  size: 16,
  weight: 'SemiBold',
  color: C['text/ink'],
});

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
  text: 'Hero Kanji/Kana · 54–72 px · Bold',
  x: 24,
  y: 192,
  w: 220,
  size: 12,
  color: C['text/muted'],
  align: 'center',
});
addSpeakPill(typoBox, null, { x: 82, y: 226, w: 104, h: 36, label: 'Dengar' });
makeText({
  parent: typoBox,
  text: 'TTS Offline ja-JP pada Drill & Detail',
  x: 24,
  y: 274,
  w: 220,
  size: 11,
  color: C['text/muted'],
  align: 'center',
});

const typeRows = [
  ['Display / Stat', '30 px Bold', 28, 'Bold', '14 Jatuh Tempo · 1.819 Kartu'],
  ['Judul Layar', '21 px Bold', 21, 'Bold', 'Kotodama · Telusuri · Pengaturan'],
  ['Body & Opsi', '15 px Medium', 15, 'Medium', 'pelajar, mahasiswa · Simpan cerita'],
  ['Label & Badge', '11 px SemiBold', 12, 'SemiBold', 'Sesi harian · Generator AI · v0.12.1'],
];
typeRows.forEach(([role, spec, sz, wt, sample], i) => {
  const ry = 66 + i * 52;
  makeText({ parent: typoBox, text: role, x: 290, y: ry + 4, w: 180, size: 12, weight: 'SemiBold', color: C['accent/text'] });
  makeText({ parent: typoBox, text: spec, x: 290, y: ry + 21, w: 180, size: 11, color: C['text/muted'] });
  makeText({ parent: typoBox, text: sample, x: 486, y: ry + (sz > 24 ? 0 : 8), w: 520, size: Math.min(sz, 24), weight: wt, family: i === 0 ? FONT_JP : FONT_UI, color: i === 0 ? C['accent/text'] : C['text/ink'] });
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

makeText({ parent: ds02, text: 'Ikon vektor & safe layout', x: 40, y: 36, size: 12, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: ds02, text: '12 Ikon SVG 24×24 px, App Icon Indigo Ink, & Zona Aman 390×844', x: 40, y: 56, size: 24, weight: 'Bold', color: C['text/ink'] });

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
makeText({ parent: iconSheet, text: 'Ikon Vektor Outline (stroke 1.8 px, identik dengan main.rs)', x: 24, y: 20, size: 15, weight: 'SemiBold', color: C['text/ink'] });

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

const appIconBox = makeFrame({
  parent: ds02,
  x: 40,
  y: 568,
  w: 610,
  h: 452,
  name: 'App Icon (Indigo Ink) & Touch Rules',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: appIconBox, text: 'App Launcher Icon — Indigo Ink (Android Adaptive Safe Zone 66%)', x: 24, y: 20, size: 15, weight: 'SemiBold', color: C['text/ink'] });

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
  stroke: '#FFFFFF',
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
  color: '#FFFFFF',
  align: 'center',
});
makeText({
  parent: appIconBox,
  text: '• Latar: Indigo Ink #2B57B8\n• Glif: あ putih #FFFFFF di dalam lingkaran safe zone 66%\n• Aman untuk masker bulat, squircle, dan teardrop Android\n\nAturan Aksesibilitas & Sentuh:\n• Target sentuh minimum: 44 × 44 px\n• Tombol CTA utama: tinggi 50–52 px, di bawah layar\n• Bottom nav otomatis sembunyi saat keyboard Android aktif\n• Umpan balik benar/salah: Ikon + Teks + Warna',
  x: 236,
  y: 72,
  w: 350,
  size: 13,
  lineHeight: 22,
  color: C['text/ink'],
});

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
makeRect({ parent: bp, x: 0, y: 0, w: 390, h: 48, fill: C['status/error-bg'], stroke: C['status/error'], name: 'Zone/TopSafe48' });
makeText({ parent: bp, text: 'TOP SAFE AREA · 48 px (Status Bar / Notch)', x: 0, y: 16, w: 390, size: 11, weight: 'SemiBold', color: C['status/error-text'], align: 'center' });
makeRect({ parent: bp, x: 0, y: 48, w: 390, h: 56, fill: C['bg/surface'], stroke: C['border/subtle'], name: 'Zone/AppBar56' });
makeText({ parent: bp, text: 'APP BAR · 56 px (Title + Badge)', x: 0, y: 69, w: 390, size: 11, weight: 'SemiBold', color: C['text/ink'], align: 'center' });
makeRect({ parent: bp, x: 0, y: 104, w: 20, h: 642, fill: C['status/success-bg'], name: 'Zone/GutterLeft20' });
makeRect({ parent: bp, x: 370, y: 104, w: 20, h: 642, fill: C['status/success-bg'], name: 'Zone/GutterRight20' });
makeRect({ parent: bp, x: 20, y: 116, w: 350, h: 618, radius: 10, fill: C['bg/surface'], stroke: C['status/success'], name: 'Zone/ContentSafe350' });
makeText({
  parent: bp,
  text: 'CONTENT SAFE ZONE\n\nLebar efektif: 350 px\nGutter kiri-kanan: 20 px\nScrollable, tinggi kartu otomatis\nToast 3,5 dtk di bagian atas layar',
  x: 40,
  y: 340,
  w: 310,
  size: 13,
  lineHeight: 22,
  weight: 'Medium',
  color: C['status/success-text'],
  align: 'center',
});
makeRect({ parent: bp, x: 0, y: 746, w: 390, h: 64, fill: C['bg/surface'], stroke: C['border/subtle'], name: 'Zone/BottomNav64' });
makeText({ parent: bp, text: 'BOTTOM NAV · 64 px (3 Tab · Sembunyi saat Drill/KB)', x: 0, y: 770, w: 390, size: 11, weight: 'SemiBold', color: C['text/ink'], align: 'center' });
makeRect({ parent: bp, x: 0, y: 810, w: 390, h: 34, fill: C['status/error-bg'], stroke: C['status/error'], name: 'Zone/BottomSafe34' });
makeText({ parent: bp, text: 'BOTTOM SAFE AREA · 34 px (Gesture Bar)', x: 0, y: 820, w: 390, size: 11, weight: 'SemiBold', color: C['status/error-text'], align: 'center' });

// --- Artboard DS-03: Reusable Components ---
const ds03 = makeFrame({
  x: 2360,
  y: 0,
  w: 1120,
  h: 1260,
  name: 'DS-03 Components',
  fill: C['bg/canvas'],
  radius: 16,
});
makeText({ parent: ds03, text: 'Komponen UI v0.12.1', x: 40, y: 36, size: 12, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: ds03, text: 'Komponen Utama Kotodama (Identik dengan Leptos CSS)', x: 40, y: 56, size: 24, weight: 'Bold', color: C['text/ink'] });

const btnSpecs = [
  ['Button/Primary', 'Mulai Drill (Campur)', 'primary', 40, 120],
  ['Button/Secondary', 'Buatkan contoh kalimat (AI)', 'secondary', 40, 186],
  ['Button/Ghost', 'Batal', 'ghost', 40, 252],
  ['Button/Destructive', 'Hapus kartu dari CSV', 'destructive', 40, 318],
];
for (const [compName, label, variant, bx, by] of btnSpecs) {
  const bFrame = addButton(ds03, null, { label, x: bx, y: by, w: 350, h: 50, variant });
  cmd('node.set', { ids: [ref(bFrame)], name: compName });
  cmd('component.create', { ids: [ref(bFrame)] });
}

// Segmented Control specimen
makeText({ parent: ds03, text: 'Segmented Control (Tema · Furigana · Mode)', x: 40, y: 392, size: 12, weight: 'SemiBold', color: C['text/muted'] });
addSegmentedControl(ds03, null, { items: ['Selalu', 'Ketuk', 'Mati'], activeIndex: 1, x: 40, y: 416, w: 350, h: 44 });
addSegmentedControl(ds03, null, { items: ['Campur', 'Kana', 'Kanji', 'Kotoba'], activeIndex: 0, x: 40, y: 472, w: 350, h: 44 });

// OptionCard states
const optStates = [
  ['OptionCard/Default', '1', 'pelajar, mahasiswa', C['bg/surface'], C['border/subtle'], C['text/ink'], null],
  ['OptionCard/Correct', '1', 'pelajar, mahasiswa', C['status/success-bg'], C['status/success'], C['status/success-text'], 'Icon/CheckCircle'],
  ['OptionCard/Wrong', '2', 'karyawan kantor', C['status/error-bg'], C['status/error'], C['status/error-text'], 'Icon/XCircle'],
];
optStates.forEach(([name, num, text, fill, stroke, col, iconName], i) => {
  const oy = 120 + i * 70;
  const opt = makeFrame({ parent: ds03, x: 430, y: oy, w: 350, h: 58, name, fill, stroke, radius: 10 });
  makeText({ parent: opt, text, x: 16, y: 19, w: 290, size: 15, weight: 'Medium', color: col });
  if (iconName) {
    makeIcon({ parent: opt, iconName, x: 314, y: 19, size: 20, color: stroke });
  }
});

// Listening Card specimen
const listenDemo = makeFrame({
  parent: ds03,
  x: 430,
  y: 350,
  w: 350,
  h: 88,
  name: 'Card/ListeningDrill',
  fill: C['bg/surface'],
  stroke: C['accent/indicator'],
  radius: 12,
});
makeText({ parent: listenDemo, text: 'Latihan dengar', x: 16, y: 14, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: listenDemo, text: 'Drill Pendengaran Kotoba', x: 16, y: 31, size: 14, weight: 'SemiBold', color: C['text/ink'] });
makeText({ parent: listenDemo, text: 'Dengarkan suara Jepang lalu pilih artinya', x: 16, y: 52, w: 280, size: 11, color: C['text/muted'] });
makeIcon({ parent: listenDemo, iconName: 'Icon/Volume', x: 312, y: 34, size: 20, color: C['accent/text'] });

// DeepSeek AI Card specimen
const aiDemo = makeFrame({
  parent: ds03,
  x: 430,
  y: 456,
  w: 350,
  h: 164,
  name: 'Card/DeepSeekAI',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
makeText({ parent: aiDemo, text: 'API key DeepSeek (hanya disimpan di HP ini)', x: 16, y: 14, w: 220, size: 13, weight: 'Medium', color: C['text/ink'] });
const aiBadge = makeFrame({ parent: aiDemo, x: 256, y: 12, w: 78, h: 24, fill: C['bg/surface-alt'], radius: 999, name: 'Badge/Status' });
makeText({ parent: aiBadge, text: 'Aktif', x: 0, y: 5, w: 78, size: 11, weight: 'SemiBold', color: C['accent/text'], align: 'center' });
const aiInp = makeFrame({ parent: aiDemo, x: 16, y: 52, w: 318, h: 42, fill: C['bg/canvas'], stroke: C['accent/indicator'], radius: 10, name: 'Input/Key' });
makeText({ parent: aiInp, text: '•••••••• (tersimpan lokal)', x: 12, y: 12, w: 290, size: 13, color: C['text/muted'] });
addButton(aiDemo, null, { label: 'Simpan key', x: 16, y: 106, w: 154, h: 42, variant: 'primary', fontSize: 13 });
addButton(aiDemo, null, { label: 'Tes koneksi', x: 180, y: 106, w: 154, h: 42, variant: 'secondary', fontSize: 13 });

// v0.9.0 - v0.9.1 Component Specimens on DS-03
makeText({ parent: ds03, text: 'Komponen v0.9.0 – v0.9.1 (Mode Motor, Mnemonik 2-Baris, Kanji Confuser, Komponen Bersuara)', x: 40, y: 650, size: 13, weight: 'Bold', color: C['accent/text'] });

// 1. Mini-Player Mode Motor
const mpSpec = makeFrame({ parent: ds03, x: 40, y: 682, w: 350, h: 54, name: 'Component/MiniPlayerBar', fill: C['accent/primary'], radius: 14 });
makeText({ parent: mpSpec, text: '味 · rasa (2/23)', x: 16, y: 17, w: 220, size: 13, weight: 'SemiBold', family: FONT_JP, color: C['accent/on-primary'] });
makeText({ parent: mpSpec, text: '▶', x: 266, y: 15, w: 30, size: 14, weight: 'Bold', color: C['accent/on-primary'], align: 'center' });
makeIcon({ parent: mpSpec, iconName: 'Icon/X', x: 310, y: 18, size: 18, color: C['accent/on-primary'] });

// 2. Voiced Component Chips
const vcWrap = makeFrame({ parent: ds03, x: 40, y: 752, w: 350, h: 92, name: 'Component/VoicedComponentChip', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 12 });
makeText({ parent: vcWrap, text: 'Komponen kanji bersuara (149/149)', x: 14, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
const vc1 = makeFrame({ parent: vcWrap, x: 14, y: 36, w: 152, h: 40, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 10 });
makeText({ parent: vc1, text: '亻 にんべん · orang', x: 10, y: 11, w: 112, size: 11, weight: 'SemiBold', family: FONT_JP, color: C['text/ink'] });
makeIcon({ parent: vc1, iconName: 'Icon/Volume', x: 128, y: 12, size: 15, color: C['accent/text'] });
const vc2 = makeFrame({ parent: vcWrap, x: 176, y: 36, w: 152, h: 40, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 10 });
makeText({ parent: vc2, text: '木 き · pohon', x: 10, y: 11, w: 112, size: 11, weight: 'SemiBold', family: FONT_JP, color: C['text/ink'] });
makeIcon({ parent: vc2, iconName: 'Icon/Volume', x: 128, y: 12, size: 15, color: C['accent/text'] });

// 3. 2-Row WaniKani-Indo Mnemonic Card
const mnSpec = makeFrame({ parent: ds03, x: 430, y: 682, w: 350, h: 162, name: 'Component/KanjiMnemonic2Row', fill: C['bg/surface'], stroke: C['accent/indicator'], radius: 14 });
makeText({ parent: mnSpec, text: 'Cara mengingat', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: mnSpec, text: 'Gambaran arti', x: 16, y: 34, size: 10, weight: 'Bold', color: C['text/muted'] });
makeText({ parent: mnSpec, text: 'Orang (亻) bersandar di bawah pohon (木) rindang untuk istirahat.', x: 16, y: 50, w: 318, size: 12, lineHeight: 17, color: C['text/ink'] });
makeRect({ parent: mnSpec, x: 16, y: 94, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: mnSpec, text: 'Cara ingat bacaan', x: 16, y: 104, size: 10, weight: 'Bold', color: C['text/muted'] });
makeText({ parent: mnSpec, text: 'KYUU (きゅう): istirahat bikin antrean ("kyuu") kerja berhenti.', x: 16, y: 120, w: 318, size: 12, lineHeight: 17, color: C['text/ink'] });

// 4. Kanji Confuser 2-Column Card
const cfSpec = makeFrame({ parent: ds03, x: 40, y: 866, w: 350, h: 124, name: 'Component/KanjiConfuserPair', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14 });
makeText({ parent: cfSpec, text: 'Sering tertukar', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['status/error-text'] });
const cfL = makeFrame({ parent: cfSpec, x: 16, y: 34, w: 152, h: 74, fill: C['status/success-bg'], stroke: C['status/success'], radius: 10 });
makeText({ parent: cfL, text: '待', x: 0, y: 8, w: 152, size: 28, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: cfL, text: 'menunggu · ま.つ', x: 0, y: 46, w: 152, size: 11, color: C['status/success-text'], align: 'center' });
const cfR = makeFrame({ parent: cfSpec, x: 182, y: 34, w: 152, h: 74, fill: C['status/error-bg'], stroke: C['status/error'], radius: 10 });
makeText({ parent: cfR, text: '持', x: 0, y: 8, w: 152, size: 28, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: cfR, text: 'membawa · も.つ', x: 0, y: 46, w: 152, size: 11, color: C['status/error-text'], align: 'center' });

function addSearchAndFilters(screen, name, active) {
  const box = makeFrame({ parent: screen, x: 20, y: 112, w: 350, h: 46, name: `${name}/SearchInput`, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 10 });
  trackTouchTarget(name, 'SearchInput', 20, 112, 350, 46);
  makeIcon({ parent: box, iconName: 'Icon/Search', x: 14, y: 14, size: 18, color: C['text/muted'] });
  makeText({ parent: box, text: 'Cari kata, bacaan, romaji, arti…', x: 42, y: 14, w: 294, size: 14, color: C['text/muted'] });
  const chips = {};
  let fx = 20;
  [['Semua', 58], ['Kana', 50], ['Kanji', 52], ['Kotoba', 60], ['Pola', 50], ['Lemah', 54]].forEach(([lbl, w]) => {
    const on = lbl === active;
    const pill = makeFrame({ parent: screen, x: fx, y: 172, w, h: 44, name: `${name}/Filter/${lbl}`, fill: on ? C['bg/surface-alt'] : C['bg/surface'], stroke: on ? C['accent/text'] : C['border/subtle'], strokeWeight: on ? 2 : 1, radius: 999 });
    trackTouchTarget(name, `Filter:${lbl}`, fx, 172, w, 44);
    makeText({ parent: pill, text: lbl, x: 0, y: 13, w, size: 12, weight: 'SemiBold', color: on ? C['accent/text'] : C['text/muted'], align: 'center' });
    chips[lbl] = pill;
    fx += w + 2.8;
  });
  return chips;
}

function addTag(parent, x, y, w, text) {
  const t = makeFrame({ parent, x, y, w, h: 24, fill: C['bg/surface-alt'], radius: 999 });
  makeText({ parent: t, text, x: 0, y: 5, w, size: 10, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
}

function addListRow(parent, screenName, { y, term, reading, meaning, stage, stageLabel, tag }) {
  const row = makeFrame({ parent, x: 20, y, w: 350, h: 66, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 10, name: `${screenName}/Row/${term}` });
  makeText({ parent: row, text: term, x: 14, y: 9, size: 18, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: row, text: reading, x: 20 + term.length * 18, y: 15, w: 120, size: 11, family: FONT_JP, color: C['text/muted'] });
  makeText({ parent: row, text: meaning, x: 14, y: 38, w: 200, size: 13, color: C['text/ink'] });
  // Stage sits on the right in a column (label above dots), like .row-stage in main.rs.
  makeText({ parent: row, text: stageLabel, x: 190, y: 14, w: 110, size: 11, weight: 'SemiBold', align: 'right', color: stage >= 3 ? XL.band : C['text/muted'] });
  for (let i = 0; i < 5; i++) {
    makeRect({ parent: row, x: 255 + i * 9, y: 37, w: 7, h: 7, radius: 2, fill: i < stage ? XL.st[Math.min(stage, 4)] : XL.st[0], name: `Stage_${i + 1}` });
  }
  if (tag) addTag(row, 238, 34, 72, tag);
  makeIcon({ parent: row, iconName: 'Icon/ChevronRight', x: 318, y: 24, size: 18, color: C['text/muted'] });
  return row;
}

// --- Artboard DS-04: Papan Stasiun (token tambahan, papan nama, pita, rute) ---
const ds04 = makeFrame({ x: 3600, y: 0, w: 1120, h: 900, name: 'DS-04 Papan Stasiun', fill: C['bg/canvas'], radius: 16 });
makeText({ parent: ds04, text: 'Papan Stasiun · v0.12.1 redesign', x: 40, y: 36, size: 12, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: ds04, text: 'Modul datar, papan nama, pita, dan tangga warna tahap', x: 40, y: 56, size: 24, weight: 'Bold', color: C['text/ink'] });
makeText({ parent: ds04, text: 'Tanpa bayangan: modul memakai garis 1 px dan sudut 10 px. Satu hirarki per layar: papan nama atau soal, lalu modul pendukung.', x: 40, y: 92, w: 900, size: 14, color: C['text/muted'] });
[['Indigo Terang', X.washi, '#F4F6FA', 40], ['Indigo Gelap', X.dusk, '#0E131D', 580]].forEach(([title, set, bg, ox]) => {
  const panel = makeFrame({ parent: ds04, x: ox, y: 140, w: 500, h: 250, name: `DS-04/${title}`, fill: bg, stroke: set.lineStrong, radius: 12 });
  const ink = bg === '#0E131D' ? '#F1F5FB' : '#111827';
  makeText({ parent: panel, text: title, x: 16, y: 14, size: 13, weight: 'Bold', color: ink });
  [['band', set.band], ['line-strong', set.lineStrong], ['weak', set.weak], ['weak-soft', set.weakSoft]].forEach(([n, hex], i) => {
    makeRect({ parent: panel, x: 16 + i * 118, y: 44, w: 104, h: 48, radius: 8, fill: hex, stroke: set.lineStrong, name: `Token/${n}` });
    makeText({ parent: panel, text: `${n} ${hex}`, x: 16 + i * 118, y: 98, w: 112, size: 10, color: ink });
  });
  makeText({ parent: panel, text: 'Tangga tahap SRS (st0 sampai st4)', x: 16, y: 136, size: 12, weight: 'SemiBold', color: ink });
  set.st.forEach((hex, i) => {
    makeRect({ parent: panel, x: 16 + i * 94, y: 160, w: 82, h: 40, radius: 8, fill: hex, name: `Token/st${i}` });
    makeText({ parent: panel, text: `st${i} ${hex}`, x: 16 + i * 94, y: 206, w: 90, size: 10, color: ink });
  });
});
makeText({ parent: ds04, text: 'Papan nama dan pita', x: 40, y: 420, size: 14, weight: 'Bold', color: C['text/ink'] });
const dsPlate = modBox(ds04, 40, 450, 350, 222, 'DS-04/PapanNama');
makeEllipse({ parent: dsPlate, x: 14, y: 12, w: 30, h: 30, fill: C['bg/surface'], stroke: XL.band, strokeWeight: 2 });
makeText({ parent: dsPlate, text: 'N5', x: 14, y: 20, w: 30, size: 11, weight: 'Bold', color: XL.band, align: 'center' });
makeText({ parent: dsPlate, text: 'Kanji', x: 0, y: 19, w: 350, size: 13, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
makeText({ parent: dsPlate, text: '行', x: 0, y: 38, w: 350, size: 84, weight: 'Medium', family: FONT_JP, color: C['text/ink'], align: 'center' });
chipBtn(dsPlate, 123, 152, 'Dengar');
const dsBand = makeFrame({ parent: dsPlate, x: 0, y: 184, w: 348, h: 36, fill: XL.band });
makeText({ parent: dsBand, text: '←  来', x: 16, y: 8, w: 100, size: 16, family: FONT_JP, color: '#FFFFFF' });
makeText({ parent: dsBand, text: 'Kartu baru  3  dari 10', x: 160, y: 10, w: 172, size: 12, weight: 'SemiBold', color: '#FFFFFF', align: 'right' });
makeText({ parent: ds04, text: 'Jalur ujian (route_line) dan baris modul', x: 430, y: 420, size: 14, weight: 'Bold', color: C['text/ink'] });
routeModule(ds04, 450, 430);
const dsRows = modBox(ds04, 430, 624, 350, 114, 'DS-04/Baris');
listRow(dsRows, null, { y: 0, title: '8 kartu lemah', sub: 'Sering salah, latih sebelum kartu baru', go: 'Latih', titleColor: XL.weak, first: true });
listRow(dsRows, null, { y: 56, title: 'Mode Motor', sub: 'Dengar kartu tanpa melihat layar', go: 'Putar' });
makeText({ parent: ds04, text: 'Ilustrasi garis', x: 820, y: 420, size: 14, weight: 'Bold', color: C['text/ink'] });
makeText({ parent: ds04, text: 'Lima ilustrasi (papan nama, rel kosong, karcis, kereta tiba, buku catatan) hanya muncul di momen pertama, kosong, selesai, atau galat. Maksimal satu per layar, tidak pernah di layar tugas, daftar, atau Mode Motor. Contoh: layar 18, 19, 21.', x: 820, y: 450, w: 260, size: 12, color: C['text/muted'], lineHeight: 18 });

// ===========================================================================
// PAGE 2: 22 MOBILE SCREENS (390 × 844) — 1:1 WITH KOTODAMA REDESIGN PAPAN STASIUN
// ===========================================================================
cmd('page.select', { id: ref(screensPage) });
cmd('proto.settings', { width: 390, height: 844, background: '#0E131D' });

const SCREEN_GAP = 60;
const sx = (idx) => idx * (SAFE.width + SCREEN_GAP);

const screenDefs = [
  ['s01', '01 Beranda'],
  ['s02', '02 Drill'],
  ['s03', '03 Drill — Umpan Balik'],
  ['s04', '04 Ringkasan sesi'],
  ['s05', '05 Telusuri'],
  ['s06', '06 Detail Kartu'],
  ['s07', '07 Pengaturan'],
  ['s08', '08 Impor CSV'],
  ['s09', '09 Impor selesai'],
  ['s10', '10 Mode Motor (Shadowing)'],
  ['s11', '11 Telusuri — Bab Kotoba'],
  ['s12', '12 Telusuri — Partikel N5'],
  ['s13', '13 Detail Kanji'],
  ['s14', '14 Drill Kanji — Umpan Balik'],
  ['s15', '15 Progres'],
  ['s16', '16 Telusuri — Kanji'],
  ['s17', '17 Kartu baru'],
  ['s18', '18 Pengantar'],
  ['s19', '19 Ringkasan, semua benar'],
  ['s20', '20 Latihan bebas'],
  ['s21', '21 Kartu lemah, ajakan cerita'],
  ['s22', '22 Progres, bagian bawah'],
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

cmd('proto.flow.add', { start: ref(S.s01), name: 'Alur Utama Kotodama v0.10.0' });

const links = [];

// ---------------------------------------------------------------------------
// Papan Stasiun building blocks (mirror crates/app/src/components.rs + main.rs CSS)
// ---------------------------------------------------------------------------
function modBox(parent, x, y, w, h, name) {
  return makeFrame({ parent, x, y, w, h, name, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 10 });
}
function tabLabel(parent, text, x = 16, y = 12) {
  makeText({ parent, text, x, y, size: 12, weight: 'SemiBold', color: C['text/muted'] });
}
function toolBar(screen, name, label, fillW) {
  const x = makeFrame({ parent: screen, x: 4, y: 54, w: 44, h: 44, name: `${name}/Close`, fill: 'none', radius: 10 });
  trackTouchTarget(name, 'Keluar dari latihan', 4, 54, 44, 44);
  makeIcon({ parent: x, iconName: 'Icon/X', x: 13, y: 13, size: 18, color: C['text/ink'] });
  makeRect({ parent: screen, x: 56, y: 73, w: 236, h: 6, radius: 999, fill: XL.st[0], name: `${name}/Track` });
  makeRect({ parent: screen, x: 56, y: 73, w: fillW, h: 6, radius: 999, fill: C['accent/indicator'], name: `${name}/Fill` });
  makeText({ parent: screen, text: label, x: 300, y: 68, w: 70, size: 13, weight: 'Medium', color: C['text/muted'], align: 'right' });
  makeRect({ parent: screen, x: 0, y: 104, w: 390, h: 1, fill: C['border/subtle'], name: `${name}/AppBarBorder` });
  return x;
}
function plainBar(screen, name, title, chip) {
  makeText({ parent: screen, text: title, x: 20, y: 63, w: 220, size: 20, weight: 'Bold', color: C['text/ink'], name: `${name}/Title` });
  if (chip) {
    const w = Math.round(chip.length * 7 + 28);
    const c = makeFrame({ parent: screen, x: 370 - w, y: 62, w, h: 28, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 999, name: `${name}/Chip` });
    makeText({ parent: c, text: chip, x: 0, y: 6, w, size: 13, weight: 'SemiBold', color: C['accent/text'], align: 'center' });
  }
  makeRect({ parent: screen, x: 0, y: 104, w: 390, h: 1, fill: C['border/subtle'], name: `${name}/AppBarBorder` });
}
function chipBtn(parent, x, y, label) {
  const c = makeFrame({ parent, x, y, w: 104, h: 28, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 999, name: 'Chip/Dengar' });
  makeIcon({ parent: c, iconName: 'Icon/Volume', x: 10, y: 6, size: 16, color: C['accent/text'] });
  makeText({ parent: c, text: label, x: 36, y: 6, w: 62, size: 13, weight: 'SemiBold', color: C['accent/text'] });
  return c;
}
function listRow(parent, screenName, { y, w = 350, title, sub, go, titleColor, first = false, absY }) {
  const r = makeFrame({ parent, x: 0, y, w, h: 56, fill: 'none', name: `Row/${title}` });
  if (!first) makeRect({ parent: r, x: 0, y: 0, w, h: 1, fill: C['border/subtle'] });
  makeText({ parent: r, text: title, x: 16, y: sub ? 9 : 18, w: 230, size: 15, weight: 'Medium', color: titleColor || C['text/ink'] });
  if (sub) makeText({ parent: r, text: sub, x: 16, y: 31, w: 250, size: 12, color: C['text/muted'] });
  if (go) makeText({ parent: r, text: go, x: w - 96, y: 19, w: 80, size: 14, weight: 'SemiBold', color: C['accent/text'], align: 'right' });
  if (screenName && absY !== undefined) trackTouchTarget(screenName, `Row:${title}`, 20, absY, w, 56);
  return r;
}
function dockButton(screen, name, label, y = 742, variant = 'primary') {
  return addButton(screen, name, { label, x: 20, y, w: 350, h: 52, variant, fontSize: 16 });
}
function textButton(screen, name, label, y) {
  const b = makeFrame({ parent: screen, x: 95, y, w: 200, h: 44, fill: 'none', radius: 10, name: `Button/text/${label}` });
  trackTouchTarget(name, `Btn:${label}`, 95, y, 200, 44);
  makeText({ parent: b, text: label, x: 0, y: 12, w: 200, size: 15, weight: 'SemiBold', color: C['accent/text'], align: 'center' });
  return b;
}
function stageDots(parent, x, y, stage, label) {
  for (let i = 0; i < 4; i++) {
    makeRect({ parent, x: x + i * 10, y: y + 5, w: 8, h: 8, radius: 2, fill: i < stage ? XL.st[Math.min(stage, 4)] : XL.st[0], name: `Stage_${i + 1}` });
  }
  makeText({ parent, text: label, x: x + 46, y, size: 13, weight: 'Medium', color: C['text/muted'] });
}
function routeModule(screen, y, x = 20) {
  const m = modBox(screen, x, y, 350, 158, 'Beranda/Jalur');
  tabLabel(m, 'Jalur ke JLPT N5 · Minggu, 4 Juli 2027');
  const ry = 44; // route top inside module
  makeRect({ parent: m, x: 25, y: ry + 13, w: 300, h: 6, radius: 3, fill: XL.st[1], name: 'Route/Line' });
  makeRect({ parent: m, x: 25, y: ry + 13, w: 102, h: 6, radius: 3, fill: C['accent/primary'], name: 'Route/Done' });
  const stns = [
    { x: 25, kind: 'ok', a: 'Kana', b: '208/208', lx: 16, al: 'left' },
    { x: 25 + 0.36 * 300, kind: 'now', a: 'Kanji N5', b: '41/108', al: 'center' },
    { x: 25 + 0.66 * 300, kind: 'todo', a: 'Kotoba N5', b: '148/698', al: 'center' },
    { x: 325, kind: 'end', a: 'Ujian', b: '208 hari', lx: 234, al: 'right' },
  ];
  stns.forEach((s) => {
    const d = s.kind === 'now' ? 26 : 18;
    const cy = ry + 16 - d / 2;
    if (s.kind === 'end') {
      makeFrame({ parent: m, x: s.x - 9, y: cy, w: 18, h: 18, fill: C['bg/surface'], stroke: C['text/ink'], strokeWeight: 3, radius: 4, name: 'Station/Ujian' });
    } else {
      makeEllipse({
        parent: m, x: s.x - d / 2, y: cy, w: d, h: d,
        fill: s.kind === 'ok' ? C['accent/primary'] : C['bg/surface'],
        stroke: s.kind === 'ok' ? C['accent/primary'] : s.kind === 'now' ? C['accent/primary'] : XL.lineStrong,
        strokeWeight: s.kind === 'now' ? 6 : 3, name: `Station/${s.a}`,
      });
    }
    const lw = 100;
    const lx = s.lx !== undefined ? s.lx : s.x + 16 - lw / 2;
    makeText({ parent: m, text: s.a, x: lx, y: ry + 36, w: s.al === 'center' ? lw : 100, size: 12, weight: 'SemiBold', color: C['text/ink'], align: s.al });
    makeText({ parent: m, text: s.b, x: lx, y: ry + 51, w: s.al === 'center' ? lw : 100, size: 11, color: C['text/muted'], align: s.al });
  });
  makeText({ parent: m, text: 'Perlu 10 kartu baru per hari', x: 16, y: 126, w: 210, size: 13, color: C['text/muted'] });
  makeIcon({ parent: m, iconName: 'Icon/Check', x: 224, y: 125, size: 16, color: C['status/success'] });
  makeText({ parent: m, text: 'Sesuai jadwal', x: 244, y: 126, w: 90, size: 13, weight: 'SemiBold', color: C['status/success'], align: 'right' });
  return m;
}

// ---------------------------------------------------------------------------
// SCREEN 01: BERANDA (Papan Stasiun: jalur, papan "Hari ini", Latihan lain)
// ---------------------------------------------------------------------------
const Q01 = '01 Beranda';
plainBar(S.s01, Q01, 'Kotodama', '6 hari berturut');
routeModule(S.s01, 116);

const plate = makeFrame({ parent: S.s01, x: 20, y: 286, w: 350, h: 206, fill: C['bg/surface'], stroke: XL.band, strokeWeight: 2, radius: 12, name: 'Beranda/Papan' });
makeText({ parent: plate, text: 'Hari ini', x: 16, y: 14, size: 28, weight: 'Bold', color: C['text/ink'] });
makeText({ parent: plate, text: 'Selasa, 8 Des', x: 200, y: 25, w: 134, size: 13, color: C['text/muted'], align: 'right' });
makeText({ parent: plate, text: '24 kartu: 14 ulangan, 10 baru. Sekitar 9 menit.', x: 16, y: 54, w: 318, size: 15, color: C['text/muted'] });
const band = makeFrame({ parent: plate, x: 0, y: 90, w: 346, h: 34, fill: XL.band, name: 'Papan/Pita' });
makeText({ parent: band, text: 'Kemarin 18 kartu', x: 16, y: 9, w: 150, size: 12, weight: 'SemiBold', color: '#FFFFFF' });
makeText({ parent: band, text: 'Besok sekitar 20', x: 180, y: 9, w: 150, size: 12, weight: 'SemiBold', color: '#FFFFFF', align: 'right' });
const homeStart = addButton(plate, Q01, { label: 'Mulai latihan', x: 16, y: 138, w: 314, h: 52, variant: 'primary', fontSize: 16 });
trackTouchTarget(Q01, 'Mulai latihan', 36, 424, 314, 52);

const more = modBox(S.s01, 20, 506, 350, 224, 'Beranda/LatihanLain');
listRow(more, Q01, { y: 0, title: '8 kartu lemah', sub: 'Sering salah, latih sebelum kartu baru', go: 'Latih', titleColor: XL.weak, first: true, absY: 506 });
listRow(more, Q01, { y: 56, title: 'Latihan bebas', sub: 'Pilih jumlah, tipe, dan sumber soal', go: 'Atur', absY: 562 });
listRow(more, Q01, { y: 112, title: 'Mode Motor', sub: 'Dengar kartu tanpa melihat layar', go: 'Putar', absY: 618 });
listRow(more, Q01, { y: 168, title: 'Pola dan partikel', sub: 'Partikel, konjugasi, pola kalimat', go: 'Buka', absY: 674 });
addBottomNav(S.s01, Q01, 'home');
links.push({ from: homeStart, to: S.s17 }, { from: more, to: S.s20 });

// ---------------------------------------------------------------------------
// SCREEN 02: DRILL (soal pilihan ganda, bingkai papan tanpa pita)
// ---------------------------------------------------------------------------
const Q02 = '02 Drill';
const s02Close = toolBar(S.s02, Q02, '7 dari 24', 68);
links.push({ from: s02Close, to: S.s01 });
const q = modBox(S.s02, 20, 116, 350, 216, 'Drill/Soal');
stageDots(q, 16, 16, 1, 'Belajar 1');
chipBtn(q, 230, 12, 'Dengar');
makeText({ parent: q, text: '行く', x: 0, y: 50, w: 350, size: 80, weight: 'Medium', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: q, text: 'Bagaimana cara membacanya?', x: 0, y: 172, w: 350, size: 15, color: C['text/muted'], align: 'center' });
['かえる', 'いく', 'くる', 'あるく'].forEach((w, i) => {
  const oy = 344 + i * 72;
  const opt = makeFrame({ parent: S.s02, x: 20, y: oy, w: 350, h: 60, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 10, name: `Drill/Option_${i + 1}` });
  trackTouchTarget(Q02, `Option_${i + 1}`, 20, oy, 350, 60);
  makeFrame({ parent: opt, x: 16, y: 18, w: 24, h: 24, fill: 'none', stroke: XL.lineStrong, radius: 6, name: 'Key' });
  makeText({ parent: opt, text: String(i + 1), x: 16, y: 22, w: 24, size: 12, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
  makeText({ parent: opt, text: w, x: 56, y: 15, w: 280, size: 22, family: FONT_JP, color: C['text/ink'] });
  links.push({ from: opt, to: S.s03 });
});
textButton(S.s02, Q02, 'Saya belum tahu', 750);

// ---------------------------------------------------------------------------
// SCREEN 03: DRILL, UMPAN BALIK (salah; jawaban dan pilihanmu berdampingan)
// ---------------------------------------------------------------------------
const Q03 = '03 Drill — Umpan Balik';
const s03Close = toolBar(S.s03, Q03, '7 dari 25', 68);
links.push({ from: s03Close, to: S.s01 });
const verdict = makeFrame({ parent: S.s03, x: 20, y: 116, w: 350, h: 64, fill: XL.weakSoft, stroke: XL.weak, strokeWeight: 2, radius: 10, name: 'Feedback/Belum' });
makeIcon({ parent: verdict, iconName: 'Icon/XCircle', x: 14, y: 19, size: 24, color: XL.weak });
makeText({ parent: verdict, text: 'Belum tepat', x: 50, y: 11, w: 280, size: 16, weight: 'Bold', color: XL.weak });
makeText({ parent: verdict, text: 'Kartu ini muncul lagi sebelum sesi selesai.', x: 50, y: 33, w: 290, size: 12, color: C['text/ink'] });
const pair = modBox(S.s03, 20, 192, 350, 164, 'Feedback/Pasangan');
makeRect({ parent: pair, x: 174, y: 12, w: 1, h: 140, fill: C['border/subtle'] });
[
  [0, 'Jawaban', C['status/success-text'], 'いく', '行く', 'pergi'],
  [175, 'Pilihanmu', XL.weak, 'くる', '来る', 'datang'],
].forEach(([dx, lab, col, w, k, m]) => {
  makeText({ parent: pair, text: lab, x: dx + 16, y: 14, size: 12, weight: 'SemiBold', color: col });
  makeText({ parent: pair, text: w, x: dx + 16, y: 40, size: 28, weight: 'Medium', family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: pair, text: k, x: dx + 16, y: 84, size: 17, family: FONT_JP, color: C['text/muted'] });
  makeText({ parent: pair, text: m, x: dx + 16, y: 116, size: 14, color: C['text/muted'] });
});
const exm = modBox(S.s03, 20, 368, 350, 118, 'Feedback/Contoh');
tabLabel(exm, 'Contoh kalimat');
makeText({ parent: exm, text: 'がっこう　い', x: 16, y: 38, size: 10, family: FONT_JP, color: C['accent/text'] });
makeText({ parent: exm, text: '学校に行きます。', x: 16, y: 50, w: 318, size: 20, family: FONT_JP, color: C['text/ink'] });
makeText({ parent: exm, text: 'Saya pergi ke sekolah.', x: 16, y: 84, w: 318, size: 14, color: C['text/muted'] });
const storyRow = modBox(S.s03, 20, 498, 350, 58, 'Feedback/CeritaSaya');
listRow(storyRow, Q03, { y: 0, title: 'Cerita Saya untuk 行く', sub: 'Tulis cara membedakannya dari 来る', go: 'Tulis', first: true, absY: 498 });
const s03Next = dockButton(S.s03, Q03, 'Lanjut');
links.push({ from: s03Next, to: S.s04 });

// ---------------------------------------------------------------------------
// SCREEN 04: RINGKASAN SESI
// ---------------------------------------------------------------------------
const Q04 = '04 Ringkasan sesi';
plainBar(S.s04, Q04, 'Ringkasan sesi');
const score = modBox(S.s04, 20, 116, 350, 176, 'Ringkasan/Skor');
makeText({ parent: score, text: '22 dari 24 benar', x: 16, y: 16, w: 318, size: 28, weight: 'Bold', color: C['text/ink'] });
makeText({ parent: score, text: '9 menit. 10 kartu baru sudah dikenalkan.', x: 16, y: 54, w: 318, size: 14, color: C['text/muted'] });
tabLabel(score, 'Kanji N5', 16, 92);
makeRect({ parent: score, x: 16, y: 120, w: 318, h: 6, radius: 3, fill: XL.st[1] });
makeRect({ parent: score, x: 16, y: 120, w: 121, h: 6, radius: 3, fill: C['accent/indicator'] });
makeRect({ parent: score, x: 137, y: 120, w: 10, h: 6, radius: 3, fill: C['accent/primary'] });
makeText({ parent: score, text: '41 → 44 dari 108', x: 16, y: 138, w: 200, size: 13, weight: 'SemiBold', color: C['text/ink'] });
makeText({ parent: score, text: 'Sesuai jadwal', x: 214, y: 138, w: 120, size: 13, weight: 'SemiBold', color: C['status/success'], align: 'right' });
const miss = modBox(S.s04, 20, 304, 350, 150, 'Ringkasan/PerluDiulang');
tabLabel(miss, 'Perlu diulang (2)');
[['行く', 'いく', 'pergi'], ['待つ', 'まつ', 'menunggu']].forEach(([k, r, m], i) => {
  const ry = 34 + i * 56;
  makeRect({ parent: miss, x: 0, y: ry, w: 350, h: 1, fill: C['border/subtle'] });
  makeText({ parent: miss, text: k, x: 16, y: ry + 14, w: 64, size: 20, family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: miss, text: r, x: 84, y: ry + 8, w: 200, size: 15, family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: miss, text: m, x: 84, y: ry + 31, w: 200, size: 12, color: C['text/muted'] });
  trackTouchTarget(Q04, `Miss:${k}`, 20, 304 + ry, 350, 56);
});
makeText({ parent: S.s04, text: 'Besok sekitar 20 kartu. Dua kartu di atas ikut masuk.', x: 24, y: 468, w: 342, size: 13, color: C['text/muted'] });
const s04Retry = dockButton(S.s04, Q04, 'Ulangi 2 kartu salah', 700);
const s04Home = textButton(S.s04, Q04, 'Ke Beranda', 758);
links.push({ from: s04Retry, to: S.s02 }, { from: s04Home, to: S.s01 });

// ---------------------------------------------------------------------------
// SCREEN 17: KARTU BARU (pengantar kartu: papan nama + pita)
// ---------------------------------------------------------------------------
const P17 = '17 Kartu baru';
const s17Close = toolBar(S.s17, P17, '3 dari 24', 30);
links.push({ from: s17Close, to: S.s01 });
const sign = modBox(S.s17, 20, 116, 350, 226, 'KartuBaru/Papan');
makeEllipse({ parent: sign, x: 14, y: 12, w: 30, h: 30, fill: C['bg/surface'], stroke: XL.band, strokeWeight: 2, name: 'Papan/Level' });
makeText({ parent: sign, text: 'N5', x: 14, y: 20, w: 30, size: 11, weight: 'Bold', color: XL.band, align: 'center' });
makeText({ parent: sign, text: 'Kanji', x: 0, y: 19, w: 350, size: 13, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
makeText({ parent: sign, text: '行', x: 0, y: 38, w: 350, size: 84, weight: 'Medium', family: FONT_JP, color: C['text/ink'], align: 'center' });
chipBtn(sign, 123, 152, 'Dengar');
const sband = makeFrame({ parent: sign, x: 0, y: 186, w: 348, h: 38, fill: XL.band, name: 'Papan/Pita' });
trackTouchTarget(P17, 'Kartu sebelumnya', 20, 302, 120, 44);
makeText({ parent: sband, text: '←  来', x: 16, y: 8, w: 100, size: 16, family: FONT_JP, color: '#FFFFFF' });
makeText({ parent: sband, text: 'Kartu baru  3  dari 10', x: 160, y: 11, w: 172, size: 12, weight: 'SemiBold', color: '#FFFFFF', align: 'right' });
const facts = modBox(S.s17, 20, 354, 350, 124, 'KartuBaru/Fakta');
[['Arti', 'pergi; baris'], ['Kun', 'い(く)、おこな(う)'], ['On', 'コウ、ギョウ']].forEach(([k, v], i) => {
  makeText({ parent: facts, text: k, x: 16, y: 18 + i * 32, size: 13, color: C['text/muted'] });
  makeText({ parent: facts, text: v, x: 72, y: 16 + i * 32, w: 262, size: 16, family: FONT_JP, color: C['text/ink'] });
});
const ex17 = modBox(S.s17, 20, 490, 350, 96, 'KartuBaru/ContohKotoba');
tabLabel(ex17, 'Contoh kotoba');
makeText({ parent: ex17, text: 'い', x: 16, y: 34, size: 9, family: FONT_JP, color: C['accent/text'] });
makeText({ parent: ex17, text: '行きます', x: 16, y: 44, size: 20, family: FONT_JP, color: C['text/ink'] });
makeText({ parent: ex17, text: 'pergi (bentuk sopan)', x: 16, y: 72, size: 13, color: C['text/muted'] });
const cs17 = modBox(S.s17, 20, 598, 350, 58, 'KartuBaru/CeritaSaya');
listRow(cs17, P17, { y: 0, title: 'Cerita Saya', sub: 'Belum ada. Tulis dengan kata-katamu sendiri.', go: 'Tulis', first: true, absY: 598 });
const s17Test = dockButton(S.s17, P17, 'Uji kartu ini');
links.push({ from: s17Test, to: S.s02 });

// ---------------------------------------------------------------------------
// SCREEN 18: PENGANTAR (pertama kali buka, Papan nama stasiun)
// ---------------------------------------------------------------------------
const P18 = '18 Pengantar';
plainBar(S.s18, P18, 'Kotodama');
const board = makeFrame({ parent: S.s18, x: 45, y: 170, w: 300, h: 130, fill: C['bg/surface'], stroke: XL.band, strokeWeight: 2, radius: 8, name: 'Pengantar/PapanNama' });
makeEllipse({ parent: board, x: 16, y: 14, w: 26, h: 26, fill: C['bg/surface'], stroke: XL.band, strokeWeight: 2 });
makeText({ parent: board, text: 'N5', x: 16, y: 20, w: 26, size: 10, weight: 'Bold', color: XL.band, align: 'center' });
makeText({ parent: board, text: 'ことだま', x: 0, y: 28, w: 296, size: 34, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: board, text: 'kotodama', x: 0, y: 70, w: 296, size: 12, color: C['text/muted'], align: 'center' });
const bb = makeFrame({ parent: board, x: 0, y: 94, w: 296, h: 32, fill: XL.band, name: 'PapanNama/Pita' });
makeText({ parent: bb, text: '←  かな', x: 16, y: 8, w: 100, size: 13, family: FONT_JP, color: '#FFFFFF' });
makeText({ parent: bb, text: 'かんじ  →', x: 180, y: 8, w: 100, size: 13, family: FONT_JP, color: '#FFFFFF', align: 'right' });
makeRect({ parent: S.s18, x: 75, y: 300, w: 4, h: 40, fill: XL.band });
makeRect({ parent: S.s18, x: 311, y: 300, w: 4, h: 40, fill: XL.band });
makeRect({ parent: S.s18, x: 45, y: 340, w: 300, h: 2, fill: XL.lineStrong });
makeText({ parent: S.s18, text: 'Mulai dari kana', x: 20, y: 380, w: 350, size: 24, weight: 'Bold', color: C['text/ink'], align: 'center' });
makeText({ parent: S.s18, text: 'Kotodama melatih kana, kanji, kotoba, dan pola. Semua latihan jalan tanpa internet.', x: 40, y: 418, w: 310, size: 15, color: C['text/muted'], align: 'center', lineHeight: 22 });
const s18Go = dockButton(S.s18, P18, 'Mulai dari kana', 614);
const s18Skip = textButton(S.s18, P18, 'Aku sudah bisa kana', 676);
links.push({ from: s18Go, to: S.s02 }, { from: s18Skip, to: S.s01 });
addBottomNav(S.s18, P18, 'home');

// ---------------------------------------------------------------------------
// SCREEN 19: RINGKASAN, SEMUA BENAR (kereta tiba)
// ---------------------------------------------------------------------------
const P19 = '19 Ringkasan, semua benar';
plainBar(S.s19, P19, 'Ringkasan sesi');
const tr = makeFrame({ parent: S.s19, x: 95, y: 150, w: 200, h: 70, fill: C['bg/surface'], stroke: XL.band, strokeWeight: 2, radius: 14, name: 'Ilustrasi/Kereta' });
[18, 78, 138].forEach((wx) => makeFrame({ parent: tr, x: wx, y: 14, w: 36, h: 24, fill: 'none', stroke: XL.band, strokeWeight: 2, radius: 4 }));
makeEllipse({ parent: S.s19, x: 125, y: 216, w: 18, h: 18, fill: C['bg/surface'], stroke: XL.band, strokeWeight: 2 });
makeEllipse({ parent: S.s19, x: 247, y: 216, w: 18, h: 18, fill: C['bg/surface'], stroke: XL.band, strokeWeight: 2 });
makeRect({ parent: S.s19, x: 60, y: 238, w: 270, h: 2, fill: XL.lineStrong });
const score19 = modBox(S.s19, 20, 272, 350, 136, 'Ringkasan/Skor');
makeText({ parent: score19, text: '24 dari 24 benar', x: 16, y: 16, w: 318, size: 28, weight: 'Bold', color: C['text/ink'] });
makeText({ parent: score19, text: '9 menit. 10 kartu baru sudah dikenalkan.', x: 16, y: 54, w: 318, size: 14, color: C['text/muted'] });
makeText({ parent: score19, text: 'Sesuai jadwal', x: 16, y: 92, w: 318, size: 13, weight: 'SemiBold', color: C['status/success'] });
makeText({ parent: S.s19, text: 'Besok sekitar 20 kartu.', x: 24, y: 424, w: 342, size: 13, color: C['text/muted'] });
const s19Home = dockButton(S.s19, P19, 'Ke Beranda');
links.push({ from: s19Home, to: S.s01 });

// ---------------------------------------------------------------------------
// SCREEN 20: LATIHAN BEBAS (sheet dari Beranda)
// ---------------------------------------------------------------------------
const P20 = '20 Latihan bebas';
plainBar(S.s20, P20, 'Kotodama', '6 hari berturut');
routeModule(S.s20, 116);
makeRect({ parent: S.s20, x: 0, y: 0, w: 390, h: 844, fill: '#111827', opacity: 0.5, name: 'Sheet/Backdrop' });
const sheet = makeFrame({ parent: S.s20, x: 0, y: 380, w: 390, h: 464, fill: C['bg/surface'], radius: 16, name: 'Sheet/Panel' });
makeRect({ parent: sheet, x: 165, y: 10, w: 60, h: 4, radius: 999, fill: XL.lineStrong });
makeText({ parent: sheet, text: 'Latihan bebas', x: 20, y: 28, size: 20, weight: 'Bold', color: C['text/ink'] });
makeText({ parent: sheet, text: 'Jumlah soal', x: 20, y: 72, size: 12, weight: 'SemiBold', color: C['text/muted'] });
addSegmentedControl(sheet, P20, { items: ['5 soal', '10 soal', '20 soal'], activeIndex: 1, x: 20, y: 92, w: 350, absX: 20, absY: 472 });
makeText({ parent: sheet, text: 'Tipe', x: 20, y: 152, size: 12, weight: 'SemiBold', color: C['text/muted'] });
addSegmentedControl(sheet, P20, { items: ['Biasa', 'Dengar saja'], activeIndex: 0, x: 20, y: 172, w: 350, absX: 20, absY: 552 });
makeText({ parent: sheet, text: 'Sumber', x: 20, y: 232, size: 12, weight: 'SemiBold', color: C['text/muted'] });
addSegmentedControl(sheet, P20, { items: ['Semua', 'Kartu lemah'], activeIndex: 0, x: 20, y: 252, w: 350, absX: 20, absY: 632 });
const s20Go = addButton(sheet, P20, { label: 'Mulai latihan', x: 20, y: 322, w: 350, h: 52, variant: 'primary', fontSize: 16 });
trackTouchTarget(P20, 'Mulai latihan', 20, 702, 350, 52);
links.push({ from: s20Go, to: S.s02 });

// ---------------------------------------------------------------------------
// SCREEN 21: KARTU LEMAH, AJAKAN MENULIS CERITA (sheet)
// ---------------------------------------------------------------------------
const P21 = '21 Kartu lemah';
plainBar(S.s21, P21, 'Kotodama', '6 hari berturut');
routeModule(S.s21, 116);
makeRect({ parent: S.s21, x: 0, y: 0, w: 390, h: 844, fill: '#111827', opacity: 0.5, name: 'Sheet/Backdrop' });
const wsheet = makeFrame({ parent: S.s21, x: 0, y: 340, w: 390, h: 504, fill: C['bg/surface'], radius: 16, name: 'Sheet/Panel' });
makeRect({ parent: wsheet, x: 165, y: 10, w: 60, h: 4, radius: 999, fill: XL.lineStrong });
const book = makeFrame({ parent: wsheet, x: 125, y: 34, w: 140, h: 90, fill: 'none', stroke: XL.band, strokeWeight: 2, radius: 6, name: 'Ilustrasi/Buku' });
makeRect({ parent: book, x: 68, y: 0, w: 2, h: 90, fill: XL.band });
[[14, 24], [14, 40], [14, 56], [80, 24], [80, 40]].forEach(([lx, ly]) => makeRect({ parent: book, x: lx, y: ly, w: 44, h: 2, fill: XL.lineStrong }));
makeText({ parent: wsheet, text: '待つ', x: 0, y: 138, w: 390, size: 32, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: wsheet, text: '8 kali salah', x: 0, y: 184, w: 390, size: 20, weight: 'Bold', color: XL.weak, align: 'center' });
makeText({ parent: wsheet, text: 'Ulangan yang sama belum menolong. Tulis cerita pendek dengan kata-katamu sendiri.', x: 40, y: 218, w: 310, size: 15, color: C['text/muted'], align: 'center', lineHeight: 22 });
const s21Write = addButton(wsheet, P21, { label: 'Tulis cerita', x: 20, y: 300, w: 350, h: 52, variant: 'primary', fontSize: 16 });
trackTouchTarget(P21, 'Tulis cerita', 20, 640, 350, 52);
const s21Later = textButton(wsheet, P21, 'Nanti saja', 362);
links.push({ from: s21Write, to: S.s06 }, { from: s21Later, to: S.s02 });

// ---------------------------------------------------------------------------
// SCREEN 05: TELUSURI (matches Screen::Browse v0.10.0)
// ---------------------------------------------------------------------------
addAppBar(S.s05, '05 Telusuri', { title: 'Telusuri' });
addTag(S.s05, 196, 64, 86, '1.819 kartu');
const s05Pick = makeFrame({ parent: S.s05, x: 290, y: 55, w: 80, h: 44, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 999, name: '05/Pick' });
makeText({ parent: s05Pick, text: 'Pilih', x: 0, y: 13, w: 80, size: 12, weight: 'SemiBold', color: C['accent/text'], align: 'center' });
trackTouchTarget('05 Telusuri', 'Pick', 290, 55, 80, 44);
const s05Chips = addSearchAndFilters(S.s05, '05 Telusuri', 'Semua');
links.push({ from: s05Chips.Kanji, to: S.s16 }, { from: s05Chips.Kotoba, to: S.s11 }, { from: s05Chips.Pola, to: S.s12 });
[
  ['学生', 'がくせい', 'pelajar, mahasiswa', 3, 'Dikuasai'],
  ['先生', 'せんせい', 'guru, dokter', 4, 'Dikuasai'],
  ['学校', 'がっこう', 'sekolah', 2, 'Belajar'],
  ['図書館', 'としょかん', 'perpustakaan', 1, 'Belajar'],
  ['足', 'あし', 'kaki', 0, 'Baru'],
  ['駅', 'えき', 'stasiun', 0, 'Baru'],
].forEach(([term, reading, meaning, stage, stageLabel], i) => {
  const y = 230 + i * 76;
  const row = addListRow(S.s05, '05 Telusuri', { y, term, reading, meaning, stage, stageLabel, tag: '' });
  trackTouchTarget('05 Telusuri', `CardRow_${i + 1}`, 20, y, 350, 66);
  links.push({ from: row, to: S.s06 });
});
addBottomNav(S.s05, '05 Telusuri', 'browse');

// ---------------------------------------------------------------------------
// SCREEN 06: DETAIL KARTU (matches Screen::Detail in main.rs — TTS + Furigana + AI + Cerita Saya)
// ---------------------------------------------------------------------------
const s06Back = addAppBar(S.s06, '06 Detail Kartu', {
  title: 'Detail Kartu',
  leftIcon: 'Icon/ArrowLeft',
  rightBadge: 'N5',
});
links.push({ from: s06Back, to: S.s05 });

// Papan nama stasiun: level, bacaan, kata besar, romaji, Dengar, pita Pindah kartu
const detHero = modBox(S.s06, 20, 112, 350, 222, 'Detail/PapanNama');
makeEllipse({ parent: detHero, x: 14, y: 12, w: 30, h: 30, fill: C['bg/surface'], stroke: XL.band, strokeWeight: 2, name: 'Papan/Level' });
makeText({ parent: detHero, text: 'N5', x: 14, y: 20, w: 30, size: 11, weight: 'Bold', color: XL.band, align: 'center' });
makeText({ parent: detHero, text: 'せんせい', x: 0, y: 14, w: 350, size: 14, family: FONT_JP, color: C['text/muted'], align: 'center' });
makeText({ parent: detHero, text: '先生', x: 0, y: 34, w: 350, size: 52, weight: 'Medium', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: detHero, text: 'sensei', x: 0, y: 100, w: 350, size: 13, color: C['text/muted'], align: 'center' });
addSpeakPill(detHero, null, { x: 123, y: 126, w: 104, h: 36, label: 'Dengar' });
const detBand = makeFrame({ parent: detHero, x: 0, y: 176, w: 348, h: 44, fill: XL.band, name: 'Papan/Pita Pindah kartu' });
trackTouchTarget('06 Detail Kartu', 'PrevCard', 20, 288, 100, 44);
trackTouchTarget('06 Detail Kartu', 'NextCard', 270, 288, 100, 44);
makeText({ parent: detBand, text: '←  学生', x: 16, y: 12, w: 100, size: 16, family: FONT_JP, color: '#FFFFFF' });
makeText({ parent: detBand, text: '2/16', x: 124, y: 14, w: 100, size: 12, weight: 'SemiBold', color: '#FFFFFF', align: 'center' });
makeText({ parent: detBand, text: '学校  →', x: 232, y: 12, w: 100, size: 16, family: FONT_JP, color: '#FFFFFF', align: 'right' });

// Meaning + Example (Furigana)
const detInfo = makeFrame({
  parent: S.s06,
  x: 20,
  y: 346,
  w: 350,
  h: 174,
  name: 'Detail/InfoCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 10,
});
makeText({ parent: detInfo, text: 'Arti', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: detInfo, text: 'guru, dokter', x: 16, y: 28, size: 17, weight: 'Bold', color: C['text/ink'] });
makeRect({ parent: detInfo, x: 16, y: 58, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: detInfo, text: 'Contoh kalimat', x: 16, y: 70, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeIcon({ parent: detInfo, iconName: 'Icon/Volume', x: 316, y: 66, size: 16, color: C['accent/text'] });
makeText({ parent: detInfo, text: 'こうちょう　せんせい　うし　　　はい', x: 16, y: 90, w: 318, size: 9, family: FONT_JP, color: C['accent/text'] });
makeText({ parent: detInfo, text: '校長が先生の後ろから入ってきた。', x: 16, y: 104, w: 318, size: 15, family: FONT_JP, color: C['text/ink'] });
// As shipped: the example translation is still English (PLAN-v0.11.0 W-1).
makeText({ parent: detInfo, text: 'The principal came in after the teacher.', x: 16, y: 140, w: 318, size: 12, color: C['text/muted'] });

const detNote = makeFrame({ parent: S.s06, x: 20, y: 532, w: 350, h: 56, name: 'Detail/OpenNote', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14 });
trackTouchTarget('06 Detail Kartu', 'OpenNote', 20, 532, 350, 56);
makeText({ parent: detNote, text: 'Catatan & bantuan AI', x: 16, y: 19, w: 260, size: 13, weight: 'SemiBold', color: C['accent/text'] });
makeIcon({ parent: detNote, iconName: 'Icon/ChevronRight', x: 316, y: 19, size: 18, color: C['accent/text'] });

const detSrs = makeFrame({ parent: S.s06, x: 20, y: 602, w: 350, h: 76, name: 'Detail/SrsStatus', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14 });
addStageDots(detSrs, 16, 18, 1, 'Belajar');
makeText({ parent: detSrs, text: '3× dilatih · 1× salah', x: 16, y: 44, w: 318, size: 12, color: C['text/muted'] });

// Footer CTA (matches Screen::Detail footer: Tandai hafal + Hafal & Lanjut)
addButton(S.s06, '06 Detail Kartu', {
  label: 'Tandai hafal',
  x: 20,
  y: 742,
  w: 164,
  h: 50,
  variant: 'secondary',
  fontSize: 13,
});
const s06Reset = addButton(S.s06, '06 Detail Kartu', {
  label: 'Hafal & lanjut ›',
  x: 194,
  y: 742,
  w: 176,
  h: 50,
  variant: 'primary',
  fontSize: 13,
});
links.push({ from: s06Reset, to: S.s02 });

// ---------------------------------------------------------------------------
// SCREEN 07: PENGATURAN (matches Screen::Settings v0.10.0, all sections folded)
// ---------------------------------------------------------------------------
addAppBar(S.s07, '07 Pengaturan', { title: 'Pengaturan', rightBadge: 'v0.12.1' });
makeText({ parent: S.s07, text: 'Sesi harian', x: 20, y: 114, size: 11, weight: 'SemiBold', color: C['text/muted'] });
const setDaily = makeFrame({ parent: S.s07, x: 20, y: 132, w: 350, h: 270, name: 'Settings/DailyGroup', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14 });
[
  ['Kartu baru per hari', ['5', '10', '15', '20'], 1, 0],
  ['Soal per sesi', ['10 soal', '15 soal', '20 soal', '30 soal'], 2, 90],
  ['Tema warna', ['Ikuti HP', 'Terang', 'Gelap'], 1, 180],
].forEach(([label, items, activeIndex, y]) => {
  makeText({ parent: setDaily, text: label, x: 16, y: y + 12, w: 318, size: 13, weight: 'Medium', color: C['text/ink'] });
  addSegmentedControl(setDaily, '07 Pengaturan', { items, activeIndex, x: 16, y: y + 36, w: 318, h: 44, absX: 36, absY: 132 + y + 36 });
});
function settingsGroup(y, rows) {
  const g = makeFrame({ parent: S.s07, x: 20, y, w: 350, h: rows.length * 46, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14, name: `Settings/Group_${y}` });
  return rows.map(([label, value], i) => {
    const row = makeFrame({ parent: g, x: 0, y: i * 46, w: 350, h: 46, name: `Settings/Row/${label}` });
    if (i) makeRect({ parent: row, x: 16, y: 0, w: 318, h: 1, fill: C['border/subtle'] });
    makeText({ parent: row, text: label, x: 16, y: 15, w: 262, size: 13, weight: 'Medium', color: C['text/ink'] });
    if (typeof value === 'boolean') addToggleSwitch(row, 290, 9, value);
    else makeText({ parent: row, text: value, x: 150, y: 15, w: 184, size: 12, weight: 'SemiBold', color: C['accent/text'], align: 'right' });
    trackTouchTarget('07 Pengaturan', label, 20, y + i * 46, 350, 46);
    return row;
  });
}
settingsGroup(410, [['Bacakan soal otomatis', true], ['Pilih suara', 'Default HP ▾'], ['Aktifkan pengingat harian', false]]);
const dataRows = settingsGroup(556, [['Pengaturan lanjutan', 'Klasik · Pilihan ▾'], ['AI (DeepSeek)', 'Opsional ▾'], ['Data & backup', 'Buka ▾'], ['Tentang', 'Buka ▾']]);
links.push({ from: dataRows[2], to: S.s08 });
addBottomNav(S.s07, '07 Pengaturan', 'settings');

// ---------------------------------------------------------------------------
// SCREEN 08: IMPOR CSV (matches Screen::CsvPreview in main.rs)
// ---------------------------------------------------------------------------
const s08Back = addAppBar(S.s08, '08 Impor CSV', { title: 'Impor CSV Anki', leftIcon: 'Icon/ArrowLeft', rightBadge: 'Lokal' });
links.push({ from: s08Back, to: S.s07 });

const fileCard = makeFrame({
  parent: S.s08,
  x: 20,
  y: 116,
  w: 350,
  h: 76,
  name: 'Csv/FileCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
makeText({ parent: fileCard, text: 'koleksi_n5_anki.csv', x: 16, y: 16, w: 318, size: 16, weight: 'SemiBold', color: C['text/ink'] });
makeText({ parent: fileCard, text: '477 KB · 698 baris data · 47 pelajaran', x: 16, y: 42, w: 318, size: 12, color: C['text/muted'] });

[
  ['Kartu Unik', '623', 'kata + arti'],
  ['Digabung', '75', 'baris kembar'],
  ['Gagal', '0', 'baris ditolak'],
].forEach(([lbl, val, sub], i) => {
  const tile = makeFrame({
    parent: S.s08,
    x: 20 + i * 120,
    y: 206,
    w: 110,
    h: 92,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
  });
  makeText({ parent: tile, text: lbl, x: 12, y: 12, size: 11, color: C['text/muted'] });
  makeText({ parent: tile, text: val, x: 12, y: 32, size: 26, weight: 'Bold', color: C['text/ink'] });
  makeText({ parent: tile, text: sub, x: 12, y: 66, size: 10, color: C['text/muted'] });
});

const warnCard = makeFrame({
  parent: S.s08,
  x: 20,
  y: 314,
  w: 350,
  h: 122,
  name: 'Csv/LicenseWarning',
  fill: C['status/error-bg'],
  stroke: C['status/error'],
  radius: 12,
});
makeIcon({ parent: warnCard, iconName: 'Icon/AlertTriangle', x: 16, y: 18, size: 20, color: C['status/error'] });
makeText({ parent: warnCard, text: 'Hanya untuk pemakaian pribadi', x: 46, y: 16, w: 286, size: 14, weight: 'Bold', color: C['status/error-text'] });
makeText({
  parent: warnCard,
  text: 'Kalau lisensi file ini belum jelas, pakai untuk dirimu sendiri. Impor tidak menimpa progres lama.',
  x: 46,
  y: 40,
  w: 286,
  size: 12,
  lineHeight: 18,
  color: C['status/error-text'],
});

const sampleCsv = makeFrame({
  parent: S.s08,
  x: 20,
  y: 452,
  w: 350,
  h: 98,
  name: 'Csv/SamplePreview',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
makeText({ parent: sampleCsv, text: 'Pratinjau', x: 16, y: 14, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: sampleCsv, text: '学生 (がくせい) → pelajar, mahasiswa', x: 16, y: 36, w: 318, size: 14, weight: 'Medium', family: FONT_JP, color: C['text/ink'] });
makeText({ parent: sampleCsv, text: 'GUID: kotodama:kotoba:custom:v.gakusei:id', x: 16, y: 64, w: 318, size: 11, color: C['text/muted'] });

const s08Import = addButton(S.s08, '08 Impor CSV', { label: 'Impor 623 kartu', x: 20, y: 676, w: 350, h: 50, variant: 'primary' });
const s08Cancel = addButton(S.s08, '08 Impor CSV', { label: 'Batal', x: 20, y: 738, w: 350, h: 48, variant: 'secondary' });
links.push({ from: s08Import, to: S.s09 }, { from: s08Cancel, to: S.s07 });

// ---------------------------------------------------------------------------
// SCREEN 09: IMPOR SELESAI (matches Screen::CsvDone in main.rs)
// ---------------------------------------------------------------------------
addAppBar(S.s09, '09 Impor selesai', { title: 'Impor selesai', rightBadge: 'Lokal' });

const doneHero = makeFrame({
  parent: S.s09,
  x: 20,
  y: 126,
  w: 350,
  h: 172,
  name: 'CsvDone/Hero',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeIcon({ parent: doneHero, iconName: 'Icon/CheckCircle', x: 159, y: 24, size: 32, color: C['status/success'] });
makeText({ parent: doneHero, text: '623 kartu ditambahkan', x: 0, y: 68, w: 350, size: 22, weight: 'Bold', color: C['text/ink'], align: 'center' });
makeText({ parent: doneHero, text: 'Kartu tersimpan di HP. Progres lama tetap utuh.', x: 24, y: 106, w: 302, size: 13, lineHeight: 20, color: C['text/muted'], align: 'center' });

const s09Home = addButton(S.s09, '09 Impor selesai', { label: 'Latihan sekarang', x: 20, y: 740, w: 350, h: 52, variant: 'primary' });
links.push({ from: s09Home, to: S.s02 });

// ---------------------------------------------------------------------------
// SCREEN 10: MODE MOTOR / SHADOWING (matches Screen::Commute v0.10.0, idle)
// ---------------------------------------------------------------------------
const P10 = '10 Mode Motor (Shadowing)';
const s10Back = addAppBar(S.s10, P10, { title: 'Mode Motor', leftIcon: 'Icon/ArrowLeft', rightBadge: '20 kata' });
links.push({ from: s10Back, to: S.s01 });
const voicePill = makeFrame({ parent: S.s10, x: 20, y: 118, w: 240, h: 30, fill: C['status/success-bg'], radius: 10 });
makeText({ parent: voicePill, text: 'Suara offline: Jepang ✓ · Indonesia ✓', x: 0, y: 7, w: 240, size: 11, weight: 'SemiBold', color: C['status/success-text'], align: 'center' });
const comHero = makeFrame({ parent: S.s10, x: 20, y: 162, w: 350, h: 384, name: 'Commute/HeroCard', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 16 });
const ready = makeFrame({ parent: comHero, x: 55, y: 22, w: 240, h: 28, fill: C['bg/surface-alt'], radius: 999 });
makeText({ parent: ready, text: 'Siap diputar', x: 0, y: 6, w: 240, size: 11, weight: 'SemiBold', color: C['accent/text'], align: 'center' });
makeText({ parent: comHero, text: 'あじ', x: 0, y: 66, w: 350, size: 14, family: FONT_JP, color: C['text/muted'], align: 'center' });
makeText({ parent: comHero, text: '味', x: 0, y: 90, w: 350, size: 64, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: comHero, text: 'rasa', x: 0, y: 182, w: 350, size: 17, weight: 'Bold', color: C['text/ink'], align: 'center' });
[['⏮', 69, 250, 54, false], ['▶', 139, 241, 72, true], ['⏭', 227, 250, 54, false]].forEach(([label, x, y, size, main]) => {
  const btn = makeFrame({ parent: comHero, x, y, w: size, h: size, fill: main ? C['accent/primary'] : C['bg/canvas'], stroke: main ? undefined : C['border/subtle'], radius: 999 });
  makeText({ parent: btn, text: label, x: 0, y: Math.round(size / 2) - 13, w: size, size: main ? 22 : 17, color: main ? C['accent/on-primary'] : C['text/ink'], align: 'center' });
  trackTouchTarget(P10, `Control:${label}`, 20 + x, 162 + y, size, size);
});
makeText({ parent: comHero, text: 'Tetap jalan saat layar mati dan bisa dikendalikan dari intercom helm.', x: 20, y: 334, w: 310, size: 12, lineHeight: 17, color: C['text/muted'], align: 'center' });
const comSrc = makeFrame({ parent: S.s10, x: 20, y: 562, w: 350, h: 104, name: 'Commute/Source', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14 });
makeText({ parent: comSrc, text: 'Sumber playlist', x: 16, y: 16, w: 318, size: 13, weight: 'SemiBold', color: C['text/ink'] });
addSegmentedControl(comSrc, P10, { items: ['Dipelajari', 'Per Bab', 'Lemah'], activeIndex: 0, x: 16, y: 44, w: 318, h: 44, absX: 36, absY: 606 });
const comCfg = makeFrame({ parent: S.s10, x: 20, y: 682, w: 350, h: 60, name: 'Commute/AudioTimer', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14 });
trackTouchTarget(P10, 'AudioTimer', 20, 682, 350, 60);
makeText({ parent: comCfg, text: 'Atur audio & timer', x: 16, y: 21, w: 150, size: 13, weight: 'SemiBold', color: C['text/ink'] });
makeText({ parent: comCfg, text: '1.0x JP · 1.2x ID · 2.5d ▾', x: 160, y: 21, w: 174, size: 12, weight: 'SemiBold', color: C['accent/text'], align: 'right' });

// ---------------------------------------------------------------------------
// SCREEN 11: TELUSURI — BAB KOTOBA (matches lesson view v0.10.0: 5 actions)
// ---------------------------------------------------------------------------
const P11 = '11 Telusuri — Bab Kotoba';
addAppBar(S.s11, P11, { title: 'Telusuri', rightBadge: '674 kartu' });
addSearchAndFilters(S.s11, P11, 'Kotoba');
const backAll = makeFrame({ parent: S.s11, x: 20, y: 228, w: 156, h: 44, name: 'Lesson/BackAll', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 999 });
trackTouchTarget(P11, 'BackAllLessons', 20, 228, 156, 44);
makeText({ parent: backAll, text: '← Semua Pelajaran', x: 0, y: 13, w: 156, size: 12, weight: 'SemiBold', color: C['accent/text'], align: 'center' });
links.push({ from: backAll, to: S.s05 });
const lessonHdr = makeFrame({ parent: S.s11, x: 20, y: 284, w: 350, h: 248, name: 'Lesson/HeaderCard', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 16 });
const lesIcon = makeFrame({ parent: lessonHdr, x: 16, y: 16, w: 38, h: 38, fill: C['bg/surface-alt'], radius: 10 });
makeText({ parent: lesIcon, text: '詞', x: 0, y: 8, w: 38, size: 16, weight: 'Bold', family: FONT_JP, color: C['accent/text'], align: 'center' });
makeText({ parent: lessonHdr, text: 'Koleksi kotoba', x: 64, y: 16, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: lessonHdr, text: 'OpenJLPT N5', x: 64, y: 32, w: 180, size: 15, weight: 'Bold', color: C['text/ink'] });
addTag(lessonHdr, 254, 22, 80, '0/674 hafal');
makeRect({ parent: lessonHdr, x: 16, y: 66, w: 318, h: 6, radius: 999, fill: C['bg/surface-alt'] });
[
  ['Latih bab ini', 16, 82, 318, 'primary'],
  ['Hafal semua (674)', 16, 140, 318, 'secondary'],
  ['Tambah kartu (AI)', 16, 192, 188, 'secondary'],
  ['Cerita AI (674)', 212, 192, 122, 'secondary'],
].forEach(([label, x, y, w, variant]) => {
  const btn = addButton(lessonHdr, null, { label, x, y, w, h: 44, variant, fontSize: 11 });
  trackTouchTarget(P11, label, 20 + x, 284 + y, w, 44);
  if (variant === 'primary') links.push({ from: btn, to: S.s02 });
});
[['会う', 'あう', 'bertemu'], ['青', 'あお', 'biru']].forEach(([term, reading, meaning], i) => {
  const y = 544 + i * 76;
  const row = addListRow(S.s11, P11, { y, term, reading, meaning, stage: 0, stageLabel: 'Baru', tag: '' });
  trackTouchTarget(P11, `Row_${i + 1}`, 20, y, 350, 66);
  links.push({ from: row, to: S.s06 });
});
addBottomNav(S.s11, P11, 'browse');

// ---------------------------------------------------------------------------
// SCREEN 12: TELUSURI — PARTIKEL N5 (matches BrowseFilter::Particles v0.10.0)
// ---------------------------------------------------------------------------
const P12 = '12 Telusuri — Partikel N5';
addAppBar(S.s12, P12, { title: 'Telusuri', rightBadge: '36 soal' });
addSearchAndFilters(S.s12, P12, 'Pola');
const pHero = makeFrame({ parent: S.s12, x: 20, y: 230, w: 350, h: 170, name: 'Particles/HeroCard', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14 });
makeText({ parent: pHero, text: 'Tata bahasa N5 · kalimat rumpang', x: 16, y: 14, w: 318, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: pHero, text: '36 soal isi partikel', x: 16, y: 32, w: 318, size: 13, color: C['text/muted'] });
const pDrillBtn = addButton(pHero, null, { label: 'Latih partikel N5', x: 16, y: 58, w: 318, h: 46, variant: 'primary', fontSize: 13 });
trackTouchTarget(P12, 'StartParticleDrill', 36, 288, 318, 46);
links.push({ from: pDrillBtn, to: S.s02 });
addButton(pHero, null, { label: 'Buat soal baru (AI)', x: 16, y: 112, w: 318, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget(P12, 'AIParticleGen', 36, 342, 318, 44);
const gHero = makeFrame({ parent: S.s12, x: 20, y: 412, w: 350, h: 124, name: 'Particles/GrammarCard', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14 });
makeText({ parent: gHero, text: 'Konjugasi & pola kalimat N5', x: 16, y: 14, w: 318, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: gHero, text: 'Bentuk ます/て/ない/た, serta ～たい, ～てください, dan lainnya.', x: 16, y: 32, w: 318, size: 11, family: FONT_JP, color: C['text/muted'] });
const conjBtn = addButton(gHero, null, { label: 'Latih konjugasi', x: 16, y: 64, w: 154, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget(P12, 'StartConjugationDrill', 36, 476, 154, 44);
const patternBtn = addButton(gHero, null, { label: 'Latih pola', x: 180, y: 64, w: 154, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget(P12, 'StartPatternDrill', 200, 476, 154, 44);
links.push({ from: conjBtn, to: S.s02 }, { from: patternBtn, to: S.s02 });
makeText({ parent: S.s12, text: 'Panduan 12 partikel inti N5', x: 20, y: 554, size: 11, weight: 'SemiBold', color: C['text/muted'] });
const pCard = makeFrame({ parent: S.s12, x: 20, y: 574, w: 350, h: 140, name: 'Particles/GuideCard', fill: C['bg/surface'], radius: 14 });
makeRect({ parent: pCard, x: 0, y: 0, w: 350, h: 140, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14, name: 'Particles/GuideCard/Border' });
makeText({ parent: pCard, text: 'は', x: 16, y: 10, w: 34, size: 28, weight: 'Bold', family: FONT_JP, color: C['accent/text'] });
makeText({ parent: pCard, text: 'dibaca wa', x: 62, y: 15, w: 220, size: 12, color: C['text/muted'] });
makeText({ parent: pCard, text: 'Penanda topik kalimat', x: 62, y: 32, w: 230, size: 12, color: C['text/muted'] });
makeIcon({ parent: pCard, iconName: 'Icon/Volume', x: 312, y: 22, size: 20, color: C['accent/text'] });
makeRect({ parent: pCard, x: 38, y: 74, w: 22, h: 30, fill: C['bg/surface-alt'], name: 'Particle/Mark' });
makeRect({ parent: pCard, x: 38, y: 102, w: 22, h: 2, fill: C['accent/indicator'], name: 'Particle/MarkLine' });
makeText({ parent: pCard, text: 'わたし', x: 14, y: 62, w: 30, size: 9, family: FONT_JP, color: C['text/muted'], align: 'center' });
makeText({ parent: pCard, text: 'がくせい', x: 60, y: 62, w: 44, size: 9, family: FONT_JP, color: C['text/muted'], align: 'center' });
makeText({ parent: pCard, text: '私は学生です。', x: 16, y: 74, w: 318, size: 22, family: FONT_JP, color: C['text/ink'] });
makeText({ parent: pCard, text: 'Saya pelajar.', x: 16, y: 112, w: 318, size: 12, color: C['text/muted'] });
addBottomNav(S.s12, P12, 'browse');

// ---------------------------------------------------------------------------
// SCREEN 13: DETAIL KANJI (Komponen Bersuara + Jembatan Keledai 2-Baris v0.10.0)
// ---------------------------------------------------------------------------
const s13Back = addAppBar(S.s13, '13 Detail Kanji', {
  title: 'Detail Kartu',
  leftIcon: 'Icon/ArrowLeft',
  rightBadge: '#1 · N5',
});
links.push({ from: s13Back, to: S.s16 });

const kNav = makeFrame({
  parent: S.s13,
  x: 20,
  y: 110,
  w: 350,
  h: 44,
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
trackTouchTarget('13 Detail Kanji', 'PrevKanji', 26, 110, 108, 44);
const kPrevBtn = makeFrame({ parent: kNav, x: 8, y: 5, w: 102, h: 34, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 8 });
makeText({ parent: kPrevBtn, text: '‹ Sebelumnya', x: 0, y: 9, w: 102, size: 11, weight: 'Bold', color: C['accent/text'], align: 'center' });
makeText({ parent: kNav, text: '1 / 307', x: 115, y: 14, w: 120, size: 12, weight: 'Bold', color: C['text/muted'], align: 'center' });
trackTouchTarget('13 Detail Kanji', 'NextKanji', 240, 110, 108, 44);
const kNextBtn = makeFrame({ parent: kNav, x: 240, y: 5, w: 102, h: 34, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 8 });
makeText({ parent: kNextBtn, text: 'Berikutnya ›', x: 0, y: 9, w: 102, size: 11, weight: 'Bold', color: C['accent/text'], align: 'center' });

const kHero = makeFrame({ parent: S.s13, x: 20, y: 164, w: 350, h: 150, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14, name: 'Kanji/Hero' });
makeText({ parent: kHero, text: 'ひと-、ひと.つ · イチ、イツ', x: 0, y: 10, w: 350, size: 11, family: FONT_JP, color: C['text/muted'], align: 'center' });
makeText({ parent: kHero, text: '一', x: 0, y: 24, w: 350, size: 44, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: kHero, text: '1 goresan · Radikal 一', x: 0, y: 82, w: 350, size: 12, family: FONT_JP, color: C['text/muted'], align: 'center' });
addSpeakPill(kHero, null, { x: 123, y: 104, w: 104, h: 36, label: 'Dengar' });

const kInfo = makeFrame({ parent: S.s13, x: 20, y: 324, w: 350, h: 400, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14, name: 'Kanji/Info' });
const kRule = (y) => makeRect({ parent: kInfo, x: 16, y, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: kInfo, text: 'Arti', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: kInfo, text: 'satu', x: 16, y: 28, w: 318, size: 16, weight: 'Bold', color: C['text/ink'] });
kRule(58);
makeText({ parent: kInfo, text: 'Komponen kanji', x: 16, y: 68, size: 10, weight: 'SemiBold', color: C['accent/text'] });
const kComp = makeFrame({ parent: kInfo, x: 16, y: 86, w: 142, h: 44, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 10 });
makeText({ parent: kComp, text: '一 いち · satu / garis', x: 10, y: 13, w: 124, size: 11, weight: 'SemiBold', family: FONT_JP, color: C['text/ink'] });
trackTouchTarget('13 Detail Kanji', 'Component', 36, 410, 142, 44);
kRule(142);
makeText({ parent: kInfo, text: 'Cara mengingat', x: 16, y: 156, w: 220, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: kInfo, text: 'Ubah / AI', x: 254, y: 155, w: 80, size: 11, weight: 'Bold', color: C['accent/text'], align: 'right' });
[
  ['Gambaran arti', 'Sebatang jari telunjuk direntangkan lurus mendatar di udara untuk menunjukkan angka satu.'],
  ['Cara ingat bacaan', 'Cukup ICIP (いち · ichi) satu suap saja kuenya.'],
].forEach(([label, text], i) => {
  const box = makeFrame({ parent: kInfo, x: 16, y: 178 + i * 78, w: 318, h: 70, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 10 });
  makeText({ parent: box, text: label, x: 10, y: 8, w: 298, size: 10, weight: 'Bold', color: C['accent/text'] });
  makeText({ parent: box, text, x: 10, y: 26, w: 298, size: 11, lineHeight: 16, family: FONT_JP, color: C['text/ink'] });
});
kRule(338);
makeText({ parent: kInfo, text: 'Catatan', x: 16, y: 346, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: kInfo, text: 'Onyomi: イチ、イツ · Kunyomi: ひと-、ひと.つ · Radikal: 一 · 1 goresan · Kartu fisik #1 (N5)', x: 16, y: 362, w: 318, size: 10, lineHeight: 15, family: FONT_JP, color: C['text/ink'] });

addButton(S.s13, '13 Detail Kanji', { label: 'Tandai hafal', x: 20, y: 742, w: 164, h: 50, variant: 'secondary', fontSize: 13 });
const s13Next = addButton(S.s13, '13 Detail Kanji', { label: 'Hafal & lanjut ›', x: 194, y: 742, w: 176, h: 50, variant: 'primary', fontSize: 13 });
links.push({ from: s13Next, to: S.s14 });

// ---------------------------------------------------------------------------
// SCREEN 14: DRILL KANJI — UMPAN BALIK (Confuser + Contoh Kotoba v0.9.1)
// ---------------------------------------------------------------------------
const s14Close = addAppBar(S.s14, '14 Drill Kanji — Umpan Balik', { title: '4 / 15', leftIcon: 'Icon/X', rightBadge: 'Kanji' });
links.push({ from: s14Close, to: S.s01 });

makeRect({ parent: S.s14, x: 20, y: 110, w: 350, h: 6, radius: 999, fill: C['bg/surface-alt'] });
makeRect({ parent: S.s14, x: 20, y: 110, w: 94, h: 6, radius: 999, fill: C['accent/indicator'] });

const kErrBanner = makeFrame({
  parent: S.s14,
  x: 20,
  y: 128,
  w: 350,
  h: 90,
  fill: C['status/error-bg'],
  stroke: C['status/error'],
  radius: 12,
});
makeIcon({ parent: kErrBanner, iconName: 'Icon/XCircle', x: 14, y: 25, size: 22, color: C['status/error'] });
makeText({ parent: kErrBanner, text: 'Belum tepat', x: 46, y: 6, w: 242, size: 15, weight: 'Bold', color: C['status/error-text'] });
makeText({ parent: kErrBanner, text: 'Kartu ini diulang di akhir sesi (jumlah soal +1).', x: 46, y: 25, w: 242, size: 10, color: C['status/error-text'] });
makeText({ parent: kErrBanner, text: 'Pilihanmu', x: 46, y: 44, w: 110, size: 11, color: C['status/error-text'] });
makeText({ parent: kErrBanner, text: 'membawa', x: 46, y: 58, w: 120, size: 20, weight: 'Bold', color: C['status/error-text'] });
makeText({ parent: kErrBanner, text: 'Jawaban', x: 170, y: 44, w: 110, size: 11, color: C['status/error-text'] });
makeText({ parent: kErrBanner, text: 'menunggu', x: 170, y: 58, w: 120, size: 20, weight: 'Bold', color: C['status/error-text'] });
const kErrSpk = makeFrame({ parent: kErrBanner, x: 296, y: 25, w: 40, h: 40, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 10 });
makeIcon({ parent: kErrSpk, iconName: 'Icon/Volume', x: 11, y: 11, size: 18, color: C['accent/text'] });

// 2-Column Kanji Confuser Card
const confCard = makeFrame({
  parent: S.s14,
  x: 20,
  y: 230,
  w: 350,
  h: 186,
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: confCard, text: 'Sering tertukar', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['status/error-text'] });
const cfLeft = makeFrame({ parent: confCard, x: 16, y: 36, w: 152, h: 78, fill: C['status/success-bg'], stroke: C['status/success'], radius: 10 });
makeText({ parent: cfLeft, text: '待', x: 0, y: 8, w: 152, size: 30, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: cfLeft, text: 'menunggu · ま.つ', x: 0, y: 48, w: 152, size: 11, color: C['status/success-text'], align: 'center' });
const cfRight = makeFrame({ parent: confCard, x: 182, y: 36, w: 152, h: 78, fill: C['status/error-bg'], stroke: C['status/error'], radius: 10 });
makeText({ parent: cfRight, text: '持', x: 0, y: 8, w: 152, size: 30, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: cfRight, text: 'membawa · も.つ', x: 0, y: 48, w: 152, size: 11, color: C['status/error-text'], align: 'center' });
addButton(confCard, null, { label: 'Cara membedakan (AI)', x: 16, y: 126, w: 318, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget('14 Drill Kanji — Umpan Balik', 'AIConfuserTip', 36, 338, 318, 44);

// CONTOH KOTOBA tap-to-speak
const exKotoba = makeFrame({
  parent: S.s14,
  x: 20,
  y: 428,
  w: 350,
  h: 150,
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: exKotoba, text: 'Contoh kotoba', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
[
  ['待つ', 'まつ · menunggu', 38],
  ['招待', 'しょうたい · undangan', 90],
].forEach(([w, sub, ry], i) => {
  const row = makeFrame({ parent: exKotoba, x: 16, y: ry, w: 318, h: 44, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 10 });
  trackTouchTarget('14 Drill Kanji — Umpan Balik', `ContohKotoba_${i + 1}`, 36, 410 + ry, 318, 44);
  makeText({ parent: row, text: `${w}  —  ${sub}`, x: 12, y: 13, w: 264, size: 13, family: FONT_JP, color: C['text/ink'] });
  makeIcon({ parent: row, iconName: 'Icon/Volume', x: 288, y: 13, size: 16, color: C['accent/text'] });
});

const s14Next = addButton(S.s14, '14 Drill Kanji — Umpan Balik', { label: 'Lanjut', x: 20, y: 742, w: 350, h: 52, variant: 'primary' });
links.push({ from: s14Next, to: S.s04 });

// Wire all prototype interactions
// ---------------------------------------------------------------------------
// SCREEN 15: PROGRES (matches progress.rs; all numbers are sample data)
// ---------------------------------------------------------------------------
const P2 = '15 Progres';
addAppBar(S.s15, P2, { title: 'Progres' });
addAppBar(S.s22, '22 Progres, bagian bawah', { title: 'Progres' });
addBottomNav(S.s22, '22 Progres, bagian bawah', 'progress');
// Target ujian JLPT card sits first (target_card in progress.rs)
const tgt = modBox(S.s15, 20, 112, 350, 224, 'Progres/TargetUjian');
tabLabel(tgt, 'Target ujian JLPT');
makeText({ parent: tgt, text: '208 hari lagi', x: 200, y: 12, w: 134, size: 12, weight: 'SemiBold', color: C['accent/text'], align: 'right' });
addSegmentedControl(tgt, P2, { items: ['N5', 'N4'], activeIndex: 0, x: 16, y: 36, w: 318, h: 44, absX: 36, absY: 148 });
makeText({ parent: tgt, text: 'Tanggal ujian N5', x: 16, y: 92, w: 150, size: 12, color: C['text/muted'] });
makeText({ parent: tgt, text: '04/07/2027', x: 200, y: 92, w: 134, size: 13, weight: 'SemiBold', color: C['text/ink'], align: 'right' });
makeText({ parent: tgt, text: '856 dari 1.819 kartu belum dipelajari', x: 16, y: 116, w: 318, size: 14, weight: 'SemiBold', color: C['text/ink'] });
makeText({ parent: tgt, text: 'Perlu sekitar 10 kartu baru per hari. Pengaturanmu sekarang 10.', x: 16, y: 138, w: 318, size: 12, color: C['text/muted'] });
const tgtClear = addButton(tgt, null, { label: 'Hapus target', x: 16, y: 172, w: 140, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget(P2, 'Hapus target', 36, 284, 140, 44);
const heatCard = makeFrame({ parent: S.s22, x: 20, y: 274, w: 350, h: 164, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14, name: 'Progres/Heatmap' });
makeText({ parent: heatCard, text: 'Aktivitas 16 minggu', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: heatCard, text: '6 hari beruntun · terbaik 14', x: 150, y: 11, w: 184, size: 11, weight: 'SemiBold', color: C['accent/text'], align: 'right' });
const HEAT = [C['bg/surface-alt'], '#C8D8FA', '#7FA0E6', C['accent/indicator'], C['accent/primary']];
for (let day = 0; day <= 110; day++) {
  // shortcut: illustrative pattern only; the app derives levels from practice events per local day.
  const lvl = day < 50 || (day * 7) % 9 === 0 ? 0 : 1 + ((day * 13) % 4);
  makeRect({ parent: heatCard, x: 42 + Math.floor(day / 7) * 18, y: 32 + (day % 7) * 16, w: 15, h: 15, radius: 3, fill: HEAT[lvl], name: `Heat_${day}` });
}
// Weekday labels on rows 1, 3, 5 (Monday-first) and a Sedikit..Banyak legend, like .heat-days/.heat-legend in main.rs.
[['Sen', 0], ['Rab', 2], ['Jum', 4]].forEach(([lbl, row]) => {
  makeText({ parent: heatCard, text: lbl, x: 16, y: 32 + row * 16 + 1, w: 26, size: 10, color: C['text/muted'] });
});
makeText({ parent: heatCard, text: 'Sedikit', x: 176, y: 147, w: 44, size: 10, color: C['text/muted'], align: 'right' });
HEAT.forEach((fill, i) => {
  makeRect({ parent: heatCard, x: 226 + i * 15, y: 148, w: 12, h: 12, radius: 3, fill, name: `HeatLegend_${i}` });
});
makeText({ parent: heatCard, text: 'Banyak', x: 303, y: 147, w: 40, size: 10, color: C['text/muted'] });

const fcCard = makeFrame({ parent: S.s15, x: 20, y: 348, w: 350, h: 124, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14, name: 'Progres/Forecast' });
makeText({ parent: fcCard, text: 'Jatuh tempo 7 hari ke depan', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
const FC = [24, 9, 17, 5, 12, 21, 8];
const FC_DAYS = ['Hari ini', 'Min', 'Sen', 'Sel', 'Rab', 'Kam', 'Jum'];
FC.forEach((v, i) => {
  const bx = 16 + i * 46;
  const bh = Math.round((v / 24) * 46);
  makeText({ parent: fcCard, text: String(v), x: bx, y: 86 - bh - 14, w: 36, size: 10, weight: 'SemiBold', color: i === 0 ? C['accent/text'] : C['text/muted'], align: 'center' });
  makeRect({ parent: fcCard, x: bx, y: 86 - bh, w: 36, h: bh, radius: 4, fill: i === 0 ? C['accent/primary'] : C['accent/indicator'], opacity: i === 0 ? 1 : 0.55 });
  makeText({ parent: fcCard, text: FC_DAYS[i], x: bx - 4, y: 94, w: 44, size: 10, color: C['text/muted'], align: 'center' });
});

const mastCard = makeFrame({ parent: S.s15, x: 20, y: 484, w: 350, h: 154, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14, name: 'Progres/MasteryByKind' });
makeText({ parent: mastCard, text: 'Hafal per jenis', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
[
  ['Kana', '172 / 208', 172 / 208],
  ['Kanji', '41 / 307', 41 / 307],
  ['Kotoba', '88 / 1.304', 88 / 1304],
].forEach(([lbl, val, frac], i) => {
  const ry = 32 + i * 30;
  makeText({ parent: mastCard, text: lbl, x: 16, y: ry, w: 120, size: 12, weight: 'Medium', color: C['text/ink'] });
  makeText({ parent: mastCard, text: val, x: 214, y: ry, w: 120, size: 12, color: C['text/muted'], align: 'right' });
  makeRect({ parent: mastCard, x: 16, y: ry + 19, w: 318, h: 6, radius: 999, fill: C['bg/surface-alt'] });
  makeRect({ parent: mastCard, x: 16, y: ry + 19, w: Math.max(6, Math.round(318 * frac)), h: 6, radius: 999, fill: C['accent/indicator'] });
});
makeRect({ parent: mastCard, x: 16, y: 124, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: mastCard, text: 'Retensi 30 hari', x: 16, y: 131, w: 160, size: 12, weight: 'Medium', color: C['text/ink'] });
makeText({ parent: mastCard, text: '87% dari 112 jawaban · target FSRS 90%', x: 110, y: 131, w: 224, size: 12, weight: 'SemiBold', color: C['accent/text'], align: 'right' });

const leechCard = makeFrame({ parent: S.s22, x: 20, y: 112, w: 350, h: 146, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14, name: 'Progres/LeechList' });
makeText({ parent: leechCard, text: 'Kartu lemah (8)', x: 16, y: 22, size: 10, weight: 'SemiBold', color: C['status/error-text'] });
addButton(leechCard, null, { label: 'Latih semua', x: 214, y: 8, w: 120, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget(P2, 'Latih semua kartu lemah', 234, 120, 120, 44);
[
  ['待', 'salah 4× · tertukar dengan 持'],
  ['会社員', 'salah 3× · karyawan kantor'],
].forEach(([term, sub], i) => {
  const ry = 62 + i * 40;
  makeRect({ parent: leechCard, x: 16, y: ry - 6, w: 318, h: 1, fill: C['border/subtle'] });
  makeText({ parent: leechCard, text: term, x: 16, y: ry + 2, w: 90, size: 18, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: leechCard, text: sub, x: 110, y: ry + 6, w: 200, size: 12, color: C['text/muted'] });
  makeIcon({ parent: leechCard, iconName: 'Icon/ChevronRight', x: 314, y: ry + 3, size: 16, color: C['text/muted'] });
});

addBottomNav(S.s15, P2, 'progress');

// ---------------------------------------------------------------------------
// SCREEN 16: TELUSURI — KANJI (grid + action panel)
// ---------------------------------------------------------------------------
const P16 = '16 Telusuri — Kanji';
addAppBar(S.s16, P16, { title: 'Telusuri', rightBadge: '307 kartu' });
addSearchAndFilters(S.s16, P16, 'Kanji');
addSegmentedControl(S.s16, P16, { items: ['Semua 307', 'N5 · 108', 'N4 · 199'], activeIndex: 0, x: 20, y: 228, w: 350, h: 50 });
const kPanel = makeFrame({ parent: S.s16, x: 20, y: 290, w: 350, h: 210, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14, name: 'Kanji/Panel' });
[C['bg/surface'], C['bg/surface-alt'], C['status/success-bg']].forEach((fill, i) => makeRect({ parent: kPanel, x: 16 + i * 18, y: 15, w: 12, h: 12, radius: 3, fill, stroke: C['border/subtle'] }));
makeText({ parent: kPanel, text: '0/307 hafal', x: 74, y: 14, w: 140, size: 12, color: C['text/muted'] });
makeRect({ parent: kPanel, x: 16, y: 36, w: 318, h: 6, radius: 999, fill: C['bg/surface-alt'] });
[
  ['Latih semua kanji', 16, 52, 318, 'primary'],
  ['Hafal semua (307)', 16, 104, 318, 'secondary'],
  ['Cerita AI kanji (307)', 16, 154, 318, 'secondary'],
].forEach(([label, x, y, w, variant]) => {
  const btn = addButton(kPanel, null, { label, x, y, w, h: 44, variant, fontSize: 12 });
  trackTouchTarget(P16, label, 20 + x, 290 + y, w, 44);
  if (variant === 'primary') links.push({ from: btn, to: S.s02 });
});
[...'一二三四五六七八九十百千万私母'].forEach((k, i) => {
  const x = 20 + (i % 5) * 71.5;
  const y = 516 + Math.floor(i / 5) * 72;
  const cell = makeFrame({ parent: S.s16, x, y, w: 64, h: 60, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 10, name: `Kanji/Cell_${i + 1}` });
  makeText({ parent: cell, text: k, x: 0, y: 6, w: 64, size: 24, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
  makeText({ parent: cell, text: `#${i + 1}`, x: 0, y: 42, w: 64, size: 10, color: C['text/muted'], align: 'center' });
  trackTouchTarget(P16, `Cell_${i + 1}`, x, y, 64, 60);
  if (i === 0) links.push({ from: cell, to: S.s13 });
});
addBottomNav(S.s16, P16, 'browse');

for (const { activeTab, refs } of navs) {
  const target = { home: S.s01, browse: S.s05, progress: S.s15, settings: S.s07 };
  for (const key of Object.keys(target)) if (key !== activeTab) links.push({ from: refs[key], to: target[key] });
}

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

console.log(`OK: WCAG 2.1 contrast audit passed (${contrastReport.length} pairs across Indigo Terang & Indigo Gelap).`);
console.log(`OK: Safe layout audit passed (${interactiveChecks.length} interactive targets verified >= 44x44 and inside safe area).`);
console.log(`OK: Wrote ${steps.length} FigCraft steps to: ${scriptPath}`);
console.log(`Target .figcraft output: ${outFilePath}`);
