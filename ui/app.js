// OpenSynth — Liquid Glass & Spectral Light (Live Rust DSP Engine + AI Router)

const state = {
  catalog: {},
  factoryPresets: [],
  presetIndex: 1, // Massive Wavetable Growl
  preset: null,
  touch: { active: false, x: 0.45, y: 0.65, z: 0.72 },
  demoPoints: [
    { x: 0.24, y: 0.56, z: 0.68, col: '#67e8f9' },
    { x: 0.52, y: 0.36, z: 0.75, col: '#fcd34d' },
    { x: 0.79, y: 0.48, z: 0.72, col: '#c084fc' },
  ],
  dragCable: null,
  animTime: 0,
  audioCtx: null,
  filterMode: 'LP',
  osc1Unison: 2,
  osc2Unison: 1,
  fxEnabled: true,
  // Resolved primary node handles from active Rust preset
  nodes: {},
};

async function apiGet(path) {
  const res = await fetch(path);
  return res.json();
}

async function apiPost(path, body) {
  const res = await fetch(path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  return res.json();
}

function fmtVal(name, v) {
  if (name === 'cutoff_hz') return v >= 1000 ? `${(v / 1000).toFixed(1)}k` : `${Math.round(v)}Hz`;
  if (name.endsWith('_s')) return v < 1 ? `${Math.round(v * 1000)}ms` : `${v.toFixed(1)}s`;
  if (name === 'rate_hz') return `${v.toFixed(1)}Hz`;
  return Math.abs(v) >= 10 ? v.toFixed(1) : v.toFixed(2);
}

// Sculptural 3D Matte-Anodized Glass Rotary Knob (pixel-matched to ref_crop_osc1.png)
function knobSvg(norm, accent, size = 56, showRing = true) {
  const startDeg = 135;
  const sweepDeg = 270;
  const clamped = Math.max(0, Math.min(1, norm));
  const curDeg = startDeg + clamped * sweepDeg;
  const cx = 32, cy = 32, r = 23;
  const uid = `k${Math.random().toString(36).slice(2, 8)}`;

  const polar = (deg, rad) => {
    const a = (deg * Math.PI) / 180;
    return [cx + Math.cos(a) * rad, cy + Math.sin(a) * rad];
  };
  const arc = (d0, d1, rad) => {
    const [x0, y0] = polar(d0, rad);
    const [x1, y1] = polar(d1, rad);
    const lg = d1 - d0 > 180 ? 1 : 0;
    return `M ${x0.toFixed(2)} ${y0.toFixed(2)} A ${rad} ${rad} 0 ${lg} 1 ${x1.toFixed(2)} ${y1.toFixed(2)}`;
  };

  // Short machined notch indicator tick from edge inward (matches reference!)
  const [xOuter, yOuter] = polar(curDeg, r - 6.2);
  const [xInner, yInner] = polar(curDeg, r - 13.5);

  const activeArc = showRing && clamped > 0.01
    ? `
      <path d="${arc(startDeg, curDeg, r + 1.5)}" fill="none" stroke="${accent}" stroke-width="6.0" stroke-linecap="round" opacity="0.32" filter="url(#${uid}b)" />
      <path d="${arc(startDeg, curDeg, r + 1.5)}" fill="none" stroke="${accent}" stroke-width="2.9" stroke-linecap="round" />`
    : '';

  return `
    <svg class="knob-svg" width="${size}" height="${size}" viewBox="0 0 64 64">
      <defs>
        <filter id="${uid}b" x="-40%" y="-40%" width="180%" height="180%">
          <feGaussianBlur stdDeviation="3.4" />
        </filter>
        <filter id="${uid}sh" x="-30%" y="-30%" width="160%" height="160%">
          <feDropShadow dx="0" dy="4" stdDeviation="3.2" flood-color="#04070e" flood-opacity="0.78" />
        </filter>
        <radialGradient id="${uid}cap" cx="34%" cy="26%" r="74%">
          <stop offset="0%" stop-color="#60718d" />
          <stop offset="44%" stop-color="#3b4960" />
          <stop offset="82%" stop-color="#253044" />
          <stop offset="100%" stop-color="#1a2435" />
        </radialGradient>
        <linearGradient id="${uid}rim" x1="0%" y1="0%" x2="100%" y2="100%">
          <stop offset="0%" stop-color="rgba(235,245,255,0.48)" />
          <stop offset="50%" stop-color="rgba(165,190,225,0.14)" />
          <stop offset="100%" stop-color="rgba(10,16,28,0.62)" />
        </linearGradient>
      </defs>
      <!-- Recessed dark socket well -->
      <circle cx="${cx}" cy="${cy}" r="${r + 2.5}" fill="rgba(11,16,26,0.82)" stroke="rgba(185,212,245,0.14)" stroke-width="1" />
      <!-- Track groove -->
      <path d="${arc(startDeg, startDeg + sweepDeg, r + 1.5)}" fill="none" stroke="rgba(185,212,245,0.16)" stroke-width="2.7" stroke-linecap="round" />
      ${activeArc}
      <!-- Elevated 3D dome cap with cast shadow -->
      <g filter="url(#${uid}sh)">
        <circle cx="${cx}" cy="${cy}" r="${r - 4.0}" fill="url(#${uid}cap)" stroke="url(#${uid}rim)" stroke-width="1.4" />
        <circle cx="${cx}" cy="${cy}" r="${r - 7.4}" fill="none" stroke="rgba(255,255,255,0.07)" stroke-width="0.9" />
      </g>
      <!-- Short machined radial indicator notch (tinted with knob accent on glowing rings) -->
      <line x1="${xInner.toFixed(1)}" y1="${yInner.toFixed(1)}" x2="${xOuter.toFixed(1)}" y2="${yOuter.toFixed(1)}" stroke="${showRing ? accent : '#dce8f6'}" stroke-width="2.4" stroke-linecap="round" style="filter:drop-shadow(0 0 4px ${accent})" />
    </svg>`;
}

function makeKnob(mod, paramId, label, accent, size = 56, showRing = true, showVal = false) {
  const wrap = document.createElement('div');
  wrap.className = 'knob-unit';
  if (!mod) {
    wrap.innerHTML = `<div class="knob-wrap">${knobSvg(0.45, accent, size, showRing)}</div><span class="knob-label">${label}</span>`;
    return wrap;
  }
  const cat = state.catalog[mod.kind];
  const pdesc = cat?.params?.find((p) => p.id === paramId) || { id: paramId, name: label, min: 0, max: 1, default: 0.5 };
  let pObj = mod.params.find((p) => p.id === paramId);
  if (!pObj) {
    pObj = { id: paramId, value: pdesc.default };
    mod.params.push(pObj);
  }
  const isLog = pdesc.name === 'cutoff_hz' && pdesc.min > 0;
  const valToNorm = (v) =>
    isLog
      ? (Math.log(Math.max(pdesc.min, v)) - Math.log(pdesc.min)) / (Math.log(pdesc.max) - Math.log(pdesc.min))
      : (v - pdesc.min) / Math.max(1e-6, pdesc.max - pdesc.min);
  const normToVal = (n) =>
    isLog
      ? Math.exp(Math.log(pdesc.min) + n * (Math.log(pdesc.max) - Math.log(pdesc.min)))
      : pdesc.min + n * (pdesc.max - pdesc.min);

  const norm = Math.max(0, Math.min(1, valToNorm(pObj.value)));
  wrap.innerHTML = `
    <div class="knob-wrap" title="${label}: ${fmtVal(pdesc.name, pObj.value)}">${knobSvg(norm, accent, size, showRing)}</div>
    <span class="knob-label">${label}</span>
    ${showVal ? `<span class="knob-val">${fmtVal(pdesc.name, pObj.value)}</span>` : ''}
  `;

  const kw = wrap.querySelector('.knob-wrap');
  const valEl = wrap.querySelector('.knob-val');

  const applyVal = (nextVal) => {
    const clamped = Math.max(pdesc.min, Math.min(pdesc.max, nextVal));
    const n1 = Math.max(0, Math.min(1, valToNorm(clamped)));
    pObj.value = clamped;
    kw.innerHTML = knobSvg(n1, accent, size, showRing);
    kw.title = `${label}: ${fmtVal(pdesc.name, clamped)}`;
    if (valEl) valEl.textContent = fmtVal(pdesc.name, clamped);
    apiPost('/api/v1/command', { cmd: 'SetParam', node_id: mod.id, param_id: paramId, value: clamped });
  };

  kw.addEventListener('dblclick', () => applyVal(pdesc.default));
  kw.addEventListener('pointerdown', (ev) => {
    ev.preventDefault();
    const startY = ev.clientY;
    const startNorm = valToNorm(pObj.value);
    const onMove = (mEv) => {
      const dy = startY - mEv.clientY;
      applyVal(normToVal(Math.max(0, Math.min(1, startNorm + dy * 0.006))));
    };
    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  });
  return wrap;
}

function makeJack(id, label, ringColor, nodeId, portId, dir) {
  const slot = document.createElement('div');
  slot.className = 'cv-slot';
  slot.innerHTML = `
    <button class="jack-socket" data-jack="${id}" data-node="${nodeId ?? ''}" data-port="${portId ?? ''}" data-dir="${dir}" style="--jack-ring:${ringColor}" title="${label} — drag to patch"></button>
    <span class="cv-tag">${label}</span>
  `;
  const btn = slot.querySelector('.jack-socket');
  btn.addEventListener('pointerdown', (ev) => {
    if (ev.button !== 0) return;
    ev.preventDefault();
    const vp = document.getElementById('rack-viewport');
    const vpRect = vp.getBoundingClientRect();
    const r0 = btn.getBoundingClientRect();
    state.dragCable = {
      fromId: id,
      fromNode: Number(btn.dataset.node),
      fromPort: Number(btn.dataset.port),
      color: ringColor,
      x0: r0.left + r0.width / 2 - vpRect.left,
      y0: r0.top + r0.height / 2 - vpRect.top,
      x1: ev.clientX - vpRect.left,
      y1: ev.clientY - vpRect.top,
    };
    const onMove = (mEv) => {
      const rect = vp.getBoundingClientRect();
      state.dragCable.x1 = mEv.clientX - rect.left;
      state.dragCable.y1 = mEv.clientY - rect.top;
      renderCables();
    };
    const onUp = async (uEv) => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      const target = document.elementFromPoint(uEv.clientX, uEv.clientY)?.closest('.jack-socket');
      const dc = state.dragCable;
      state.dragCable = null;
      if (target && target !== btn && target.dataset.node && dc.fromNode && Number(target.dataset.node) !== dc.fromNode) {
        await apiPost('/api/v1/command', {
          cmd: 'ConnectCable',
          from_node: dc.fromNode,
          from_port: dc.fromPort,
          to_node: Number(target.dataset.node),
          to_port: Number(target.dataset.port),
          attenuverter: 0.75,
        });
      }
      renderCables();
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  });
  return slot;
}

function resolvePrimaryNodes() {
  const mods = state.preset?.modules || [];
  const oscKinds = ['WavetableOsc', 'AnalogOsc', 'SupersawOsc', 'FmOsc'];
  const oscs = mods.filter((m) => oscKinds.includes(m.kind));
  const flts = mods.filter((m) => m.kind === 'MoogLadderFilter' || m.kind === 'SvfFilter');
  const envs = mods.filter((m) => m.kind === 'AdsrEnv');
  const lfos = mods.filter((m) => m.kind === 'Lfo');
  const fxs = mods.filter((m) => ['OverdriveWavefolder', 'BbdChorus', 'StereoDelay'].includes(m.kind));
  const out = mods.find((m) => m.kind === 'OutputSink');

  state.nodes = {
    osc1: oscs[0] || null,
    osc2: oscs[1] || oscs[0] || null,
    filter: flts[0] || null,
    filter2: flts[1] || null,
    adsr: envs[0] || null,
    lfo: lfos[0] || null,
    fx: fxs[0] || null,
    out: out || null,
  };
}

function renderBentoRack() {
  resolvePrimaryNodes();
  const { osc1, osc2, filter, adsr, lfo, fx, out } = state.nodes;

  // --- CARD 1: OSCILLATOR 1 (Component #1: Pixel-Matched to ref_crop_osc1.png) ---
  const cOsc1 = document.getElementById('card-osc1');
  cOsc1.innerHTML = `
    <div class="mod-head">
      <span class="mod-title">OSCILLATOR 1</span>
      <span class="mod-head-tools">
        <button class="head-plus-btn" title="Add Modulation">+</button>
        <span class="head-kebab">&#8942;</span>
      </span>
    </div>
    <div class="mod-body-split"></div>
  `;
  const o1Split = cOsc1.querySelector('.mod-body-split');
  const o1Layout = document.createElement('div');
  o1Layout.className = 'osc-layout';
  const o1Knobs = document.createElement('div');
  o1Knobs.className = 'osc-knobs-2x2';
  // Top-left: Large glowing cyan MORPH knob
  o1Knobs.appendChild(makeKnob(osc1, 0, 'MORPH', '#5ce1ff', 64, true, false));
  // Top-right: Square recessed glass WAVE selector button with glowing cyan sine icon
  const waveUnit = document.createElement('div');
  waveUnit.className = 'wave-btn-unit';
  waveUnit.innerHTML = `
    <button class="wave-square-btn" title="Cycle Waveform">
      <svg width="26" height="18" viewBox="0 0 26 18" fill="none">
        <path d="M 2 9 C 5.5 2, 9.5 2, 13 9 C 16.5 16, 20.5 16, 24 9" stroke="#5ce1ff" stroke-width="2" stroke-linecap="round" style="filter:drop-shadow(0 0 4px #5ce1ff)" />
      </svg>
    </button>
    <span class="knob-label">WAVE</span>
  `;
  o1Knobs.appendChild(waveUnit);
  // Bottom-left: Subtle DETUNE knob (no bright ring, matching ref)
  o1Knobs.appendChild(makeKnob(osc1, 2, 'DETUNE', '#94a3b8', 52, false, false));
  // Bottom-right: Violet/magenta ringed OCTAVE knob (matching ref!)
  o1Knobs.appendChild(makeKnob(osc1, 1, 'OCTAVE', '#c084fc', 52, true, false));
  o1Layout.appendChild(o1Knobs);

  const o1Stack = document.createElement('div');
  o1Stack.className = 'osc-right-stack';
  o1Stack.innerHTML = `
    <div class="mini-scope-well osc-scope"><canvas id="canvas-osc1" width="260" height="110"></canvas></div>
    <div class="voice-pills">
      ${[1, 2, 3, 4].map((n) => `
        <div class="pad-unit">
          <button class="led-pad ${n === state.osc1Unison ? 'active' : ''}" data-u1="${n}" aria-label="Voice ${n}"></button>
          <span class="pad-num">${n}</span>
        </div>`).join('')}
    </div>
  `;
  o1Stack.querySelectorAll('[data-u1]').forEach((b) =>
    b.addEventListener('click', () => {
      state.osc1Unison = Number(b.dataset.u1);
      o1Stack.querySelectorAll('[data-u1]').forEach((x) => x.classList.toggle('active', Number(x.dataset.u1) === state.osc1Unison));
    })
  );
  o1Layout.appendChild(o1Stack);
  o1Split.appendChild(o1Layout);

  const o1Rail = document.createElement('div');
  o1Rail.className = 'cv-rail';
  o1Rail.appendChild(makeJack('osc1-cv', 'CV', '#fcd34d', osc1?.id, 2, 'Input'));
  o1Rail.appendChild(makeJack('osc1-out', 'CV', '#67e8f9', osc1?.id, 0, 'Output'));
  o1Split.appendChild(o1Rail);

  // --- CARD 2: OSCILLATOR 2 (Synced to approved OSCILLATOR 1 standard, violet accent) ---
  const cOsc2 = document.getElementById('card-osc2');
  cOsc2.innerHTML = `
    <div class="mod-head">
      <span class="mod-title">OSCILLATOR 2</span>
      <span class="mod-head-tools">
        <button class="head-plus-btn" title="Add Modulation">+</button>
        <span class="head-kebab">&#8942;</span>
      </span>
    </div>
    <div class="mod-body-split"></div>
  `;
  const o2Split = cOsc2.querySelector('.mod-body-split');
  const o2Layout = document.createElement('div');
  o2Layout.className = 'osc-layout';
  const o2Knobs = document.createElement('div');
  o2Knobs.className = 'osc-knobs-2x2';
  o2Knobs.appendChild(makeKnob(osc2, 0, osc2?.kind === 'FmOsc' ? 'RATIO' : 'MORPH', '#5ce1ff', 64, true, false));
  const waveUnit2 = document.createElement('div');
  waveUnit2.className = 'wave-btn-unit';
  waveUnit2.innerHTML = `
    <button class="wave-square-btn" title="Cycle Waveform">
      <svg width="26" height="18" viewBox="0 0 26 18" fill="none">
        <path d="M 2 9 C 5.5 2, 9.5 2, 13 9 C 16.5 16, 20.5 16, 24 9" stroke="#c084fc" stroke-width="2" stroke-linecap="round" style="filter:drop-shadow(0 0 4px #c084fc)" />
      </svg>
    </button>
    <span class="knob-label">WAVE</span>
  `;
  o2Knobs.appendChild(waveUnit2);
  o2Knobs.appendChild(makeKnob(osc2, 1, osc2?.kind === 'FmOsc' ? 'DETUNE' : 'DETUNE', '#94a3b8', 52, false, false));
  o2Knobs.appendChild(makeKnob(osc2, 2, 'OCTAVE', '#c084fc', 52, false, false));
  o2Layout.appendChild(o2Knobs);

  const o2Stack = document.createElement('div');
  o2Stack.className = 'osc-right-stack';
  o2Stack.innerHTML = `
    <div class="mini-scope-well osc-scope"><canvas id="canvas-osc2" width="260" height="110"></canvas></div>
    <div class="voice-pills">
      ${[1, 2, 3, 4].map((n) => `
        <div class="pad-unit">
          <button class="led-pad ${n === state.osc2Unison ? 'active' : ''}" data-u2="${n}" aria-label="Voice ${n}"></button>
          <span class="pad-num">${n}</span>
        </div>`).join('')}
    </div>
  `;
  o2Stack.querySelectorAll('[data-u2]').forEach((b) =>
    b.addEventListener('click', () => {
      state.osc2Unison = Number(b.dataset.u2);
      o2Stack.querySelectorAll('[data-u2]').forEach((x) => x.classList.toggle('active', Number(x.dataset.u2) === state.osc2Unison));
    })
  );
  o2Layout.appendChild(o2Stack);
  o2Split.appendChild(o2Layout);

  const o2Rail = document.createElement('div');
  o2Rail.className = 'cv-rail';
  o2Rail.appendChild(makeJack('osc2-cv', 'CV', '#94a3b8', osc2?.id, 2, 'Input'));
  o2Rail.appendChild(makeJack('osc2-out', 'CV', '#67e8f9', osc2?.id, 0, 'Output'));
  o2Split.appendChild(o2Rail);

  // --- CARD 3: FILTER (Component #2: Pixel-Matched to ref_crop_filter.png) ---
  const cFlt = document.getElementById('card-filter');
  cFlt.innerHTML = `
    <div class="mod-head">
      <span class="mod-title">FILTER</span>
      <span class="mod-head-tools">
        <button class="head-plus-btn" title="Add Modulation">+</button>
        <span class="head-kebab">&#8942;</span>
      </span>
    </div>
    <div class="filter-grid"></div>
  `;
  const fGrid = cFlt.querySelector('.filter-grid');

  // Upper row: Left CV jacks | Large CUTOFF | Large RESONANCE | Right CV jacks
  const fUpper = document.createElement('div');
  fUpper.className = 'filter-upper';

  const leftPair = document.createElement('div');
  leftPair.className = 'filter-jack-pair';
  leftPair.appendChild(makeJack('flt-in-l', 'CV', '#fcd34d', filter?.id, 1, 'Input'));
  const fltIn2 = makeJack('flt-in-audio', '', '#67e8f9', filter?.id, 0, 'Input');
  fltIn2.querySelector('.cv-tag').remove();
  leftPair.appendChild(fltIn2);
  fUpper.appendChild(leftPair);

  fUpper.appendChild(makeKnob(filter, 0, 'CUTOFF', '#5ce1ff', 80, true, false));
  fUpper.appendChild(makeKnob(filter, 1, 'RESONANCE', '#d977f7', 80, true, false));

  const rightPair = document.createElement('div');
  rightPair.className = 'filter-jack-pair';
  rightPair.appendChild(makeJack('flt-cv-r', 'CV', '#94a3b8', filter?.id, 2, 'Input'));
  const fltMod2 = makeJack('flt-mod-r', '', '#e879f9', filter?.id, 1, 'Input');
  fltMod2.querySelector('.cv-tag').remove();
  rightPair.appendChild(fltMod2);
  fUpper.appendChild(rightPair);
  fGrid.appendChild(fUpper);

  // Lower row: DRIVE knob | 4 recessed curve-icon mode buttons (LP/HP/BP/COMB) | MIX/DRIVE knob
  const fLower = document.createElement('div');
  fLower.className = 'filter-lower';
  fLower.appendChild(makeKnob(filter, 2, 'DRIVE', '#d977f7', 52, true, false));

  const modeIcons = {
    LP: '<path d="M 4 5 L 15 5 Q 22 5 26 15" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round"/>',
    HP: '<path d="M 4 15 Q 8 5 15 5 L 26 5" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round"/>',
    BP: '<path d="M 3 15 Q 11 15 15 5 Q 19 15 27 15" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round"/>',
    COMB: '<path d="M 3 15 Q 6 4 9 15 Q 12 4 15 15 Q 18 4 21 15 Q 24 4 27 15" stroke="currentColor" stroke-width="1.8" fill="none" stroke-linecap="round"/>',
  };
  const fModes = document.createElement('div');
  fModes.className = 'filter-modes';
  ['LP', 'HP', 'BP', 'COMB'].forEach((m) => {
    const u = document.createElement('div');
    u.className = 'flt-mode-unit';
    const isAct = m === state.filterMode;
    u.innerHTML = `
      <button class="flt-mode-btn ${isAct ? 'active' : ''}" data-fmode="${m}" style="color:${isAct ? '#5ce1ff' : '#94a7c2'}">
        <svg width="30" height="18" viewBox="0 0 30 18">${modeIcons[m]}</svg>
      </button>
      <span class="flt-mode-lbl">${m}</span>
    `;
    u.querySelector('button').addEventListener('click', () => {
      state.filterMode = m;
      fModes.querySelectorAll('.flt-mode-btn').forEach((btn) => {
        const active = btn.dataset.fmode === m;
        btn.classList.toggle('active', active);
        btn.style.color = active ? '#5ce1ff' : '#94a7c2';
      });
    });
    fModes.appendChild(u);
  });
  fLower.appendChild(fModes);

  fLower.appendChild(makeKnob(state.nodes.filter2 || filter, 2, 'DRIVE', '#94a3b8', 52, false, false));
  fGrid.appendChild(fLower);

  // --- CARD 4: ADSR ENVELOPE ---
  const cAdsr = document.getElementById('card-adsr');
  cAdsr.innerHTML = `<div class="mod-head"><span class="mod-title">ADSR ENVELOPE</span><span class="mod-head-tools">+ &nbsp;&#8942;</span></div><div class="mod-body-split"></div>`;
  const aSplit = cAdsr.querySelector('.mod-body-split');
  const aControls = document.createElement('div');
  aControls.className = 'mod-controls';
  aControls.innerHTML = `<div class="mini-scope-well adsr-scope"><canvas id="canvas-adsr" width="320" height="80"></canvas></div>`;
  const aKnobs = document.createElement('div');
  aKnobs.className = 'adsr-knobs-row';
  aKnobs.appendChild(makeKnob(adsr, 0, 'ATTACK', '#fcd34d', 44));
  aKnobs.appendChild(makeKnob(adsr, 1, 'DECAY', '#67e8f9', 44));
  aKnobs.appendChild(makeKnob(adsr, 2, 'SUSTAIN', '#67e8f9', 44));
  aKnobs.appendChild(makeKnob(adsr, 3, 'RELEASE', '#c084fc', 44));
  aControls.appendChild(aKnobs);
  aSplit.appendChild(aControls);

  const aRail = document.createElement('div');
  aRail.className = 'cv-rail';
  aRail.appendChild(makeJack('adsr-env', 'CV', '#e879f9', adsr?.id, 5, 'Output'));
  aRail.appendChild(makeJack('adsr-gate', 'GATE', '#94a3b8', adsr?.id, 0, 'Input'));
  aSplit.appendChild(aRail);

  // --- CARD 5: LFO 1 & 2 ---
  const cLfo = document.getElementById('card-lfo');
  cLfo.innerHTML = `<div class="mod-head"><span class="mod-title">LFO 1 &amp; 2</span><span class="mod-head-tools">+ &nbsp;&#8942;</span></div><div class="mod-body-split"></div>`;
  const lSplit = cLfo.querySelector('.mod-body-split');
  const lRows = document.createElement('div');
  lRows.className = 'lfo-rows';

  const r1 = document.createElement('div');
  r1.className = 'lfo-row';
  r1.appendChild(makeKnob(lfo, 0, 'RATE', '#67e8f9', 44));
  r1.appendChild(makeKnob(lfo, 1, 'DEPTH', '#94a3b8', 44));
  r1.insertAdjacentHTML('beforeend', `<div class="mini-scope-well lfo-scope"><canvas id="canvas-lfo1" width="120" height="52"></canvas></div>`);

  const r2 = document.createElement('div');
  r2.className = 'lfo-row';
  r2.appendChild(makeKnob(lfo, 2, 'SHAPE', '#c084fc', 44));
  r2.appendChild(makeKnob(lfo, 1, 'PHASE', '#94a3b8', 44));
  r2.insertAdjacentHTML('beforeend', `<div class="mini-scope-well lfo-scope"><canvas id="canvas-lfo2" width="120" height="52"></canvas></div>`);

  lRows.appendChild(r1);
  lRows.appendChild(r2);

  const lRail = document.createElement('div');
  lRail.className = 'cv-rail';
  lRail.appendChild(makeJack('lfo1-out', 'LFO1', '#67e8f9', lfo?.id, 2, 'Output'));
  lRail.appendChild(makeJack('lfo2-out', 'LFO2', '#e879f9', lfo?.id, 2, 'Output'));
  lSplit.appendChild(lRail);
  lSplit.appendChild(lRows);

  // --- CARD 6: MOD MATRIX ---
  const cMod = document.getElementById('card-modmatrix');
  cMod.innerHTML = `
    <div class="mod-head"><span class="mod-title">MOD MATRIX</span><span class="mod-head-tools">+</span></div>
    <div class="mod-matrix-grid">
      <div class="mod-slider-row"><span class="mod-slot-id">M1</span><div class="mod-track" style="--slot-c1:#38bdf8;--slot-c2:#67e8f9"><div class="mod-fill" style="width:74%"></div></div></div>
      <div class="mod-slider-row"><span class="mod-slot-id">M2</span><div class="mod-track" style="--slot-c1:#c084fc;--slot-c2:#e879f9"><div class="mod-fill" style="width:62%"></div></div></div>
      <div class="mod-slider-row"><span class="mod-slot-id">M3</span><div class="mod-track" style="--slot-c1:#34d399;--slot-c2:#67e8f9"><div class="mod-fill" style="width:48%"></div></div></div>
      <div class="mod-slider-row"><span class="mod-slot-id">M4</span><div class="mod-track" style="--slot-c1:#fcd34d;--slot-c2:#e879f9"><div class="mod-fill" style="width:82%"></div></div></div>
    </div>
  `;
  cMod.querySelectorAll('.mod-track').forEach((trk) => {
    trk.addEventListener('pointerdown', (ev) => {
      const update = (e) => {
        const r = trk.getBoundingClientRect();
        const pct = Math.max(5, Math.min(100, ((e.clientX - r.left) / r.width) * 100));
        trk.querySelector('.mod-fill').style.width = `${pct.toFixed(0)}%`;
      };
      update(ev);
      const onUp = () => {
        window.removeEventListener('pointermove', update);
        window.removeEventListener('pointerup', onUp);
      };
      window.addEventListener('pointermove', update);
      window.addEventListener('pointerup', onUp);
    });
  });

  // --- CARD 7: EFFECTS ---
  const cFx = document.getElementById('card-effects');
  cFx.innerHTML = `<div class="mod-head"><span class="mod-title">EFFECTS</span><span class="mod-head-tools">&#9881;</span></div><div class="fx-row"></div>`;
  const fxRow = cFx.querySelector('.fx-row');
  fxRow.appendChild(makeKnob(fx, 0, 'DRIVE', '#c084fc', 42));
  fxRow.appendChild(makeKnob(fx, 1, 'FOLD', '#67e8f9', 42));
  fxRow.appendChild(makeKnob(out, 0, 'MASTER', '#fcd34d', 42));
  const tog = document.createElement('button');
  tog.className = `toggle-pill ${state.fxEnabled ? '' : 'off'}`;
  tog.title = 'Toggle Effects Bypass';
  tog.addEventListener('click', () => {
    state.fxEnabled = !state.fxEnabled;
    tog.classList.toggle('off', !state.fxEnabled);
  });
  fxRow.appendChild(tog);

  requestAnimationFrame(renderCables);
}

// Clean Gutter Fiber-Optic Patch Cables (matching ui_01_liquid_glass.jpg!)
function renderCables() {
  const vp = document.getElementById('rack-viewport');
  const group = document.getElementById('cables-group');
  if (!vp || !group) return;
  const vpRect = vp.getBoundingClientRect();
  group.innerHTML = '';

  const routes = [
    { from: 'osc1-cv', to: 'flt-in-l', color: '#fcd34d', glow: 'url(#glow-gold)', bend: -22 },
    { from: 'osc2-out', to: 'flt-in-audio', color: '#67e8f9', glow: 'url(#glow-cyan)', bend: 14 },
    { from: 'flt-mod-r', to: 'lfo2-out', color: '#e879f9', glow: 'url(#glow-magenta)', bend: 18 },
    { from: 'adsr-env', to: 'lfo2-out', color: '#c084fc', glow: 'url(#glow-magenta)', bend: -16 },
  ];

  for (const r of routes) {
    const a = vp.querySelector(`[data-jack="${r.from}"]`);
    const b = vp.querySelector(`[data-jack="${r.to}"]`);
    if (!a || !b) continue;
    const ra = a.getBoundingClientRect();
    const rb = b.getBoundingClientRect();
    const x0 = ra.left + ra.width / 2 - vpRect.left;
    const y0 = ra.top + ra.height / 2 - vpRect.top;
    const x1 = rb.left + rb.width / 2 - vpRect.left;
    const y1 = rb.top + rb.height / 2 - vpRect.top;
    const mx = (x0 + x1) * 0.5;
    const d = `M ${x0} ${y0} C ${mx + r.bend} ${y0 + 18}, ${mx - r.bend} ${y1 + 18}, ${x1} ${y1}`;

    const glow = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    glow.setAttribute('d', d);
    glow.setAttribute('class', 'cable-glow');
    glow.setAttribute('stroke', r.color);
    glow.setAttribute('filter', r.glow);
    group.appendChild(glow);

    const core = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    core.setAttribute('d', d);
    core.setAttribute('class', 'cable-core');
    core.setAttribute('stroke', r.color);
    group.appendChild(core);

    for (const [px, py] of [[x0, y0], [x1, y1]]) {
      const pin = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
      pin.setAttribute('cx', px);
      pin.setAttribute('cy', py);
      pin.setAttribute('r', '3.3');
      pin.setAttribute('fill', '#ffffff');
      pin.setAttribute('stroke', r.color);
      pin.setAttribute('stroke-width', '1.8');
      group.appendChild(pin);
    }
  }

  if (state.dragCable) {
    const dc = state.dragCable;
    const d = `M ${dc.x0} ${dc.y0} Q ${(dc.x0 + dc.x1) / 2} ${Math.max(dc.y0, dc.y1) + 42} ${dc.x1} ${dc.y1}`;
    const p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    p.setAttribute('d', d);
    p.setAttribute('class', 'cable-core');
    p.setAttribute('stroke', dc.color);
    p.setAttribute('stroke-dasharray', '6 4');
    group.appendChild(p);
  }
}

function buildKeyboard() {
  const container = document.getElementById('keys-container');
  container.innerHTML = '';
  const whiteCount = 15;
  for (let i = 0; i < whiteCount; i++) {
    const wk = document.createElement('div');
    wk.className = 'white-key';
    container.appendChild(wk);
  }
  const blackAfter = [0, 1, 3, 4, 5, 7, 8, 10, 11, 12];
  const keyW = 100 / whiteCount;
  for (const wi of blackAfter) {
    const bk = document.createElement('div');
    bk.className = 'black-key';
    bk.style.left = `${(wi + 1) * keyW - keyW * 0.31}%`;
    bk.style.width = `${keyW * 0.62}%`;
    container.appendChild(bk);
  }

  const stage = document.getElementById('keyboard-stage');
  const updateTouch = (ev, active) => {
    const rect = stage.getBoundingClientRect();
    const x = Math.max(0, Math.min(1, (ev.clientX - rect.left) / rect.width));
    const y = Math.max(0, Math.min(1, 1 - (ev.clientY - rect.top) / rect.height));
    const z = active ? Math.max(0.25, Math.min(1, 0.35 + y * 0.6)) : 0;
    state.touch = { active, x, y, z };
    document.getElementById('mpe-x').textContent = x.toFixed(2);
    document.getElementById('mpe-y').textContent = y.toFixed(2);
    document.getElementById('mpe-z').textContent = z.toFixed(2);
  };

  stage.addEventListener('pointerdown', (ev) => {
    updateTouch(ev, true);
    apiPost('/api/v1/command', {
      cmd: 'TriggerNote',
      note_id: 777,
      midi_note: 48 + state.touch.x * 24,
      velocity: state.touch.z,
      gate: true,
    });
  });
  stage.addEventListener('pointermove', (ev) => {
    if (!state.touch.active) return;
    updateTouch(ev, true);
    apiPost('/api/v1/command', {
      cmd: 'UpdateExpression',
      note_id: 777,
      pitch_bend_semitones: (state.touch.x - 0.5) * 12,
      slide_y: state.touch.y,
      pressure_z: state.touch.z,
    });
  });
  window.addEventListener('pointerup', () => {
    if (state.touch.active) {
      state.touch.active = false;
      apiPost('/api/v1/command', { cmd: 'TriggerNote', note_id: 777, midi_note: 48, velocity: 0, gate: false });
    }
  });
}

function drawVisualizers() {
  state.animTime += 0.028;

  // 1. HERO LEFT: Silky 22-Ribbon Iridescent 3D Spectral Wavetable Mesh (matches ui_01_liquid_glass.jpg!)
  const cWt = document.getElementById('canvas-wavetable');
  if (cWt) {
    const ctx = cWt.getContext('2d');
    const w = cWt.width, h = cWt.height;
    ctx.clearRect(0, 0, w, h);

    const ribbons = 22;
    for (let r = 0; r < ribbons; r++) {
      const f = r / (ribbons - 1);
      const yCenter = h * 0.50 + (f - 0.5) * 58;
      ctx.beginPath();
      for (let i = 0; i <= 150; i++) {
        const t = i / 150;
        const env = Math.pow(Math.sin(t * Math.PI), 1.25);
        const x = 34 + t * (w - 68);
        const waveA = Math.sin(t * Math.PI * 5.2 + state.animTime * 0.8 + f * 2.6) * 34;
        const waveB = Math.sin(t * Math.PI * 3.1 - state.animTime * 0.55 - f * 3.4) * 22;
        const waveC = Math.cos(t * Math.PI * 8.0 + f * 1.9 + state.animTime * 0.9) * 8;
        const y = yCenter - env * (waveA + waveB + waveC) * (0.62 + 0.38 * Math.sin(f * Math.PI));
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
      const grad = ctx.createLinearGradient(34, 0, w - 34, 0);
      const a = 0.22 + 0.55 * Math.sin(f * Math.PI);
      grad.addColorStop(0.0, `rgba(103, 232, 249, ${a})`);
      grad.addColorStop(0.32, `rgba(125, 211, 252, ${a})`);
      grad.addColorStop(0.55, `rgba(252, 211, 77, ${a * 0.92})`);
      grad.addColorStop(0.76, `rgba(192, 132, 252, ${a})`);
      grad.addColorStop(1.0, `rgba(232, 121, 249, ${a})`);
      ctx.strokeStyle = grad;
      ctx.lineWidth = r === 10 || r === 11 ? 1.85 : 1.05;
      ctx.stroke();
    }
  }

  // 2. HERO RIGHT: Parametric EQ / Filter Response Analyzer with Crisp Grid & 3 Luminous Nodes
  const cEq = document.getElementById('canvas-filter');
  if (cEq) {
    const ctx = cEq.getContext('2d');
    const w = cEq.width, h = cEq.height;
    ctx.clearRect(0, 0, w, h);

    const padL = 26, padR = 46, padT = 18, padB = 28;
    const gw = w - padL - padR, gh = h - padT - padB;

    // Crisp Studio EQ Grid
    ctx.strokeStyle = 'rgba(185, 212, 245, 0.08)';
    ctx.lineWidth = 1;
    const dbLabels = ['3dB', '2dB', '1dB', '0dB', '-1dB', '-2dB', '-3dB'];
    ctx.font = '10px "JetBrains Mono", monospace';
    ctx.fillStyle = 'rgba(139, 157, 182, 0.68)';
    dbLabels.forEach((lbl, idx) => {
      const y = padT + (idx / (dbLabels.length - 1)) * gh;
      ctx.beginPath(); ctx.moveTo(padL, y); ctx.lineTo(w - padR, y); ctx.stroke();
      ctx.fillText(lbl, w - padR + 8, y + 3);
    });

    const freqLabels = ['20Hz', '100Hz', '200Hz', '500Hz', '1kHz', '2kHz', '5kHz', '10kHz', '20kHz'];
    freqLabels.forEach((lbl, idx) => {
      const x = padL + (idx / (freqLabels.length - 1)) * gw;
      ctx.beginPath(); ctx.moveTo(x, padT); ctx.lineTo(x, h - padB); ctx.stroke();
      ctx.fillText(lbl, x - 12, h - 10);
    });

    // Live filter parameters modulate the EQ curve peaks
    const flt = state.nodes.filter;
    const cut = flt?.params?.find((p) => p.id === 0)?.value ?? 1100;
    const res = flt?.params?.find((p) => p.id === 1)?.value ?? 0.65;
    const cutNorm = Math.max(0.18, Math.min(0.84, (Math.log(Math.max(40, cut)) - Math.log(20)) / (Math.log(20000) - Math.log(20))));

    const p1 = { x: 0.25, amp: 0.34 + res * 0.16, col: '#fcd34d' };
    const p2 = { x: Math.min(0.66, cutNorm * 0.92), amp: -0.22, col: '#c084fc' };
    const p3 = { x: Math.max(0.70, cutNorm), amp: 0.24 + res * 0.12, col: '#67e8f9' };

    const evalCurve = (t) => {
      const b1 = p1.amp * Math.exp(-(((t - p1.x) / 0.11) ** 2));
      const b2 = p2.amp * Math.exp(-(((t - p2.x) / 0.12) ** 2));
      const b3 = p3.amp * Math.exp(-(((t - p3.x) / 0.10) ** 2));
      const roll = t > 0.85 ? -((t - 0.85) / 0.15) * 0.32 : 0;
      const base = 0.52 - (b1 + b2 + b3 + roll);
      return padT + Math.max(0.08, Math.min(0.92, base)) * gh;
    };

    ctx.beginPath();
    for (let i = 0; i <= 140; i++) {
      const t = i / 140;
      const x = padL + t * gw;
      const y = evalCurve(t);
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    const eqStroke = ctx.createLinearGradient(padL, 0, w - padR, 0);
    eqStroke.addColorStop(0, '#67e8f9');
    eqStroke.addColorStop(0.28, '#fcd34d');
    eqStroke.addColorStop(0.62, '#c084fc');
    eqStroke.addColorStop(1, '#67e8f9');
    ctx.strokeStyle = eqStroke;
    ctx.lineWidth = 2.4;
    ctx.shadowColor = '#67e8f9';
    ctx.shadowBlur = 10;
    ctx.stroke();
    ctx.shadowBlur = 0;

    // Area fill under EQ curve
    ctx.lineTo(w - padR, h - padB);
    ctx.lineTo(padL, h - padB);
    ctx.closePath();
    const eqFill = ctx.createLinearGradient(0, padT, 0, h - padB);
    eqFill.addColorStop(0, 'rgba(103, 232, 249, 0.24)');
    eqFill.addColorStop(0.55, 'rgba(192, 132, 252, 0.10)');
    eqFill.addColorStop(1, 'rgba(13, 19, 31, 0.0)');
    ctx.fillStyle = eqFill;
    ctx.fill();

    // 3 Luminous Control Handle Dots
    for (const pt of [p1, p2, p3]) {
      const px = padL + pt.x * gw;
      const py = evalCurve(pt.x);
      const rg = ctx.createRadialGradient(px, py, 1, px, py, 16);
      rg.addColorStop(0, pt.col);
      rg.addColorStop(1, 'rgba(0,0,0,0)');
      ctx.fillStyle = rg;
      ctx.beginPath(); ctx.arc(px, py, 16, 0, Math.PI * 2); ctx.fill();

      ctx.beginPath(); ctx.arc(px, py, 4.2, 0, Math.PI * 2);
      ctx.fillStyle = '#ffffff';
      ctx.fill();
      ctx.strokeStyle = pt.col;
      ctx.lineWidth = 2;
      ctx.stroke();
    }
  }

  // 3. Embedded Hardware OLED Mini-Scopes (jagged harmonic waveform + translucent center-axis fill!)
  const drawMiniWave = (id, color, freq, harmonic, jagged = false) => {
    const c = document.getElementById(id);
    if (!c) return;
    const ctx = c.getContext('2d');
    const w = c.width, h = c.height;
    ctx.clearRect(0, 0, w, h);

    // Subtle center 0V axis
    ctx.strokeStyle = 'rgba(185,212,245,0.09)';
    ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(8, h / 2); ctx.lineTo(w - 8, h / 2); ctx.stroke();

    const pts = [];
    for (let i = 0; i <= 96; i++) {
      const t = i / 96;
      const x = 10 + t * (w - 20);
      let v;
      if (jagged) {
        // Authentic wavetable harmonic saw-morph profile matching ref_crop_osc1.png
        const saw = t < 0.5 ? (t * 2) : ((t - 1) * 2);
        const ripple =
          Math.sin(t * Math.PI * 16 + state.animTime * 1.4) * 0.16 +
          Math.sin(t * Math.PI * 28 - state.animTime * 0.9) * 0.08;
        v = saw * 0.72 + ripple * (0.4 + 0.6 * Math.sin(t * Math.PI));
      } else {
        v = Math.sin(t * Math.PI * freq + state.animTime) * 0.58 +
            Math.sin(t * Math.PI * freq * harmonic - state.animTime * 1.3) * 0.24;
      }
      pts.push([x, h / 2 - v * (h * 0.40)]);
    }

    // Translucent gradient fill toward center axis (matches ref OLED glow!)
    ctx.beginPath();
    ctx.moveTo(pts[0][0], h / 2);
    pts.forEach(([x, y]) => ctx.lineTo(x, y));
    ctx.lineTo(pts[pts.length - 1][0], h / 2);
    ctx.closePath();
    const fillG = ctx.createLinearGradient(0, 0, 0, h);
    fillG.addColorStop(0, color + '3a');
    fillG.addColorStop(0.5, color + '08');
    fillG.addColorStop(1, color + '3a');
    ctx.fillStyle = fillG;
    ctx.fill();

    // Glowing trace
    ctx.beginPath();
    pts.forEach(([x, y], idx) => (idx === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y)));
    ctx.strokeStyle = color;
    ctx.lineWidth = 2.0;
    ctx.shadowColor = color;
    ctx.shadowBlur = 9;
    ctx.stroke();
    ctx.shadowBlur = 0;
  };
  drawMiniWave('canvas-osc1', '#67e8f9', 4, 2.5, true);
  drawMiniWave('canvas-osc2', '#c084fc', 5, 3, false);
  drawMiniWave('canvas-lfo1', '#67e8f9', 2, 1, false);
  drawMiniWave('canvas-lfo2', '#e879f9', 3, 2, false);

  // Embedded ADSR Curve
  const cEnv = document.getElementById('canvas-adsr');
  if (cEnv) {
    const ctx = cEnv.getContext('2d');
    const w = cEnv.width, h = cEnv.height;
    ctx.clearRect(0, 0, w, h);
    const adsr = state.nodes.adsr;
    const a = adsr?.params?.find((p) => p.id === 0)?.value ?? 0.04;
    const d = adsr?.params?.find((p) => p.id === 1)?.value ?? 0.28;
    const s = adsr?.params?.find((p) => p.id === 2)?.value ?? 0.72;
    const r = adsr?.params?.find((p) => p.id === 3)?.value ?? 0.30;

    const pad = 16, top = 14, bot = h - 12, uw = w - 2 * pad, uh = bot - top;
    const aw = Math.max(18, Math.min(uw * 0.26, Math.sqrt(a) * uw * 0.3));
    const dw = Math.max(22, Math.min(uw * 0.25, Math.sqrt(d) * uw * 0.28));
    const rw = Math.max(24, Math.min(uw * 0.26, Math.sqrt(r) * uw * 0.28));
    const sw = Math.max(36, uw - aw - dw - rw);
    const pts = [
      [pad, bot],
      [pad + aw, top],
      [pad + aw + dw, bot - s * uh],
      [pad + aw + dw + sw, bot - s * uh],
      [Math.min(w - pad, pad + aw + dw + sw + rw), bot],
    ];

    ctx.beginPath();
    pts.forEach(([x, y], i) => (i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y)));
    ctx.strokeStyle = '#67e8f9';
    ctx.lineWidth = 2.1;
    ctx.shadowColor = '#67e8f9';
    ctx.shadowBlur = 8;
    ctx.stroke();
    ctx.shadowBlur = 0;

    ctx.lineTo(pts[pts.length - 1][0], bot);
    ctx.lineTo(pad, bot);
    ctx.closePath();
    const g = ctx.createLinearGradient(0, top, 0, bot);
    g.addColorStop(0, 'rgba(103, 232, 249, 0.26)');
    g.addColorStop(1, 'rgba(103, 232, 249, 0.0)');
    ctx.fillStyle = g;
    ctx.fill();

    for (const [x, y] of pts.slice(1, 4)) {
      ctx.beginPath(); ctx.arc(x, y, 3.6, 0, Math.PI * 2);
      ctx.fillStyle = '#ffffff'; ctx.fill();
      ctx.strokeStyle = '#67e8f9'; ctx.lineWidth = 1.8; ctx.stroke();
    }
  }

  // 4. Multi-Touch Concentric Glowing Rings on Capacitive Keyboard (matches mobile ref!)
  const cFx = document.getElementById('canvas-touch-fx');
  if (cFx) {
    if (cFx.width !== cFx.clientWidth || cFx.height !== cFx.clientHeight) {
      cFx.width = cFx.clientWidth;
      cFx.height = cFx.clientHeight;
    }
    const ctx = cFx.getContext('2d');
    ctx.clearRect(0, 0, cFx.width, cFx.height);

    const points = state.touch.active
      ? [{ x: state.touch.x, y: state.touch.y, z: state.touch.z, col: '#67e8f9' }]
      : state.demoPoints;

    for (const pt of points) {
      const tx = pt.x * cFx.width;
      const ty = (1 - pt.y) * cFx.height;
      const rad = 14 + pt.z * 18;
      const g = ctx.createRadialGradient(tx, ty, 2, tx, ty, rad * 1.45);
      g.addColorStop(0, pt.col + 'aa');
      g.addColorStop(0.55, pt.col + '33');
      g.addColorStop(1, 'rgba(0,0,0,0)');
      ctx.fillStyle = g;
      ctx.beginPath(); ctx.arc(tx, ty, rad * 1.45, 0, Math.PI * 2); ctx.fill();

      ctx.strokeStyle = pt.col;
      ctx.lineWidth = 1.6;
      ctx.beginPath(); ctx.arc(tx, ty, rad * 0.72, 0, Math.PI * 2); ctx.stroke();
      ctx.beginPath(); ctx.arc(tx, ty, rad * 0.38, 0, Math.PI * 2); ctx.stroke();
    }
  }

  requestAnimationFrame(drawVisualizers);
}

async function loadPreset(index) {
  state.presetIndex = (index + state.factoryPresets.length) % state.factoryPresets.length;
  state.preset = JSON.parse(JSON.stringify(state.factoryPresets[state.presetIndex]));
  document.getElementById('preset-select').value = String(state.presetIndex);
  await apiPost('/api/v1/preset', state.preset);
  renderBentoRack();
}

async function boot() {
  buildKeyboard();

  const [catResp, factory] = await Promise.all([
    apiGet('/api/v1/catalog'),
    apiGet('/api/v1/factory'),
  ]);
  for (const m of catResp.modules || []) state.catalog[m.kind] = m;
  state.factoryPresets = factory;

  const sel = document.getElementById('preset-select');
  sel.innerHTML = '';
  factory.forEach((p, idx) => {
    const opt = document.createElement('option');
    opt.value = String(idx);
    opt.textContent = p.metadata.name;
    sel.appendChild(opt);
  });

  sel.addEventListener('change', () => loadPreset(Number(sel.value)));
  document.getElementById('btn-prev-preset').addEventListener('click', () => loadPreset(state.presetIndex - 1));
  document.getElementById('btn-next-preset').addEventListener('click', () => loadPreset(state.presetIndex + 1));

  const cableModes = ['On', 'Dim', 'Off'];
  let cIdx = 0;
  const cBtn = document.getElementById('btn-cables-mode');
  const cLayer = document.getElementById('cable-layer');
  cBtn.addEventListener('click', () => {
    cIdx = (cIdx + 1) % cableModes.length;
    cBtn.textContent = `Cables: ${cableModes[cIdx]}`;
    cLayer.classList.remove('dim', 'off');
    if (cIdx === 1) cLayer.classList.add('dim');
    if (cIdx === 2) cLayer.classList.add('off');
  });

  document.getElementById('btn-demo-play').addEventListener('click', async () => {
    const res = await fetch('/api/v1/render', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ midi_note: 48, duration_secs: 0.75 }),
    });
    const arrBuf = await res.arrayBuffer();
    if (!state.audioCtx) state.audioCtx = new AudioContext();
    const audioBuf = await state.audioCtx.decodeAudioData(arrBuf);
    const src = state.audioCtx.createBufferSource();
    const gain = state.audioCtx.createGain();
    gain.gain.value = 0.25; // safe quiet volume
    src.buffer = audioBuf;
    src.connect(gain).connect(state.audioCtx.destination);
    src.start();
  });

  // Support ?focus=osc1 or #focus=osc1 for zoomed component-by-component review
  const applyFocus = () => {
    const hashMatch = window.location.hash.match(/focus=([a-z0-9]+)/i);
    const focus = new URLSearchParams(window.location.search).get('focus') || (hashMatch ? hashMatch[1] : null);
    document.body.classList.toggle('focus-mode', Boolean(focus));
    document.querySelectorAll('.focus-target').forEach((el) => el.classList.remove('focus-target'));
    document.querySelectorAll('.focus-active').forEach((el) => el.classList.remove('focus-active'));
    if (focus) {
      const targetCard = document.getElementById(`card-${focus}`);
      if (targetCard) {
        targetCard.classList.add('focus-target');
        targetCard.closest('.rack-col')?.classList.add('focus-active');
      }
    }
  };
  applyFocus();
  window.addEventListener('hashchange', applyFocus);

  window.addEventListener('resize', renderCables);
  await loadPreset(1);
  requestAnimationFrame(drawVisualizers);
}

boot();
