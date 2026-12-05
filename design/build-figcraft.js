#!/usr/bin/env node
/**
 * Kotodama v0.9.1 Design System & 14-Screen Prototype Generator for FigCraft 0.18.1
 * 1:1 mirror of the shipped Kotodama v0.9.1 UI (crates/app/src/main.rs + i18n.rs).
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

function addAppBar(screen, screenName, { title, kicker, leftIcon, rightBadge, leftTargetAs }) {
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
  if (kicker) {
    makeText({
      parent: screen,
      text: kicker,
      x: tx,
      y: 54,
      w: 230,
      size: 10,
      weight: 'SemiBold',
      family: FONT_JP,
      color: C['accent/text'],
      name: `${screenName}/Kicker`,
    });
    makeText({
      parent: screen,
      text: title,
      x: tx,
      y: 69,
      w: rightBadge ? 200 : 280,
      size: 21,
      weight: 'Bold',
      color: C['text/ink'],
      name: `${screenName}/Title`,
    });
  } else {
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
  }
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
  return leftBtn;
}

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
      fill: isAct ? C['accent/primary'] : 'none',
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
      color: isAct ? C['accent/on-primary'] : C['text/muted'],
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

cmd('file.new', { name: 'Kotodama v0.8.2 — Design System & Prototype' });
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
  text: 'KOTODAMA v0.8.2 · DESIGN SYSTEM',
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
  ['Editorial Kicker', '10 px SemiBold JP', 11, 'SemiBold', 'ことだま · LATIHAN HARIAN'],
  ['Display / Stat', '30 px Bold', 28, 'Bold', '14 Jatuh Tempo · 1.819 Kartu'],
  ['Judul Layar', '21 px Bold', 21, 'Bold', 'Kotodama · Telusuri · Pengaturan'],
  ['Body & Opsi', '15 px Medium', 15, 'Medium', 'pelajar, mahasiswa · Simpan Cerita'],
  ['Label & Badge', '11 px SemiBold', 12, 'SemiBold', 'SESI HARIAN · AI GENERATOR · v0.5.0'],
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

makeText({ parent: ds02, text: 'IKON VEKTOR & SAFE LAYOUT', x: 40, y: 36, size: 12, weight: 'SemiBold', color: C['accent/text'] });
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
makeText({ parent: bp, text: 'EDITORIAL APP BAR · 56 px (Kicker + Title + Badge)', x: 0, y: 69, w: 390, size: 11, weight: 'SemiBold', color: C['text/ink'], align: 'center' });
makeRect({ parent: bp, x: 0, y: 104, w: 20, h: 642, fill: C['status/success-bg'], name: 'Zone/GutterLeft20' });
makeRect({ parent: bp, x: 370, y: 104, w: 20, h: 642, fill: C['status/success-bg'], name: 'Zone/GutterRight20' });
makeRect({ parent: bp, x: 20, y: 116, w: 350, h: 618, radius: 10, fill: C['bg/surface'], stroke: C['status/success'], name: 'Zone/ContentSafe350' });
makeText({
  parent: bp,
  text: 'CONTENT SAFE ZONE\n\nLebar efektif: 350 px\nGutter kiri-kanan: 20 px\nScrollable, tinggi kartu otomatis\nFloating Snackbar 3.5 dtk di atas nav',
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
makeText({ parent: ds03, text: 'KOMPONEN UI v0.9.1', x: 40, y: 36, size: 12, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: ds03, text: 'Komponen Utama Kotodama (Identik dengan Leptos CSS)', x: 40, y: 56, size: 24, weight: 'Bold', color: C['text/ink'] });

const btnSpecs = [
  ['Button/Primary', 'Mulai Drill (Campur)', 'primary', 40, 120],
  ['Button/Secondary', '✨ Buat Kalimat + Furigana AI', 'secondary', 40, 186],
  ['Button/Ghost', 'Batal', 'ghost', 40, 252],
  ['Button/Destructive', 'Hapus Kartu CSV Kustom', 'destructive', 40, 318],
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
  const badge = makeFrame({ parent: opt, x: 14, y: 15, w: 28, h: 28, fill: C['bg/surface-alt'], radius: 6, name: 'Num' });
  makeText({ parent: badge, text: num, x: 0, y: 6, w: 28, size: 12, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
  makeText({ parent: opt, text, x: 54, y: 19, w: 256, size: 15, weight: 'Medium', color: col });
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
makeText({ parent: listenDemo, text: 'LATIHAN DENGAR (LISTENING)', x: 16, y: 14, size: 10, weight: 'SemiBold', color: C['accent/text'] });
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
makeText({ parent: aiDemo, text: 'DeepSeek API Key (disimpan lokal saja)', x: 16, y: 14, w: 220, size: 13, weight: 'Medium', color: C['text/ink'] });
const aiBadge = makeFrame({ parent: aiDemo, x: 256, y: 12, w: 78, h: 24, fill: C['bg/surface-alt'], radius: 999, name: 'Badge/Status' });
makeText({ parent: aiBadge, text: 'Aktif', x: 0, y: 5, w: 78, size: 11, weight: 'SemiBold', color: C['accent/text'], align: 'center' });
const aiInp = makeFrame({ parent: aiDemo, x: 16, y: 52, w: 318, h: 42, fill: C['bg/canvas'], stroke: C['accent/indicator'], radius: 10, name: 'Input/Key' });
makeText({ parent: aiInp, text: '•••••••• (tersimpan lokal)', x: 12, y: 12, w: 290, size: 13, color: C['text/muted'] });
addButton(aiDemo, null, { label: 'Simpan Kunci', x: 16, y: 106, w: 154, h: 42, variant: 'primary', fontSize: 13 });
addButton(aiDemo, null, { label: 'Tes Koneksi', x: 180, y: 106, w: 154, h: 42, variant: 'secondary', fontSize: 13 });

// v0.9.0 - v0.9.1 Component Specimens on DS-03
makeText({ parent: ds03, text: 'Komponen v0.9.0 – v0.9.1 (Mode Motor, Mnemonik 2-Baris, Kanji Confuser, Komponen Bersuara)', x: 40, y: 650, size: 13, weight: 'Bold', color: C['accent/text'] });

// 1. Mini-Player Mode Motor
const mpSpec = makeFrame({ parent: ds03, x: 40, y: 682, w: 350, h: 54, name: 'Component/MiniPlayerBar', fill: C['accent/primary'], radius: 14 });
makeText({ parent: mpSpec, text: '● 🎧 味 · rasa (2/23)', x: 16, y: 17, w: 220, size: 13, weight: 'SemiBold', family: FONT_JP, color: C['accent/on-primary'] });
makeText({ parent: mpSpec, text: '▶', x: 266, y: 15, w: 30, size: 14, weight: 'Bold', color: C['accent/on-primary'], align: 'center' });
makeIcon({ parent: mpSpec, iconName: 'Icon/X', x: 310, y: 18, size: 18, color: C['accent/on-primary'] });

// 2. Voiced Component Chips
const vcWrap = makeFrame({ parent: ds03, x: 40, y: 752, w: 350, h: 92, name: 'Component/VoicedComponentChip', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 12 });
makeText({ parent: vcWrap, text: 'KOMPONEN KANJI BERSUARA (149/149)', x: 14, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
const vc1 = makeFrame({ parent: vcWrap, x: 14, y: 36, w: 152, h: 40, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 10 });
makeText({ parent: vc1, text: '亻 にんべん · orang', x: 10, y: 11, w: 112, size: 11, weight: 'SemiBold', family: FONT_JP, color: C['text/ink'] });
makeIcon({ parent: vc1, iconName: 'Icon/Volume', x: 128, y: 12, size: 15, color: C['accent/text'] });
const vc2 = makeFrame({ parent: vcWrap, x: 176, y: 36, w: 152, h: 40, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 10 });
makeText({ parent: vc2, text: '木 き · pohon', x: 10, y: 11, w: 112, size: 11, weight: 'SemiBold', family: FONT_JP, color: C['text/ink'] });
makeIcon({ parent: vc2, iconName: 'Icon/Volume', x: 128, y: 12, size: 15, color: C['accent/text'] });

// 3. 2-Row WaniKani-Indo Mnemonic Card
const mnSpec = makeFrame({ parent: ds03, x: 430, y: 682, w: 350, h: 162, name: 'Component/KanjiMnemonic2Row', fill: C['bg/surface'], stroke: C['accent/indicator'], radius: 14 });
makeText({ parent: mnSpec, text: 'JEMBATAN KELEDAI (CARA HAFAL)', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: mnSpec, text: '👁️ VISUAL ARTI', x: 16, y: 34, size: 10, weight: 'Bold', color: C['text/muted'] });
makeText({ parent: mnSpec, text: 'Orang (亻) bersandar di bawah pohon (木) rindang untuk istirahat.', x: 16, y: 50, w: 318, size: 12, lineHeight: 17, color: C['text/ink'] });
makeRect({ parent: mnSpec, x: 16, y: 94, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: mnSpec, text: '🔊 JEMBATAN BACAAN', x: 16, y: 104, size: 10, weight: 'Bold', color: C['text/muted'] });
makeText({ parent: mnSpec, text: 'KYUU (きゅう): istirahat bikin antrean ("kyuu") kerja berhenti.', x: 16, y: 120, w: 318, size: 12, lineHeight: 17, color: C['text/ink'] });

// 4. Kanji Confuser 2-Column Card
const cfSpec = makeFrame({ parent: ds03, x: 40, y: 866, w: 350, h: 124, name: 'Component/KanjiConfuserPair', fill: C['bg/surface'], stroke: C['border/subtle'], radius: 14 });
makeText({ parent: cfSpec, text: 'KANJI TERTUKAR · BANDINGKAN', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['status/error-text'] });
const cfL = makeFrame({ parent: cfSpec, x: 16, y: 34, w: 152, h: 74, fill: C['status/success-bg'], stroke: C['status/success'], radius: 10 });
makeText({ parent: cfL, text: '待', x: 0, y: 8, w: 152, size: 28, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: cfL, text: 'menunggu · ま.つ', x: 0, y: 46, w: 152, size: 11, color: C['status/success-text'], align: 'center' });
const cfR = makeFrame({ parent: cfSpec, x: 182, y: 34, w: 152, h: 74, fill: C['status/error-bg'], stroke: C['status/error'], radius: 10 });
makeText({ parent: cfR, text: '持', x: 0, y: 8, w: 152, size: 28, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: cfR, text: 'membawa · も.つ', x: 0, y: 46, w: 152, size: 11, color: C['status/error-text'], align: 'center' });

// ===========================================================================
// PAGE 2: 14 MOBILE SCREENS (390 × 844) — 1:1 WITH KOTODAMA v0.9.1
// ===========================================================================
cmd('page.select', { id: ref(screensPage) });
cmd('proto.settings', { width: 390, height: 844, background: '#0E131D' });

const SCREEN_GAP = 60;
const sx = (idx) => idx * (SAFE.width + SCREEN_GAP);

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
  ['s10', '10 Mode Motor (Shadowing)'],
  ['s11', '11 Telusuri — Bab Kotoba'],
  ['s12', '12 Telusuri — Partikel N5'],
  ['s13', '13 Detail Kanji'],
  ['s14', '14 Drill Kanji — Umpan Balik'],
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

cmd('proto.flow.add', { start: ref(S.s01), name: 'Alur Utama Kotodama v0.9.1' });

const links = [];

// ---------------------------------------------------------------------------
// SCREEN 01: BERANDA (matches Screen::Home in main.rs)
// ---------------------------------------------------------------------------
addAppBar(S.s01, '01 Beranda', {
  kicker: 'ことだま · LATIHAN HARIAN',
  title: 'Kotodama',
  rightBadge: '1.819 kartu',
});

// Resume session card
const resumeBanner = makeFrame({
  parent: S.s01,
  x: 20,
  y: 112,
  w: 350,
  h: 60,
  name: 'Beranda/ResumeBanner',
  fill: C['bg/surface'],
  stroke: C['accent/indicator'],
  radius: 12,
});
trackTouchTarget('01 Beranda', 'ResumeBanner', 20, 112, 350, 60);
makeText({ parent: resumeBanner, text: 'LANJUTKAN SESI', x: 16, y: 11, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: resumeBanner, text: 'Soal 7 dari 20', x: 16, y: 27, w: 280, size: 15, weight: 'SemiBold', color: C['text/ink'] });
makeIcon({ parent: resumeBanner, iconName: 'Icon/ChevronRight', x: 316, y: 21, size: 18, color: C['accent/text'] });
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
    y: 184,
    w: 110,
    h: 94,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
    name: `Beranda/Stat/${lbl}`,
  });
  makeText({ parent: tile, text: lbl, x: 12, y: 11, w: 86, size: 11, weight: 'Medium', color: C['text/muted'] });
  makeText({ parent: tile, text: val, x: 12, y: 30, w: 60, size: 28, weight: 'Bold', color: accent ? C['accent/text'] : C['text/ink'] });
  if (lbl === 'Streak') {
    makeIcon({ parent: tile, iconName: 'Icon/Flame', x: 44, y: 38, size: 17, color: C['accent/indicator'] });
  }
  makeText({ parent: tile, text: sub, x: 12, y: 68, w: 86, size: 10, color: C['text/muted'] });
});

// Session Card (with real segmented control!)
const startCard = makeFrame({
  parent: S.s01,
  x: 20,
  y: 290,
  w: 350,
  h: 274,
  name: 'Beranda/StartCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: startCard, text: 'SESI HARIAN', x: 16, y: 14, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: startCard, text: 'Siap latihan 15 soal (Campur)', x: 16, y: 32, w: 318, size: 17, weight: 'Bold', color: C['text/ink'] });
makeText({ parent: startCard, text: '14 jatuh tempo + 10 baru · Offline penuh', x: 16, y: 58, w: 318, size: 12, color: C['text/muted'] });

const s01StartBtn = addButton(startCard, null, { label: 'Mulai Drill (Campur)', x: 16, y: 90, w: 318, h: 50, variant: 'primary' });
trackTouchTarget('01 Beranda', 'Mulai Drill', 36, 380, 318, 50);
links.push({ from: s01StartBtn, to: S.s02 });

addSegmentedControl(startCard, '01 Beranda', {
  items: ['Campur', 'Kana', 'Kanji', 'Kotoba'],
  activeIndex: 0,
  x: 16,
  y: 152,
  w: 318,
  h: 44,
  absX: 36,
  absY: 442,
});

// Integrated 2-layer Progres Penguasaan inside StartCard (v0.8.0 declutter)
makeRect({ parent: startCard, x: 16, y: 208, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: startCard, text: 'Progres Penguasaan', x: 16, y: 218, w: 140, size: 11, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: startCard, text: '148 hafal · +42 belajar / 1.819', x: 156, y: 218, w: 178, size: 11, color: C['text/muted'], align: 'right' });
makeRect({ parent: startCard, x: 16, y: 242, w: 318, h: 8, radius: 999, fill: C['bg/surface-alt'], name: 'Progress/Track' });
makeRect({ parent: startCard, x: 16, y: 242, w: 124, h: 8, radius: 999, fill: '#C8D8FA', name: 'Progress/Learning' });
makeRect({ parent: startCard, x: 16, y: 242, w: 72, h: 8, radius: 999, fill: C['accent/indicator'], name: 'Progress/Fill' });

// 2-Column Compact Quick Actions (Mode Motor Shadowing + Dengar, v0.9.0)
const commuteCard = makeFrame({
  parent: S.s01,
  x: 20,
  y: 576,
  w: 170,
  h: 82,
  name: 'Beranda/QuickCommute',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
trackTouchTarget('01 Beranda', 'CommuteShadowing', 20, 576, 170, 82);
makeText({ parent: commuteCard, text: 'SHADOWING', x: 14, y: 12, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeIcon({ parent: commuteCard, iconName: 'Icon/Volume', x: 138, y: 10, size: 16, color: C['accent/text'] });
makeText({ parent: commuteCard, text: 'Mode Motor (Shadowing)', x: 14, y: 34, w: 142, size: 13, weight: 'Bold', lineHeight: 17, color: C['text/ink'] });
links.push({ from: commuteCard, to: S.s10 });

const listenCard = makeFrame({
  parent: S.s01,
  x: 200,
  y: 576,
  w: 170,
  h: 82,
  name: 'Beranda/QuickListen',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
trackTouchTarget('01 Beranda', 'ListeningDrill', 200, 576, 170, 82);
makeText({ parent: listenCard, text: 'DENGAR', x: 14, y: 12, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeIcon({ parent: listenCard, iconName: 'Icon/Volume', x: 138, y: 10, size: 16, color: C['accent/text'] });
makeText({ parent: listenCard, text: 'Drill Pendengaran Kotoba', x: 14, y: 34, w: 142, size: 13, weight: 'Bold', lineHeight: 17, color: C['text/ink'] });
links.push({ from: listenCard, to: S.s02 });

// Floating Mini-Player Mode Motor (solid --primary above BottomNav, v0.9.0)
const miniBar = makeFrame({
  parent: S.s01,
  x: 20,
  y: 678,
  w: 350,
  h: 54,
  name: 'Beranda/MiniPlayer',
  fill: C['accent/primary'],
  radius: 14,
});
trackTouchTarget('01 Beranda', 'MiniPlayer', 20, 678, 350, 54);
makeText({ parent: miniBar, text: '● 🎧 味 · rasa (2/23)', x: 16, y: 17, w: 220, size: 13, weight: 'SemiBold', family: FONT_JP, color: C['accent/on-primary'] });
makeText({ parent: miniBar, text: '▶', x: 268, y: 16, w: 28, size: 14, weight: 'Bold', color: C['accent/on-primary'], align: 'center' });
makeIcon({ parent: miniBar, iconName: 'Icon/X', x: 312, y: 18, size: 18, color: C['accent/on-primary'] });
links.push({ from: miniBar, to: S.s10 });

const s01Nav = addBottomNav(S.s01, '01 Beranda', 'home');
links.push({ from: s01Nav.browse, to: S.s05 }, { from: s01Nav.settings, to: S.s07 });

// ---------------------------------------------------------------------------
// SCREEN 02: DRILL (matches Screen::Drill in main.rs — with Dengar TTS pill!)
// ---------------------------------------------------------------------------
const s02Close = addAppBar(S.s02, '02 Drill', { title: '7 / 20', leftIcon: 'Icon/X', rightBadge: 'Kotoba' });
links.push({ from: s02Close, to: S.s01 });

makeRect({ parent: S.s02, x: 20, y: 110, w: 350, h: 6, radius: 999, fill: C['bg/surface-alt'], name: 'Drill/Track' });
makeRect({ parent: S.s02, x: 20, y: 110, w: 122, h: 6, radius: 999, fill: C['accent/indicator'], name: 'Drill/Fill' });

const promptCard = makeFrame({
  parent: S.s02,
  x: 20,
  y: 132,
  w: 350,
  h: 234,
  name: 'Drill/PromptCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 16,
});
makeText({ parent: promptCard, text: 'PILIH ARTI YANG TEPAT', x: 0, y: 24, w: 350, size: 11, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
makeText({ parent: promptCard, text: '学生', x: 0, y: 62, w: 350, size: 68, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
addSpeakPill(promptCard, null, { x: 123, y: 170, w: 104, h: 36, label: 'Dengar' });

const drillOpts = [
  ['1', 'pelajar, mahasiswa'],
  ['2', 'karyawan kantor (pegawai perusahaan)'],
  ['3', 'guru'],
  ['4', 'pelajar asing (mahasiswa internasional)'],
];
drillOpts.forEach(([num, label], i) => {
  const oy = 392 + i * 74;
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
// SCREEN 03: DRILL — UMPAN BALIK (matches Screen::Drill feedback in main.rs)
// ---------------------------------------------------------------------------
const s03Close = addAppBar(S.s03, '03 Drill — Umpan Balik', { title: '7 / 20', leftIcon: 'Icon/X', rightBadge: 'Kotoba' });
links.push({ from: s03Close, to: S.s01 });

makeRect({ parent: S.s03, x: 20, y: 110, w: 350, h: 6, radius: 999, fill: C['bg/surface-alt'] });
makeRect({ parent: S.s03, x: 20, y: 110, w: 122, h: 6, radius: 999, fill: C['accent/indicator'] });

// Success banner + speaker button
const fbBanner = makeFrame({
  parent: S.s03,
  x: 20,
  y: 128,
  w: 350,
  h: 64,
  name: 'Feedback/SuccessBanner',
  fill: C['status/success-bg'],
  stroke: C['status/success'],
  radius: 12,
});
makeIcon({ parent: fbBanner, iconName: 'Icon/CheckCircle', x: 14, y: 21, size: 22, color: C['status/success'] });
makeText({ parent: fbBanner, text: 'Benar', x: 46, y: 12, size: 15, weight: 'Bold', color: C['status/success-text'] });
makeText({ parent: fbBanner, text: 'Jawaban: pelajar, mahasiswa', x: 46, y: 34, w: 242, size: 13, weight: 'Medium', color: C['status/success-text'] });
const fbSpeak = makeFrame({ parent: fbBanner, x: 296, y: 12, w: 40, h: 40, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 10, name: 'Feedback/SpeakBtn' });
makeIcon({ parent: fbSpeak, iconName: 'Icon/Volume', x: 10, y: 10, size: 18, color: C['accent/text'] });

// Feedback detail card (term + stage dots + Cerita Saya + Furigana example)
const fbCard = makeFrame({
  parent: S.s03,
  x: 20,
  y: 204,
  w: 350,
  h: 356,
  name: 'Feedback/CardDetail',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: fbCard, text: '学生', x: 18, y: 14, size: 34, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
makeText({ parent: fbCard, text: 'がくせい · gakusei', x: 18, y: 60, size: 13, family: FONT_JP, color: C['text/muted'] });
addStageDots(fbCard, 212, 24, 3, 'Dikuasai');

// Cerita Saya (Mnemonic)
makeRect({ parent: fbCard, x: 18, y: 92, w: 314, h: 1, fill: C['border/subtle'] });
makeText({ parent: fbCard, text: 'CERITA SAYA (MNEMONIK PRIBADI)', x: 18, y: 106, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({
  parent: fbCard,
  text: 'Anak yang belajar (学) sepanjang hidup (生) itu adalah pelajar (gakusei).',
  x: 18,
  y: 126,
  w: 314,
  size: 13,
  lineHeight: 19,
  color: C['text/ink'],
});

// Example sentence with Furigana ruby + mini speaker
makeRect({ parent: fbCard, x: 18, y: 178, w: 314, h: 1, fill: C['border/subtle'] });
makeText({ parent: fbCard, text: 'CONTOH KALIMAT', x: 18, y: 194, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeIcon({ parent: fbCard, iconName: 'Icon/Volume', x: 312, y: 190, size: 16, color: C['accent/text'] });
// Ruby furigana above kanji
makeText({ parent: fbCard, text: 'がくせい', x: 46, y: 214, size: 10, family: FONT_JP, color: C['accent/text'] });
makeText({ parent: fbCard, text: '私は 学生 ですか。', x: 18, y: 228, w: 314, size: 17, weight: 'Medium', family: FONT_JP, color: C['text/ink'] });
makeText({ parent: fbCard, text: 'Apakah kamu seorang pelajar?', x: 18, y: 256, w: 314, size: 13, color: C['text/muted'] });

// Catatan
makeRect({ parent: fbCard, x: 18, y: 288, w: 314, h: 1, fill: C['border/subtle'] });
makeText({ parent: fbCard, text: 'CATATAN', x: 18, y: 302, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: fbCard, text: 'Dipakai untuk pelajar SMA atau mahasiswa universitas.', x: 18, y: 320, w: 314, size: 12, color: C['text/ink'] });

// Clean feedback screen (4 leftover MCQ options hidden after answering in v0.9.1)
const s03Next = addButton(S.s03, '03 Drill — Umpan Balik', { label: 'Lanjut', x: 20, y: 742, w: 350, h: 52, variant: 'primary' });
links.push({ from: s03Next, to: S.s04 });

// ---------------------------------------------------------------------------
// SCREEN 04: RINGKASAN SESI (matches Screen::Summary in main.rs)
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
makeText({ parent: sumHero, text: 'Akurasi 90%', x: 0, y: 96, w: 350, size: 13, color: C['text/muted'], align: 'center' });
makeText({ parent: sumHero, text: 'Semua jawaban tersimpan aman di perangkat', x: 0, y: 118, w: 350, size: 11, color: C['status/success-text'], align: 'center' });

makeText({ parent: S.s04, text: 'KARTU YANG SALAH (2)', x: 20, y: 288, size: 11, weight: 'SemiBold', color: C['text/muted'] });

const missedCards = [
  ['〜さん', '-san', 'Pak / Bu / Mas / Mbak ~'],
  ['会社員', 'kaishain', 'karyawan kantor'],
];
missedCards.forEach(([term, read, mean], i) => {
  const my = 312 + i * 78;
  const row = makeFrame({
    parent: S.s04,
    x: 20,
    y: my,
    w: 350,
    h: 66,
    name: `Summary/Missed_${i + 1}`,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
  });
  trackTouchTarget('04 Ringkasan Sesi', `Missed_${i + 1}`, 20, my, 350, 66);
  makeText({ parent: row, text: term, x: 16, y: 12, size: 19, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: row, text: read, x: 16, y: 40, size: 11, color: C['text/muted'] });
  makeText({ parent: row, text: mean, x: 134, y: 23, w: 200, size: 13, weight: 'Medium', color: C['text/muted'], align: 'right' });
  links.push({ from: row, to: S.s06 });
});

const s04Retry = addButton(S.s04, '04 Ringkasan Sesi', { label: 'Ulangi 2 Kartu Salah', x: 20, y: 616, w: 350, h: 48, variant: 'secondary' });
const s04Again = addButton(S.s04, '04 Ringkasan Sesi', { label: 'Mulai Sesi Baru', x: 20, y: 676, w: 350, h: 48, variant: 'secondary' });
const s04Home = addButton(S.s04, '04 Ringkasan Sesi', { label: 'Kembali ke Beranda', x: 20, y: 736, w: 350, h: 50, variant: 'primary' });
links.push({ from: s04Retry, to: S.s02 }, { from: s04Again, to: S.s02 }, { from: s04Home, to: S.s01 });

// ---------------------------------------------------------------------------
// SCREEN 05: TELUSURI (matches Screen::Browse v0.7.0 with Pilih pill!)
// ---------------------------------------------------------------------------
addAppBar(S.s05, '05 Telusuri', {
  kicker: '探索 · KOLEKSI KARTU',
  title: 'Telusuri',
  rightBadge: '✓ Pilih',
});

const searchBox = makeFrame({
  parent: S.s05,
  x: 20,
  y: 112,
  w: 350,
  h: 46,
  name: 'Browse/SearchInput',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 10,
});
trackTouchTarget('05 Telusuri', 'SearchInput', 20, 112, 350, 46);
makeIcon({ parent: searchBox, iconName: 'Icon/Search', x: 14, y: 14, size: 18, color: C['text/muted'] });
makeText({ parent: searchBox, text: 'Cari kata, bacaan, romaji, arti…', x: 42, y: 14, w: 294, size: 14, color: C['text/muted'] });

// Filter chips from main.rs (Semua | Kana | Kanji | Kotoba | Partikel)
const filterPills = [
  ['Semua', 64, true],
  ['Kana', 58, false],
  ['Kanji', 58, false],
  ['Kotoba', 68, false],
  ['Partikel', 72, false],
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
  if (lbl === 'Kotoba') links.push({ from: pill, to: S.s11 });
  if (lbl === 'Partikel') links.push({ from: pill, to: S.s12 });
  if (lbl === 'Kanji') links.push({ from: pill, to: S.s13 });
  fx += fw + 7;
});

const browseItems = [
  ['学生', 'がくせい', 'pelajar, mahasiswa', 'Dikuasai', 3, 'N5'],
  ['先生', 'せんせい', 'guru', 'Dikuasai', 4, 'N5'],
  ['学校', 'がっこう', 'sekolah', 'Belajar', 2, 'N5'],
  ['図書館', 'としょかん', 'perpustakaan', 'Belajar', 1, 'N5'],
  ['あ', 'a', 'hiragana a', 'Dikuasai', 4, 'Kana'],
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
  makeText({ parent: row, text: term, x: 14, y: 12, size: term.length > 2 ? 18 : 22, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: row, text: read, x: 14, y: 46, size: 11, family: FONT_JP, color: C['text/muted'] });
  makeText({ parent: row, text: mean, x: 108, y: 14, w: 200, size: 14, weight: 'Medium', color: C['text/ink'] });
  addStageDots(row, 108, 46, stg, stgLbl);
  makeText({ parent: row, text: tag, x: 256, y: 62, w: 58, size: 10, color: C['text/muted'], align: 'right' });
  makeIcon({ parent: row, iconName: 'Icon/ChevronRight', x: 320, y: 33, size: 18, color: C['text/muted'] });
  links.push({ from: row, to: S.s06 });
});

const s05Nav = addBottomNav(S.s05, '05 Telusuri', 'browse');
links.push({ from: s05Nav.home, to: S.s01 }, { from: s05Nav.settings, to: S.s07 });

// ---------------------------------------------------------------------------
// SCREEN 06: DETAIL KARTU (matches Screen::Detail in main.rs — TTS + Furigana + AI + Cerita Saya)
// ---------------------------------------------------------------------------
const s06Back = addAppBar(S.s06, '06 Detail Kartu', {
  title: 'Detail Kartu',
  leftIcon: 'Icon/ArrowLeft',
  rightBadge: 'OpenJLPT',
});
links.push({ from: s06Back, to: S.s05 });

// Prev / Next Bar (matches Detail flashcard nav in v0.9.1)
const detNav = makeFrame({
  parent: S.s06,
  x: 20,
  y: 110,
  w: 350,
  h: 44,
  name: 'Detail/PrevNextBar',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
trackTouchTarget('06 Detail Kartu', 'PrevCard', 26, 110, 108, 44);
const detPrevBtn = makeFrame({ parent: detNav, x: 8, y: 5, w: 102, h: 34, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 8 });
makeText({ parent: detPrevBtn, text: '‹ Sebelumnya', x: 0, y: 9, w: 102, size: 11, weight: 'Bold', color: C['accent/text'], align: 'center' });
makeText({ parent: detNav, text: '2 / 16', x: 115, y: 14, w: 120, size: 12, weight: 'Bold', color: C['text/muted'], align: 'center' });
trackTouchTarget('06 Detail Kartu', 'NextCard', 240, 110, 108, 44);
const detNextBtn = makeFrame({ parent: detNav, x: 240, y: 5, w: 102, h: 34, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 8 });
makeText({ parent: detNextBtn, text: 'Berikutnya ›', x: 0, y: 9, w: 102, size: 11, weight: 'Bold', color: C['accent/text'], align: 'center' });

// Hero Card + Dengar TTS pill
const detHero = makeFrame({
  parent: S.s06,
  x: 20,
  y: 164,
  w: 350,
  h: 158,
  name: 'Detail/Hero',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: detHero, text: 'せんせい', x: 0, y: 12, w: 350, size: 14, family: FONT_JP, color: C['text/muted'], align: 'center' });
makeText({ parent: detHero, text: '先生', x: 0, y: 30, w: 350, size: 46, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: detHero, text: 'sensei', x: 0, y: 88, w: 350, size: 13, weight: 'Medium', color: C['text/muted'], align: 'center' });
addSpeakPill(detHero, null, { x: 123, y: 112, w: 104, h: 36, label: 'Dengar' });

// Meaning + Example (Furigana)
const detInfo = makeFrame({
  parent: S.s06,
  x: 20,
  y: 332,
  w: 350,
  h: 174,
  name: 'Detail/InfoCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: detInfo, text: 'ARTI', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: detInfo, text: 'guru, pengajar', x: 16, y: 28, size: 17, weight: 'Bold', color: C['text/ink'] });

makeRect({ parent: detInfo, x: 16, y: 58, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: detInfo, text: 'CONTOH KALIMAT', x: 16, y: 70, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeIcon({ parent: detInfo, iconName: 'Icon/Volume', x: 316, y: 66, size: 16, color: C['accent/text'] });
makeText({ parent: detInfo, text: 'せんせい', x: 52, y: 88, size: 10, family: FONT_JP, color: C['accent/text'] });
makeText({ parent: detInfo, text: '田中 先生 は やさしいです。', x: 16, y: 101, w: 318, size: 15, family: FONT_JP, color: C['text/ink'] });
makeText({ parent: detInfo, text: 'Anti-Manja: Kanji hafal tanpa furigana · Ketuk untuk intip', x: 16, y: 124, w: 318, size: 10, color: C['text/muted'] });
makeText({ parent: detInfo, text: 'Pak Guru Tanaka orangnya baik hati.', x: 16, y: 140, w: 318, size: 12, color: C['text/muted'] });

// Progressive Disclosure Note & AI Card (v0.8.0 declutter)
const detNote = makeFrame({
  parent: S.s06,
  x: 20,
  y: 516,
  w: 350,
  h: 96,
  name: 'Detail/UserNoteCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: detNote, text: 'CERITA SAYA (MNEMONIK PRIBADI)', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: detNote, text: 'Edit / AI', x: 274, y: 11, w: 60, size: 11, weight: 'Bold', color: C['accent/text'], align: 'right' });
makeText({
  parent: detNote,
  text: 'Orang yang lahir (生) lebih dulu (先) membimbing kita sebagai guru (sensei).',
  x: 16,
  y: 34,
  w: 318,
  size: 12,
  lineHeight: 18,
  color: C['text/ink'],
});

// Footer CTA (matches Screen::Detail footer: Tandai Sudah Hafal + Hafal & Lanjut)
addButton(S.s06, '06 Detail Kartu', {
  label: 'Tandai Sudah Hafal',
  x: 20,
  y: 742,
  w: 164,
  h: 50,
  variant: 'secondary',
  fontSize: 13,
});
const s06Reset = addButton(S.s06, '06 Detail Kartu', {
  label: '✓ Hafal & Lanjut ›',
  x: 194,
  y: 742,
  w: 176,
  h: 50,
  variant: 'primary',
  fontSize: 13,
});
links.push({ from: s06Reset, to: S.s02 });

// ---------------------------------------------------------------------------
// SCREEN 07: PENGATURAN (matches Screen::Settings v0.8.0 1:1 — Progressive Disclosure!)
// ---------------------------------------------------------------------------
addAppBar(S.s07, '07 Pengaturan', {
  kicker: '設定 · PREFERENSI',
  title: 'Pengaturan',
  rightBadge: 'v0.9.1',
});

makeText({ parent: S.s07, text: 'SESI HARIAN', x: 20, y: 110, size: 11, weight: 'SemiBold', color: C['text/muted'] });

const setDaily = makeFrame({
  parent: S.s07,
  x: 20,
  y: 128,
  w: 350,
  h: 136,
  name: 'Settings/DailyGroup',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});

// Tema warna
makeText({ parent: setDaily, text: 'Tema warna', x: 16, y: 12, size: 13, weight: 'Medium', color: C['text/ink'] });
addSegmentedControl(setDaily, '07 Pengaturan', {
  items: ['Indigo Terang', 'Indigo Gelap'],
  activeIndex: 0,
  x: 16,
  y: 34,
  w: 318,
  h: 44,
  absX: 36,
  absY: 162,
});

// TTS otomatis
makeRect({ parent: setDaily, x: 16, y: 88, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: setDaily, text: 'TTS otomatis (soal & umpan balik)', x: 16, y: 102, w: 256, size: 13, weight: 'Medium', color: C['text/ink'] });
addToggleSwitch(setDaily, 290, 98, true);

// PENGINGAT HARIAN (OFFLINE) — v0.8.0 Smart Auto-Skip!
makeText({ parent: S.s07, text: 'PENGINGAT HARIAN (OFFLINE)', x: 20, y: 276, size: 11, weight: 'SemiBold', color: C['text/muted'] });

const setNotif = makeFrame({
  parent: S.s07,
  x: 20,
  y: 294,
  w: 350,
  h: 244,
  name: 'Settings/DailyReminder',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: setNotif, text: 'Aktifkan pengingat harian', x: 16, y: 16, w: 230, size: 13, weight: 'Medium', color: C['text/ink'] });
addToggleSwitch(setNotif, 290, 12, true);
makeRect({ parent: setNotif, x: 16, y: 48, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: setNotif, text: 'Jam pengingat', x: 16, y: 64, w: 160, size: 13, weight: 'Medium', color: C['text/ink'] });
const timeBox = makeFrame({ parent: setNotif, x: 252, y: 56, w: 82, h: 32, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 8 });
makeText({ parent: timeBox, text: '20:00', x: 0, y: 7, w: 82, size: 13, weight: 'Bold', color: C['text/ink'], align: 'center' });

// 7 Day chips (Sen..Min)
const dayLabels = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'];
dayLabels.forEach((dl, idx) => {
  const dx = 16 + idx * 46;
  const isAct = idx < 6;
  const chip = makeFrame({
    parent: setNotif,
    x: dx,
    y: 98,
    w: 42,
    h: 34,
    fill: isAct ? C['accent/primary'] : C['bg/canvas'],
    stroke: isAct ? undefined : C['border/subtle'],
    radius: 8,
  });
  makeText({ parent: chip, text: dl, x: 0, y: 9, w: 42, size: 11, weight: 'SemiBold', color: isAct ? C['accent/on-primary'] : C['text/muted'], align: 'center' });
});

// Save / Test buttons + Smart Auto-Skip live status pill
addButton(setNotif, null, { label: 'Simpan Jadwal', x: 16, y: 144, w: 154, h: 44, variant: 'primary', fontSize: 13 });
trackTouchTarget('07 Pengaturan', 'SaveNotif', 36, 438, 154, 44);
addButton(setNotif, null, { label: 'Tes Notifikasi', x: 180, y: 144, w: 154, h: 44, variant: 'secondary', fontSize: 13 });
trackTouchTarget('07 Pengaturan', 'TestNotif', 200, 438, 154, 44);
const notifStatusPill = makeFrame({
  parent: setNotif,
  x: 16,
  y: 198,
  w: 318,
  h: 32,
  fill: C['status/success-bg'],
  radius: 10,
  name: 'Settings/NotifAutoSkipPill',
});
makeText({ parent: notifStatusPill, text: 'Hari ini sudah latihan ✓ · Pengingat hari ini dilewati', x: 10, y: 8, w: 298, size: 11, weight: 'SemiBold', color: C['status/success-text'] });

// Accordion: Preferensi Lanjutan & AI Generator (v0.8.0 Progressive Disclosure)
const setAcc = makeFrame({
  parent: S.s07,
  x: 20,
  y: 550,
  w: 350,
  h: 102,
  name: 'Settings/Accordions',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
trackTouchTarget('07 Pengaturan', 'AdvancedAcc', 20, 550, 350, 50);
makeText({ parent: setAcc, text: 'Preferensi Lanjutan', x: 16, y: 16, w: 190, size: 14, weight: 'Medium', color: C['text/ink'] });
makeText({ parent: setAcc, text: 'FSRS · Ketik ▾', x: 206, y: 16, w: 128, size: 12, weight: 'SemiBold', color: C['accent/text'], align: 'right' });
makeRect({ parent: setAcc, x: 16, y: 50, w: 318, h: 1, fill: C['border/subtle'] });
trackTouchTarget('07 Pengaturan', 'AIAcc', 20, 601, 350, 50);
makeText({ parent: setAcc, text: 'AI Generator (DeepSeek)', x: 16, y: 66, w: 210, size: 14, weight: 'Medium', color: C['text/ink'] });
makeText({ parent: setAcc, text: 'Aktif ▾', x: 230, y: 66, w: 104, size: 12, weight: 'SemiBold', color: C['accent/text'], align: 'right' });

// KOLEKSI KARTU (CSV)
const csvRow = makeFrame({
  parent: S.s07,
  x: 20,
  y: 664,
  w: 350,
  h: 50,
  name: 'Settings/ImportCsvRow',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 12,
});
trackTouchTarget('07 Pengaturan', 'ImportCsvRow', 20, 664, 350, 50);
makeText({ parent: csvRow, text: 'Impor CSV Anki (.csv)', x: 16, y: 16, w: 210, size: 14, weight: 'Medium', color: C['text/ink'] });
makeText({ parent: csvRow, text: '623 kartu', x: 230, y: 16, w: 104, size: 13, weight: 'SemiBold', color: C['accent/text'], align: 'right' });
links.push({ from: csvRow, to: S.s08 });

const s07Nav = addBottomNav(S.s07, '07 Pengaturan', 'settings');
links.push({ from: s07Nav.home, to: S.s01 }, { from: s07Nav.browse, to: S.s05 });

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
  ['Kartu Unik', '623', 'term + arti'],
  ['Digabung', '75', 'duplikat sama'],
  ['Error', '0', 'baris gagal'],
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
makeText({ parent: warnCard, text: 'Pemakaian Pribadi Saja', x: 46, y: 16, w: 286, size: 14, weight: 'Bold', color: C['status/error-text'] });
makeText({
  parent: warnCard,
  text: 'Pastikan berkas CSV hanya dipakai pribadi bila lisensinya belum terverifikasi. Kartu diimpor lokal tanpa menimpa progres lama.',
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
makeText({ parent: sampleCsv, text: 'PRATINJAU PARSING', x: 16, y: 14, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: sampleCsv, text: '学生 (がくせい) → pelajar, mahasiswa', x: 16, y: 36, w: 318, size: 14, weight: 'Medium', family: FONT_JP, color: C['text/ink'] });
makeText({ parent: sampleCsv, text: 'GUID: kotodama:kotoba:custom:v.gakusei:id', x: 16, y: 64, w: 318, size: 11, color: C['text/muted'] });

const s08Import = addButton(S.s08, '08 Impor CSV', { label: 'Impor 623 Kartu Lokal', x: 20, y: 676, w: 350, h: 50, variant: 'primary' });
const s08Cancel = addButton(S.s08, '08 Impor CSV', { label: 'Batal', x: 20, y: 738, w: 350, h: 48, variant: 'secondary' });
links.push({ from: s08Import, to: S.s09 }, { from: s08Cancel, to: S.s07 });

// ---------------------------------------------------------------------------
// SCREEN 09: IMPOR SELESAI (matches Screen::CsvDone in main.rs)
// ---------------------------------------------------------------------------
addAppBar(S.s09, '09 Impor Selesai', { title: 'Impor Selesai', rightBadge: 'Lokal' });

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
makeText({ parent: doneHero, text: '623 Kartu Ditambahkan', x: 0, y: 68, w: 350, size: 22, weight: 'Bold', color: C['text/ink'], align: 'center' });
makeText({ parent: doneHero, text: 'Tersimpan lokal di SQLite. Progres belajar lama tetap utuh.', x: 24, y: 106, w: 302, size: 13, lineHeight: 20, color: C['text/muted'], align: 'center' });

const s09Home = addButton(S.s09, '09 Impor Selesai', { label: 'Mulai Drill di Beranda', x: 20, y: 740, w: 350, h: 52, variant: 'primary' });
links.push({ from: s09Home, to: S.s01 });

// ---------------------------------------------------------------------------
// SCREEN 10: MODE MOTOR / SHADOWING (matches Screen::Commute in main.rs v0.9.0)
// ---------------------------------------------------------------------------
const s10Back = addAppBar(S.s10, '10 Mode Motor (Shadowing)', {
  kicker: '🎧 AUDIO SHADOWING',
  title: 'Mode Motor',
  leftIcon: 'Icon/ArrowLeft',
  rightBadge: 'Hands-Free',
});
links.push({ from: s10Back, to: S.s01 });

const comHero = makeFrame({
  parent: S.s10,
  x: 20,
  y: 112,
  w: 350,
  h: 222,
  name: 'Commute/HeroCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 16,
});
makeText({ parent: comHero, text: 'KARTU 2 / 23 · SEDANG DIPUTAR', x: 0, y: 18, w: 350, size: 10, weight: 'SemiBold', color: C['accent/text'], align: 'center' });
makeText({ parent: comHero, text: '味', x: 0, y: 42, w: 350, size: 64, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: comHero, text: 'あじ · aji', x: 0, y: 120, w: 350, size: 15, family: FONT_JP, color: C['text/muted'], align: 'center' });
makeText({ parent: comHero, text: 'rasa', x: 0, y: 146, w: 350, size: 19, weight: 'Bold', color: C['text/ink'], align: 'center' });
const comPhase = makeFrame({ parent: comHero, x: 75, y: 178, w: 200, h: 28, fill: C['bg/surface-alt'], radius: 999 });
makeText({ parent: comPhase, text: '● Jeda tirukan (2.0 dtk)…', x: 0, y: 6, w: 200, size: 11, weight: 'SemiBold', color: C['accent/text'], align: 'center' });

// Main Playback Controls (Prev · Play/Pause · Next)
const comPrev = addButton(S.s10, '10 Mode Motor (Shadowing)', { label: '⏮', x: 20, y: 350, w: 72, h: 52, variant: 'secondary', fontSize: 18 });
const comPlay = addButton(S.s10, '10 Mode Motor (Shadowing)', { label: '⏸  Jeda', x: 102, y: 350, w: 186, h: 52, variant: 'primary', fontSize: 16 });
const comNext = addButton(S.s10, '10 Mode Motor (Shadowing)', { label: '⏭', x: 298, y: 350, w: 72, h: 52, variant: 'secondary', fontSize: 18 });
void comPrev;
void comPlay;
void comNext;

// Quick Speed & Timer Chips (JP Speed · ID Speed · Sleep Timer)
const comChips = [
  ['JP 1.0x', 20, 110, true],
  ['ID 1.2x', 140, 110, true],
  ['Timer 15m', 260, 110, false],
];
comChips.forEach(([lbl, cx, cw, act]) => {
  const chip = makeFrame({
    parent: S.s10,
    x: cx,
    y: 418,
    w: cw,
    h: 44,
    fill: act ? C['bg/surface-alt'] : C['bg/surface'],
    stroke: act ? C['accent/indicator'] : C['border/subtle'],
    radius: 10,
    name: `Commute/Chip_${lbl}`,
  });
  trackTouchTarget('10 Mode Motor (Shadowing)', `Chip:${lbl}`, cx, 418, cw, 44);
  makeText({ parent: chip, text: lbl, x: 0, y: 13, w: cw, size: 12, weight: 'SemiBold', color: act ? C['accent/text'] : C['text/ink'], align: 'center' });
});

// Collapsible Audio & Source Config Card
const comCfg = makeFrame({
  parent: S.s10,
  x: 20,
  y: 478,
  w: 350,
  h: 164,
  name: 'Commute/ConfigCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: comCfg, text: 'PENGATURAN AUDIO & SUMBER', x: 16, y: 14, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: comCfg, text: 'Sumber Kartu', x: 16, y: 40, size: 13, color: C['text/ink'] });
makeText({ parent: comCfg, text: 'Jatuh Tempo + Baru', x: 150, y: 40, w: 184, size: 13, weight: 'SemiBold', color: C['accent/text'], align: 'right' });
makeRect({ parent: comCfg, x: 16, y: 68, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: comCfg, text: 'Ulangi Jepang', x: 16, y: 80, size: 13, color: C['text/ink'] });
makeText({ parent: comCfg, text: '2× · + Contoh Kalimat', x: 150, y: 80, w: 184, size: 13, weight: 'SemiBold', color: C['text/muted'], align: 'right' });
makeRect({ parent: comCfg, x: 16, y: 108, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: comCfg, text: 'Auto-Streak ≥ 5 Kartu', x: 16, y: 120, size: 13, color: C['text/ink'] });
makeText({ parent: comCfg, text: 'Aktif · Headset OK', x: 150, y: 120, w: 184, size: 12, weight: 'SemiBold', color: C['status/success-text'], align: 'right' });

const s10Stop = addButton(S.s10, '10 Mode Motor (Shadowing)', { label: 'Hentikan Mode Motor', x: 20, y: 742, w: 350, h: 50, variant: 'destructive' });
links.push({ from: s10Stop, to: S.s01 });

// ---------------------------------------------------------------------------
// SCREEN 11: TELUSURI — BAB KOTOBA (Bulk Hafal + Multi-Select + Batch AI v0.9.1)
// ---------------------------------------------------------------------------
addAppBar(S.s11, '11 Telusuri — Bab Kotoba', {
  kicker: '探索 · KOLEKSI KARTU',
  title: 'Telusuri',
  rightBadge: '16 kartu',
});

const backLessonsPill = makeFrame({
  parent: S.s11,
  x: 20,
  y: 110,
  w: 156,
  h: 44,
  name: 'Lesson/BackAll',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 999,
});
trackTouchTarget('11 Telusuri — Bab Kotoba', 'BackAllLessons', 20, 110, 156, 44);
makeText({ parent: backLessonsPill, text: '← Semua Pelajaran', x: 0, y: 13, w: 156, size: 12, weight: 'SemiBold', color: C['accent/text'], align: 'center' });
links.push({ from: backLessonsPill, to: S.s05 });

const lessonHdr = makeFrame({
  parent: S.s11,
  x: 20,
  y: 164,
  w: 350,
  h: 248,
  name: 'Lesson/HeaderCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 16,
});
const lesNum = makeFrame({ parent: lessonHdr, x: 16, y: 16, w: 38, h: 38, fill: C['bg/surface-alt'], radius: 10 });
makeText({ parent: lesNum, text: '05', x: 0, y: 10, w: 38, size: 14, weight: 'Bold', color: C['accent/text'], align: 'center' });
makeText({ parent: lessonHdr, text: 'PELAJARAN 05', x: 64, y: 14, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: lessonHdr, text: 'Salam & Kalimat Wajib', x: 64, y: 30, w: 196, size: 15, weight: 'Bold', color: C['text/ink'] });
const lesStat = makeFrame({ parent: lessonHdr, x: 262, y: 18, w: 72, h: 24, fill: C['bg/surface-alt'], radius: 999 });
makeText({ parent: lesStat, text: '4/16 hafal', x: 0, y: 5, w: 72, size: 10, weight: 'SemiBold', color: C['text/muted'], align: 'center' });
makeRect({ parent: lessonHdr, x: 16, y: 66, w: 318, h: 6, radius: 999, fill: C['bg/surface-alt'] });
makeRect({ parent: lessonHdr, x: 16, y: 66, w: 80, h: 6, radius: 999, fill: C['accent/indicator'] });

const lesTrainBtn = addButton(lessonHdr, null, { label: 'Latih Bab Ini', x: 16, y: 82, w: 318, h: 48, variant: 'primary' });
trackTouchTarget('11 Telusuri — Bab Kotoba', 'TrainLesson', 36, 246, 318, 48);
links.push({ from: lesTrainBtn, to: S.s02 });

addButton(lessonHdr, null, { label: '✓ Tandai Semua Hafal', x: 16, y: 140, w: 176, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget('11 Telusuri — Bab Kotoba', 'BulkMarkAll', 36, 304, 176, 44);
addButton(lessonHdr, null, { label: 'Pilih Beberapa', x: 200, y: 140, w: 134, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget('11 Telusuri — Bab Kotoba', 'MultiSelectBtn', 220, 304, 134, 44);
addButton(lessonHdr, null, { label: '✨ Buat Mnemonik AI Se-Bab', x: 16, y: 192, w: 318, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget('11 Telusuri — Bab Kotoba', 'BatchAIMnemonic', 36, 356, 318, 44);

const lesRows = [
  ['ありがとうございます', 'arigatou gozaimasu', 'Terima kasih (sopan)', 4, 'Dikuasai'],
  ['だいじょうぶです', 'daijoubu desu', 'Tidak apa-apa / Tidak masalah', 1, 'Belajar'],
  ['すみません', 'sumimasen', 'Permisi / Maaf', 0, 'Baru'],
];
lesRows.forEach(([term, read, mean, stg, stgLbl], i) => {
  const ry = 424 + i * 96;
  const row = makeFrame({
    parent: S.s11,
    x: 20,
    y: ry,
    w: 350,
    h: 84,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
  });
  trackTouchTarget('11 Telusuri — Bab Kotoba', `Row_${i + 1}`, 20, ry, 350, 84);
  makeText({ parent: row, text: term, x: 14, y: 12, w: 260, size: 16, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: row, text: `${read} · ${mean}`, x: 14, y: 38, w: 290, size: 12, color: C['text/muted'] });
  addStageDots(row, 14, 60, stg, stgLbl);
  makeIcon({ parent: row, iconName: 'Icon/ChevronRight', x: 320, y: 33, size: 18, color: C['text/muted'] });
  links.push({ from: row, to: S.s06 });
});

const s11Nav = addBottomNav(S.s11, '11 Telusuri — Bab Kotoba', 'browse');
links.push({ from: s11Nav.home, to: S.s01 }, { from: s11Nav.settings, to: S.s07 });

// ---------------------------------------------------------------------------
// SCREEN 12: TELUSURI — PARTIKEL N5 (matches BrowseFilter::Particles v0.9.0)
// ---------------------------------------------------------------------------
addAppBar(S.s12, '12 Telusuri — Partikel N5', {
  kicker: '探索 · KOLEKSI KARTU',
  title: 'Telusuri',
  rightBadge: '36 soal',
});

const pHero = makeFrame({
  parent: S.s12,
  x: 20,
  y: 112,
  w: 350,
  h: 170,
  name: 'Particles/HeroCard',
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: pHero, text: 'LATIHAN KALIMAT RUMPANG', x: 16, y: 14, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: pHero, text: '36 Soal Partikel N5 Bebas Ambigu', x: 16, y: 32, w: 318, size: 16, weight: 'Bold', color: C['text/ink'] });
const pDrillBtn = addButton(pHero, null, { label: 'Latih Partikel N5 (36 soal)', x: 16, y: 62, w: 318, h: 46, variant: 'primary', fontSize: 13 });
trackTouchTarget('12 Telusuri — Partikel N5', 'StartParticleDrill', 36, 174, 318, 46);
links.push({ from: pDrillBtn, to: S.s02 });
addButton(pHero, null, { label: '✨ Buat Soal Partikel AI', x: 16, y: 114, w: 318, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget('12 Telusuri — Partikel N5', 'AIParticleGen', 36, 226, 318, 44);

makeText({ parent: S.s12, text: 'PANDUAN 12 PARTIKEL INTI N5', x: 20, y: 296, size: 11, weight: 'SemiBold', color: C['text/muted'] });

const particlesList = [
  ['は', 'Partikel は (wa)', 'Penanda topik kalimat', '私は学生です。', 'Saya adalah pelajar.'],
  ['が', 'Partikel が (ga)', 'Subjek, keberadaan, suka/bisa', '猫がいます。音楽が好きです。', 'Ada kucing. Saya suka musik.'],
  ['を', 'Partikel を (o)', 'Objek langsung kata kerja transitif', '毎朝コーヒーを飲みます。', 'Setiap pagi minum kopi.'],
];
particlesList.forEach(([badge, title, desc, exJp, exId], i) => {
  const py = 318 + i * 138;
  const pCard = makeFrame({
    parent: S.s12,
    x: 20,
    y: py,
    w: 350,
    h: 126,
    fill: C['bg/surface'],
    stroke: C['border/subtle'],
    radius: 12,
  });
  const pTag = makeFrame({ parent: pCard, x: 14, y: 14, w: 34, h: 34, fill: C['bg/surface-alt'], radius: 8 });
  makeText({ parent: pTag, text: badge, x: 0, y: 6, w: 34, size: 16, weight: 'Bold', family: FONT_JP, color: C['accent/text'], align: 'center' });
  makeText({ parent: pCard, text: title, x: 58, y: 12, w: 230, size: 14, weight: 'Bold', family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: pCard, text: desc, x: 58, y: 31, w: 230, size: 11, color: C['text/muted'] });
  makeIcon({ parent: pCard, iconName: 'Icon/Volume', x: 314, y: 18, size: 18, color: C['accent/text'] });
  const exBox = makeFrame({ parent: pCard, x: 14, y: 58, w: 322, h: 32, fill: C['bg/canvas'], radius: 8 });
  makeText({ parent: exBox, text: exJp, x: 10, y: 7, w: 302, size: 13, family: FONT_JP, color: C['text/ink'] });
  makeText({ parent: pCard, text: exId, x: 14, y: 98, w: 322, size: 11, color: C['text/muted'] });
});

const s12Nav = addBottomNav(S.s12, '12 Telusuri — Partikel N5', 'browse');
links.push({ from: s12Nav.home, to: S.s01 }, { from: s12Nav.settings, to: S.s07 });

// ---------------------------------------------------------------------------
// SCREEN 13: DETAIL KANJI (Komponen Bersuara + Jembatan Keledai 2-Baris v0.9.1)
// ---------------------------------------------------------------------------
const s13Back = addAppBar(S.s13, '13 Detail Kanji', {
  title: 'Detail Kartu',
  leftIcon: 'Icon/ArrowLeft',
  rightBadge: 'N5 · #18',
});
links.push({ from: s13Back, to: S.s05 });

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
makeText({ parent: kNav, text: '18 / 108', x: 115, y: 14, w: 120, size: 12, weight: 'Bold', color: C['text/muted'], align: 'center' });
trackTouchTarget('13 Detail Kanji', 'NextKanji', 240, 110, 108, 44);
const kNextBtn = makeFrame({ parent: kNav, x: 240, y: 5, w: 102, h: 34, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 8 });
makeText({ parent: kNextBtn, text: 'Berikutnya ›', x: 0, y: 9, w: 102, size: 11, weight: 'Bold', color: C['accent/text'], align: 'center' });

// Hero Kanji
const kHero = makeFrame({
  parent: S.s13,
  x: 20,
  y: 162,
  w: 350,
  h: 138,
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: kHero, text: '休', x: 0, y: 10, w: 350, size: 48, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: kHero, text: 'きゅう · やす.む · istirahat, libur', x: 0, y: 66, w: 350, size: 13, family: FONT_JP, color: C['text/muted'], align: 'center' });
addSpeakPill(kHero, null, { x: 123, y: 92, w: 104, h: 36, label: 'Dengar' });

// Voiced Kanji Components Card
const kComp = makeFrame({
  parent: S.s13,
  x: 20,
  y: 310,
  w: 350,
  h: 88,
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: kComp, text: 'KOMPONEN KANJI (KETUK UNTUK BUNYI)', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
const kc1 = makeFrame({ parent: kComp, x: 16, y: 34, w: 154, h: 42, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 10 });
makeText({ parent: kc1, text: '亻 にんべん · orang', x: 10, y: 12, w: 114, size: 11, weight: 'SemiBold', family: FONT_JP, color: C['text/ink'] });
makeIcon({ parent: kc1, iconName: 'Icon/Volume', x: 129, y: 13, size: 15, color: C['accent/text'] });
const kc2 = makeFrame({ parent: kComp, x: 180, y: 34, w: 154, h: 42, fill: C['bg/canvas'], stroke: C['border/subtle'], radius: 10 });
makeText({ parent: kc2, text: '木 き · pohon', x: 10, y: 12, w: 114, size: 11, weight: 'SemiBold', family: FONT_JP, color: C['text/ink'] });
makeIcon({ parent: kc2, iconName: 'Icon/Volume', x: 129, y: 13, size: 15, color: C['accent/text'] });

// 2-Row WaniKani-Indo Mnemonic Card
const kMnem = makeFrame({
  parent: S.s13,
  x: 20,
  y: 408,
  w: 350,
  h: 168,
  fill: C['bg/surface'],
  stroke: C['accent/indicator'],
  radius: 14,
});
makeText({ parent: kMnem, text: 'JEMBATAN KELEDAI (CARA HAFAL)', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['accent/text'] });
makeText({ parent: kMnem, text: '👁️ VISUAL ARTI', x: 16, y: 34, size: 10, weight: 'Bold', color: C['text/muted'] });
makeText({ parent: kMnem, text: 'Orang (亻) bersandar di bawah pohon (木) rindang untuk beristirahat.', x: 16, y: 50, w: 318, size: 12, lineHeight: 17, color: C['text/ink'] });
makeRect({ parent: kMnem, x: 16, y: 94, w: 318, h: 1, fill: C['border/subtle'] });
makeText({ parent: kMnem, text: '🔊 JEMBATAN BACAAN', x: 16, y: 104, size: 10, weight: 'Bold', color: C['text/muted'] });
makeText({ parent: kMnem, text: 'KYUU (きゅう): istirahat bikin antrean ("kyuu") kerja berhenti sejenak.', x: 16, y: 120, w: 318, size: 12, lineHeight: 17, color: C['text/ink'] });

// Related Kotoba
const kRel = makeFrame({
  parent: S.s13,
  x: 20,
  y: 586,
  w: 350,
  h: 88,
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: kRel, text: 'KATA TERKAIT', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
makeText({ parent: kRel, text: '休み · やすみ (libur, istirahat)', x: 16, y: 34, w: 318, size: 13, family: FONT_JP, color: C['text/ink'] });
makeText({ parent: kRel, text: '休日 · きゅうじつ (hari libur)', x: 16, y: 56, w: 318, size: 13, family: FONT_JP, color: C['text/ink'] });

addButton(S.s13, '13 Detail Kanji', { label: 'Tandai Sudah Hafal', x: 20, y: 742, w: 164, h: 50, variant: 'secondary', fontSize: 13 });
const s13Next = addButton(S.s13, '13 Detail Kanji', { label: '✓ Hafal & Lanjut ›', x: 194, y: 742, w: 176, h: 50, variant: 'primary', fontSize: 13 });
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
  h: 72,
  fill: C['status/error-bg'],
  stroke: C['status/error'],
  radius: 12,
});
makeIcon({ parent: kErrBanner, iconName: 'Icon/XCircle', x: 14, y: 25, size: 22, color: C['status/error'] });
makeText({ parent: kErrBanner, text: 'Salah · Jawaban: menunggu', x: 46, y: 13, w: 242, size: 14, weight: 'Bold', color: C['status/error-text'] });
makeText({ parent: kErrBanner, text: 'Pilihanmu: membawa', x: 46, y: 36, w: 242, size: 12, color: C['status/error-text'] });
const kErrSpk = makeFrame({ parent: kErrBanner, x: 296, y: 16, w: 40, h: 40, fill: C['bg/surface'], stroke: C['border/subtle'], radius: 10 });
makeIcon({ parent: kErrSpk, iconName: 'Icon/Volume', x: 11, y: 11, size: 18, color: C['accent/text'] });

// 2-Column Kanji Confuser Card
const confCard = makeFrame({
  parent: S.s14,
  x: 20,
  y: 212,
  w: 350,
  h: 186,
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: confCard, text: 'KANJI TERTUKAR · BANDINGKAN', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['status/error-text'] });
const cfLeft = makeFrame({ parent: confCard, x: 16, y: 36, w: 152, h: 78, fill: C['status/success-bg'], stroke: C['status/success'], radius: 10 });
makeText({ parent: cfLeft, text: '待', x: 0, y: 8, w: 152, size: 30, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: cfLeft, text: 'menunggu · ま.つ', x: 0, y: 48, w: 152, size: 11, color: C['status/success-text'], align: 'center' });
const cfRight = makeFrame({ parent: confCard, x: 182, y: 36, w: 152, h: 78, fill: C['status/error-bg'], stroke: C['status/error'], radius: 10 });
makeText({ parent: cfRight, text: '持', x: 0, y: 8, w: 152, size: 30, weight: 'Bold', family: FONT_JP, color: C['text/ink'], align: 'center' });
makeText({ parent: cfRight, text: 'membawa · も.つ', x: 0, y: 48, w: 152, size: 11, color: C['status/error-text'], align: 'center' });
addButton(confCard, null, { label: '✨ Trik Bedakan (AI)', x: 16, y: 126, w: 318, h: 44, variant: 'secondary', fontSize: 12 });
trackTouchTarget('14 Drill Kanji — Umpan Balik', 'AIConfuserTip', 36, 338, 318, 44);

// CONTOH KOTOBA tap-to-speak
const exKotoba = makeFrame({
  parent: S.s14,
  x: 20,
  y: 410,
  w: 350,
  h: 150,
  fill: C['bg/surface'],
  stroke: C['border/subtle'],
  radius: 14,
});
makeText({ parent: exKotoba, text: 'CONTOH KOTOBA (KETUK UNTUK BUNYI)', x: 16, y: 12, size: 10, weight: 'SemiBold', color: C['text/muted'] });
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
