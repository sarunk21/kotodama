#!/usr/bin/env node
/**
 * Generates Kotodama Android launcher icons (Q-06: あ white #FFFFFF on Indigo Ink #2B57B8)
 * using FigCraft CLI 0.18.1 across mdpi..xxxhdpi densities.
 */
'use strict';

const fs = require('fs');
const os = require('os');
const path = require('path');
const { execFileSync } = require('child_process');

const FC = 'C:\\Program Files\\ArtCraft\\FigCraft\\figcraft-cli.exe';
const RES = path.resolve(__dirname, '..', 'android', 'app', 'src', 'main', 'res');
const TMP_SCRIPT = path.join(os.tmpdir(), 'kotodama-icons-script.json');
const TMP_FC = path.join(os.tmpdir(), 'kotodama-icons.figcraft');

// Adaptive foreground = 108dp canvas (safe zone 66% = 72dp centered)
// Full launcher = 48dp canvas
const steps = [
  { command: 'file.new', params: { name: 'Kotodama Icons' }, as: 'doc' },
  { command: 'page.rename', params: { id: 1, name: 'Icons' }, as: 'pg' },
  // 1. Adaptive Foreground (transparent 108x108 base, scaled by density)
  {
    command: 'frame.create',
    params: { x: 0, y: 0, width: 108, height: 108, name: 'ic_fg', props: { fill: 'none', clip: true }, select: false },
    as: 'fg',
  },
  {
    command: 'text.create',
    params: {
      parent: { $ref: 'fg' },
      text: 'あ',
      x: 0,
      y: 18,
      width: 108,
      name: 'Glyph',
      props: { fontFamily: 'Yu Gothic UI', fontStyle: 'Bold', fontSize: 50, fill: '#FFFFFF', textAlign: 'center' },
      select: false,
    },
    as: 'fgTxt',
  },
  // 2. Legacy Square Icon (48x48 base)
  {
    command: 'frame.create',
    params: { x: 140, y: 0, width: 48, height: 48, name: 'ic_sq', props: { fill: '#2B57B8', cornerRadius: 10, clip: true }, select: false },
    as: 'sq',
  },
  {
    command: 'text.create',
    params: {
      parent: { $ref: 'sq' },
      text: 'あ',
      x: 0,
      y: 5,
      width: 48,
      name: 'GlyphSq',
      props: { fontFamily: 'Yu Gothic UI', fontStyle: 'Bold', fontSize: 26, fill: '#FFFFFF', textAlign: 'center' },
      select: false,
    },
    as: 'sqTxt',
  },
  // 3. Legacy Round Icon (48x48 base)
  {
    command: 'frame.create',
    params: { x: 220, y: 0, width: 48, height: 48, name: 'ic_rd', props: { fill: '#2B57B8', cornerRadius: 999, clip: true }, select: false },
    as: 'rd',
  },
  {
    command: 'text.create',
    params: {
      parent: { $ref: 'rd' },
      text: 'あ',
      x: 0,
      y: 5,
      width: 48,
      name: 'GlyphRd',
      props: { fontFamily: 'Yu Gothic UI', fontStyle: 'Bold', fontSize: 26, fill: '#FFFFFF', textAlign: 'center' },
      select: false,
    },
    as: 'rdTxt',
  },
  { command: 'file.saveAs', params: { path: TMP_FC }, as: 'save' },
];

fs.writeFileSync(TMP_SCRIPT, JSON.stringify(steps, null, 1), 'utf8');
execFileSync(FC, ['run', TMP_SCRIPT], { stdio: 'pipe' });

const densities = [
  ['mipmap-mdpi', 1],
  ['mipmap-hdpi', 1.5],
  ['mipmap-xhdpi', 2],
  ['mipmap-xxhdpi', 3],
  ['mipmap-xxxhdpi', 4],
];

const tmpOut = path.join(os.tmpdir(), 'kotodama-icons-out');
for (const [folder, scale] of densities) {
  fs.rmSync(tmpOut, { recursive: true, force: true });
  execFileSync(FC, ['export', TMP_FC, '--page', 'Icons', '-o', tmpOut, '--format', 'png', '--scale', String(scale)], { stdio: 'pipe' });
  const dstDir = path.join(RES, folder);
  fs.copyFileSync(path.join(tmpOut, 'ic_fg.png'), path.join(dstDir, 'ic_launcher_foreground.png'));
  fs.copyFileSync(path.join(tmpOut, 'ic_sq.png'), path.join(dstDir, 'ic_launcher.png'));
  fs.copyFileSync(path.join(tmpOut, 'ic_rd.png'), path.join(dstDir, 'ic_launcher_round.png'));
}

console.log('OK: Generated Kotodama Q-06 launcher icons across all 5 Android densities.');
