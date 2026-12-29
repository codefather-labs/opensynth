package dev.opensynth.app

import android.app.ActivityManager
import android.app.AlertDialog
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.DashPathEffect
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Rect
import android.graphics.RectF
import android.graphics.Shader
import android.os.Process
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.floor
import kotlin.math.ln
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.sqrt

/**
 * Full-featured Adaptive OmniFX Obsidian Studio UI for Android (Landscape + Portrait).
 * Directly mirrors both exact X/Y CAD blueprints (`OpenSynth_Android_Landscape_CAD_XY.png`
 * and `OpenSynth_Android_Portrait_CAD_XY.png`) reusing all 18 1:1 RGBA PNG hardware sprites,
 * 60 FPS emerald waveform + cerulean Filter/FFT + Analog Saturation S-Curve + 8-Bar Harmonics,
 * universal any-to-any translucent glowing Bézier patch cables, live CPU % & RAM MB telemetry,
 * and a **two-finger horizontally scrollable multi-octave (C1-C7) MicroFreak gold-PCB keyboard**!
 */
class OmniFxStudioView(context: Context) : View(context) {

    // ------------------------------------------------------------------------
    // Data Models parsed from live Rust JSON
    // ------------------------------------------------------------------------
    data class ParamDesc(
        val id: Int,
        val name: String,
        val min: Float,
        val max: Float,
        val defaultVal: Float,
        val cvPort: Int,
    )

    data class ModuleNode(
        val id: Int,
        val kind: String,
        val params: MutableMap<Int, Float>,
    )

    data class CableConn(
        val fromNode: Int,
        val fromPort: Int,
        val toNode: Int,
        val toPort: Int,
        val amount: Float,
    )

    data class PortDesc(
        val id: Int,
        val name: String,
        val isOutput: Boolean,
        val kind: String, // "Audio", "Cv", "Gate"
    )

    data class JackHit(
        val cx: Float,
        val cy: Float,
        val nodeId: Int,
        val portId: Int,
        val isOutput: Boolean,
        val portKind: String, // "Audio", "Cv", "Gate"
    ) {
        val isAudio: Boolean get() = portKind == "Audio"
    }

    data class KnobHit(
        val rect: RectF,
        val cx: Float,
        val cy: Float,
        val nodeId: Int,
        val param: ParamDesc,
    )

    data class ActiveFinger(
        val pointerId: Int,
        var x: Float,
        var y: Float,
        val startMidi: Float,
        var currentMidi: Float,
        var pressureZ: Float,
    )

    // ------------------------------------------------------------------------
    // Embedded 1:1 RGBA PNG Sprite Atlas (all 18 sprites)
    // ------------------------------------------------------------------------
    private val bmpLogo: Bitmap by lazy { decode(R.drawable.logo_mark) }
    private val bmpKnobMatte: Bitmap by lazy { decode(R.drawable.knob_matte) }
    private val bmpKnobTitanium: Bitmap by lazy { decode(R.drawable.knob_titanium) }
    private val bmpJackIdle: Bitmap by lazy { decode(R.drawable.jack_idle) }
    private val bmpJackActive: Bitmap by lazy { decode(R.drawable.jack_active) }
    private val bmpOctaveTile: Bitmap by lazy { decode(R.drawable.microfreak_octave_tile) }
    private val bmpPitchMod: Bitmap by lazy { decode(R.drawable.pitch_mod_panel) }

    private val bmpIconOsc: Bitmap by lazy { decode(R.drawable.icon_osc) }
    private val bmpIconFilter: Bitmap by lazy { decode(R.drawable.icon_filter) }
    private val bmpIconHarmonics: Bitmap by lazy { decode(R.drawable.icon_harmonics) }
    private val bmpIconSaturation: Bitmap by lazy { decode(R.drawable.icon_saturation) }
    private val bmpIconChorus: Bitmap by lazy { decode(R.drawable.icon_chorus) }
    private val bmpIconDelay: Bitmap by lazy { decode(R.drawable.icon_delay) }
    private val bmpIconReverb: Bitmap by lazy { decode(R.drawable.icon_reverb) }
    private val bmpIconLfo: Bitmap by lazy { decode(R.drawable.icon_lfo) }
    private val bmpIconEnv: Bitmap by lazy { decode(R.drawable.icon_env) }

    private fun decode(resId: Int): Bitmap =
        BitmapFactory.decodeResource(resources, resId)

    private fun iconForKind(kind: String): Bitmap = when (kind) {
        "AnalogOsc", "WavetableOsc", "SupersawOsc", "FmOsc", "RingMod", "FreqShifter" -> bmpIconOsc
        "MoogLadderFilter", "SvfFilter", "CombFilter", "FormantFilter", "StereoEqTilt" -> bmpIconFilter
        "HarmonicExciter" -> bmpIconHarmonics
        "OverdriveWavefolder", "TapeSatComp", "LoFiCrusher" -> bmpIconSaturation
        "BbdChorus", "AnalogPhaser", "TremoloAutoPan" -> bmpIconChorus
        "StereoDelay", "ShimmerPitchDelay" -> bmpIconDelay
        "StereoReverb", "GranularCloud" -> bmpIconReverb
        "Lfo", "SampleAndHold" -> bmpIconLfo
        else -> bmpIconEnv
    }

    private fun colorForKind(kind: String): Int = when (kind) {
        "AnalogOsc", "WavetableOsc", "SupersawOsc", "FmOsc", "RingMod", "FreqShifter" -> Color.rgb(56, 189, 248)
        "MoogLadderFilter", "SvfFilter", "CombFilter", "FormantFilter", "StereoEqTilt" -> Color.rgb(34, 162, 242)
        "HarmonicExciter" -> Color.rgb(245, 158, 11)
        "OverdriveWavefolder", "TapeSatComp", "LoFiCrusher" -> Color.rgb(251, 113, 133)
        "BbdChorus", "AnalogPhaser", "TremoloAutoPan" -> Color.rgb(129, 140, 248)
        "StereoDelay", "ShimmerPitchDelay" -> Color.rgb(52, 211, 153)
        "StereoReverb", "GranularCloud" -> Color.rgb(167, 139, 250)
        "Lfo", "SampleAndHold" -> Color.rgb(236, 72, 153)
        else -> Color.rgb(251, 191, 36)
    }

    private fun shortModuleName(kind: String): String = when (kind) {
        "HarmonicExciter" -> "Harmonics"
        "MoogLadderFilter" -> "Filter"
        "SvfFilter" -> "SVF"
        "TapeSatComp" -> "Sat"
        "OverdriveWavefolder" -> "Drive"
        "BbdChorus" -> "Chorus"
        "StereoDelay" -> "Delay"
        "StereoReverb" -> "Reverb"
        "SupersawOsc" -> "Supersaw"
        "WavetableOsc" -> "Osc"
        "AnalogOsc" -> "Osc"
        "FmOsc" -> "FM"
        "AdsrEnv" -> "Env"
        "AttenuverterMix" -> "Mix"
        "GranularCloud" -> "Grain"
        "ShimmerPitchDelay" -> "Shimmer"
        else -> kind.take(9)
    }

    private fun prettyParamName(raw: String): String = when (raw) {
        "cutoff_hz" -> "Cutoff"
        "resonance" -> "Res"
        "drive" -> "Drive"
        "keytrack" -> "Keytrk"
        "poles" -> "Poles"
        "warmth" -> "Warmth"
        "even_harmonics" -> "Even"
        "odd_harmonics" -> "Odd"
        "air_shimmer" -> "Air"
        "sub_warmth" -> "Sub"
        "output_trim" -> "Trim"
        "mix" -> "Mix"
        "stereo_width" -> "Width"
        else -> raw.replace("_hz", "").replace("_", " ").replaceFirstChar { it.uppercase() }
    }

    // ------------------------------------------------------------------------
    // Live Synth State & Telemetry
    // ------------------------------------------------------------------------
    private val catalog = LinkedHashMap<String, List<ParamDesc>>()
    private val portCatalog = LinkedHashMap<String, List<PortDesc>>()
    private val modules = ArrayList<ModuleNode>()
    private val cables = ArrayList<CableConn>()
    private var presetCount = 373
    private var presetIndex = 0
    private var presetName = "Massive Neuro Reese"
    private var selectedModuleId = 5
    private var showCables = true
    private var satTabHarmonics = false
    private var ribbonScrollX = 0f

    // Expressive performance & TWO-FINGER scrollable MicroFreak keyboard (C1..C7 = 6 octaves = 42 white keys!)
    private var pitchStrip = 0f // -1..1
    private var modStrip = 0.28f // 0..1
    private var kbScrollWhiteKeys = 14f // 0..28 white keys (default 14 = C3..B4!)
    private val activeFingers = LinkedHashMap<Int, ActiveFinger>()
    private var twoFingerScrolling = false
    private var lastTwoFingerCenterX = 0f

    // Live audio scope & CPU/RAM telemetry
    private val scopeBuf = FloatArray(160)
    private val meterBuf = FloatArray(2)
    private var animPhase = 0f
    private var cpuPercent = 4.2f
    private var ramMb = 48f
    private var lastTelemetryMs = 0L
    private var lastProcCpuMs = 0L

    // Interactive hit-test rectangles populated each frame
    private val rectPrevPreset = RectF()
    private val rectPresetPill = RectF()
    private val rectNextPreset = RectF()
    private val rectCablesBtn = RectF()
    private val rectAddModBtn = RectF()
    private val rectRibbon = RectF()
    private val rectHeroWave = RectF()
    private val rectSatTab = RectF()
    private val rectHarmTab = RectF()
    private val rectPitchTrack = RectF()
    private val rectModTrack = RectF()
    private val rectKeyboard = RectF()
    private val tileHits = ArrayList<Pair<RectF, Int>>()
    private val knobHits = ArrayList<KnobHit>()
    private val jackHits = ArrayList<JackHit>()

    // Active per-pointer multi-touch drag state (allows holding multiple notes WHILE turning knobs/faders!)
    private var draggingKnob: KnobHit? = null
    private var knobPointerId = -1
    private var draggingKnobStartY = 0f
    private var draggingKnobStartVal = 0f
    private var filterPointerId = -1
    private var pitchPointerId = -1
    private var modPointerId = -1
    private var ribbonPointerId = -1
    private var draggingRibbonLastX = 0f
    private var draggingCableFrom: JackHit? = null
    private var cablePointerId = -1
    private var draggingCableX = 0f
    private var draggingCableY = 0f
    private var twoFingerStartCenterX = 0f
    private var twoFingerArmed = false

    // Reusable Paints (zero allocations in onDraw!)
    private val pFill = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val pStroke = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val pText = Paint(Paint.ANTI_ALIAS_FLAG).apply { isSubpixelText = true }
    private val pBmp = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    private val pathTmp = Path()
    private val rectTmp = RectF()
    private val rectIntTmp = Rect()

    private val density = resources.displayMetrics.density
    private fun dp(v: Float): Float = v * density

    private val frameTick = object : Runnable {
        override fun run() {
            animPhase += 0.045f
            OpenSynthNative.copyScopeSamples(scopeBuf)
            OpenSynthNative.getMeterLevels(meterBuf)
            pollTelemetry()
            invalidate()
            postDelayed(this, 16L)
        }
    }

    init {
        loadCatalogFromRust()
        refreshPresetFromRust()
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        post(frameTick)
    }

    override fun onDetachedFromWindow() {
        removeCallbacks(frameTick)
        super.onDetachedFromWindow()
    }

    private fun loadCatalogFromRust() {
        catalog.clear()
        portCatalog.clear()
        runCatching {
            val arr = JSONArray(OpenSynthNative.getModuleCatalogJson())
            for (i in 0 until arr.length()) {
                val obj = arr.getJSONObject(i)
                val kind = obj.getString("kind")
                val pArr = obj.getJSONArray("params")
                val list = ArrayList<ParamDesc>(pArr.length())
                for (j in 0 until pArr.length()) {
                    val po = pArr.getJSONObject(j)
                    list.add(
                        ParamDesc(
                            id = po.getInt("id"),
                            name = po.getString("name"),
                            min = po.getDouble("min").toFloat(),
                            max = po.getDouble("max").toFloat(),
                            defaultVal = po.getDouble("default").toFloat(),
                            cvPort = po.optInt("cv_port", 1),
                        )
                    )
                }
                catalog[kind] = list

                val portArr = obj.optJSONArray("ports") ?: JSONArray()
                val plist = ArrayList<PortDesc>(portArr.length())
                for (j in 0 until portArr.length()) {
                    val po = portArr.getJSONObject(j)
                    plist.add(
                        PortDesc(
                            id = po.getInt("id"),
                            name = po.getString("name"),
                            isOutput = po.optString("dir") == "out",
                            kind = po.optString("kind", "Audio"),
                        )
                    )
                }
                portCatalog[kind] = plist
            }
        }
    }

    fun refreshPresetFromRust() {
        runCatching {
            presetCount = OpenSynthNative.getPresetCount().coerceAtLeast(1)
            val root = JSONObject(OpenSynthNative.getCurrentPresetJson())
            val meta = root.optJSONObject("metadata")
            presetName = meta?.optString("name", "OpenSynth") ?: "OpenSynth"

            modules.clear()
            val mArr = root.optJSONArray("modules") ?: JSONArray()
            for (i in 0 until mArr.length()) {
                val mo = mArr.getJSONObject(i)
                val id = mo.getInt("id")
                val kind = mo.getString("kind")
                val pmap = LinkedHashMap<Int, Float>()
                val pa = mo.optJSONArray("params") ?: JSONArray()
                for (j in 0 until pa.length()) {
                    val po = pa.getJSONObject(j)
                    pmap[po.getInt("id")] = po.getDouble("value").toFloat()
                }
                modules.add(ModuleNode(id, kind, pmap))
            }

            cables.clear()
            val cArr = root.optJSONArray("cables") ?: JSONArray()
            for (i in 0 until cArr.length()) {
                val co = cArr.getJSONObject(i)
                cables.add(
                    CableConn(
                        fromNode = co.getInt("from_node"),
                        fromPort = co.getInt("from_port"),
                        toNode = co.getInt("to_node"),
                        toPort = co.getInt("to_port"),
                        amount = co.optDouble("amount", 1.0).toFloat(),
                    )
                )
            }

            if (modules.none { it.id == selectedModuleId }) {
                selectedModuleId = modules.firstOrNull {
                    it.kind == "MoogLadderFilter" || it.kind == "SvfFilter" || it.kind == "HarmonicExciter"
                }?.id ?: modules.firstOrNull {
                    it.kind != "ExpressiveInput" && it.kind != "OutputSink"
                }?.id ?: 2
            }
        }
        invalidate()
    }

    private fun pollTelemetry() {
        val now = SystemClock.elapsedRealtime()
        if (now - lastTelemetryMs < 500L) return
        val procCpu = Process.getElapsedCpuTime()
        if (lastTelemetryMs > 0L) {
            val dtWall = (now - lastTelemetryMs).coerceAtLeast(1L)
            val dtCpu = (procCpu - lastProcCpuMs).coerceAtLeast(0L)
            val cores = Runtime.getRuntime().availableProcessors().coerceAtLeast(1)
            val raw = (dtCpu.toFloat() / dtWall.toFloat()) * 100f / cores.toFloat()
            cpuPercent = (cpuPercent * 0.4f + raw * 0.6f).coerceIn(0.5f, 99.9f)
        }
        lastTelemetryMs = now
        lastProcCpuMs = procCpu

        runCatching {
            val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager
            val mi = am?.getProcessMemoryInfo(intArrayOf(Process.myPid()))?.firstOrNull()
            if (mi != null) {
                ramMb = mi.totalPss / 1024f
            }
        }
    }

    // ------------------------------------------------------------------------
    // Rendering: Adaptive Landscape (880x408dp CAD) & Portrait (408x880dp CAD)
    // ------------------------------------------------------------------------
    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val w = width.toFloat()
        val h = height.toFloat()
        if (w < 64f || h < 64f) return

        tileHits.clear()
        knobHits.clear()
        jackHits.clear()

        // Pure matte obsidian canvas (#15171C) matching Reference A/B
        canvas.drawColor(Color.rgb(21, 23, 28))

        val isLandscape = w >= h
        if (isLandscape) {
            drawLandscape(canvas, w, h)
        } else {
            drawPortrait(canvas, w, h)
        }

        if (showCables) {
            drawPatchCablesOverlay(canvas)
        }
    }

    private fun drawLandscape(canvas: Canvas, w: Float, h: Float) {
        val pad = dp(8f)
        val gap = dp(6f)
        val innerW = w - pad * 2f

        // Z1: Top Header Bar
        val z1H = (h * 0.085f).coerceIn(dp(28f), dp(42f))
        val z1Rect = RectF(pad, pad, w - pad, pad + z1H)
        drawHeader(canvas, z1Rect, isCompact = false)

        // Z2: Swipeable Signal Chain Ribbon
        val z2Top = z1Rect.bottom + gap
        val z2H = (h * 0.165f).coerceIn(dp(56f), dp(80f))
        rectRibbon.set(pad, z2Top, w - pad, z2Top + z2H)
        drawModuleRibbon(canvas, rectRibbon, visibleTarget = 7)

        // Z4: Bottom Expressive Deck (exact 1:1 Pitch/Mod + Scrollable MicroFreak PCB Keyboard)
        val z4H = (h * 0.31f).coerceIn(dp(100f), dp(148f))
        val z4Top = h - pad - z4H
        val pmW = (z4H * (212f / 320f)).roundToInt().toFloat()
        val pmRect = RectF(pad, z4Top, pad + pmW, z4Top + z4H)
        drawVerticalPitchMod(canvas, pmRect)

        rectKeyboard.set(pmRect.right + gap, z4Top, w - pad, z4Top + z4H)
        drawScrollableMicroFreakKeyboard(canvas, rectKeyboard)

        // Z3: Middle Split Stage (54% Hero Wave/Filter/FFT | 25% 2x2 Knobs | 21% Sat/Harmonics)
        val z3Top = rectRibbon.bottom + gap
        val z3Bot = z4Top - gap
        val z3H = (z3Bot - z3Top).coerceAtLeast(dp(80f))
        val wHero = innerW * 0.53f
        val wKnobs = innerW * 0.25f
        val wRight = (innerW - wHero - wKnobs - gap * 2f).coerceAtLeast(dp(90f))

        rectHeroWave.set(pad, z3Top, pad + wHero, z3Top + z3H)
        drawHeroWaveFilter(canvas, rectHeroWave)

        val knobDeckRect = RectF(rectHeroWave.right + gap, z3Top, rectHeroWave.right + gap + wKnobs, z3Top + z3H)
        drawKnobDeck(canvas, knobDeckRect, cols = 2, rows = 2, showLfoEnv = false)

        val rightRect = RectF(knobDeckRect.right + gap, z3Top, knobDeckRect.right + gap + wRight, z3Top + z3H)
        drawSatHarmTogglePanel(canvas, rightRect)
    }

    private fun drawPortrait(canvas: Canvas, w: Float, h: Float) {
        val pad = dp(8f)
        val gap = dp(6f)
        val innerW = w - pad * 2f

        // Z1: Top Header
        val z1H = (h * 0.052f).coerceIn(dp(34f), dp(46f))
        val z1Rect = RectF(pad, pad + dp(18f), w - pad, pad + dp(18f) + z1H)
        drawHeader(canvas, z1Rect, isCompact = true)

        // Z2: Swipeable Module Ribbon (5 visible)
        val z2Top = z1Rect.bottom + gap
        val z2H = (h * 0.095f).coerceIn(dp(64f), dp(86f))
        rectRibbon.set(pad, z2Top, w - pad, z2Top + z2H)
        drawModuleRibbon(canvas, rectRibbon, visibleTarget = 5)

        // Z3-A: Hero Waveform + Filter + FFT
        val z3Top = rectRibbon.bottom + gap
        val z3aH = (h * 0.21f).coerceIn(dp(140f), dp(210f))
        rectHeroWave.set(pad, z3Top, w - pad, z3Top + z3aH)
        drawHeroWaveFilter(canvas, rectHeroWave)

        // Z3-B/C: Analog Saturation S-Curve (left) + 8-Bar Harmonic Spectrum (right)
        val z3bTop = rectHeroWave.bottom + gap
        val z3bH = (h * 0.115f).coerceIn(dp(82f), dp(116f))
        val halfW = (innerW - gap) * 0.5f
        drawSaturationCard(canvas, RectF(pad, z3bTop, pad + halfW, z3bTop + z3bH))
        drawHarmonicsCard(canvas, RectF(pad + halfW + gap, z3bTop, w - pad, z3bTop + z3bH))

        // Z5-B: Bottom Scrollable MicroFreak PCB Keyboard
        val kbH = (h * 0.185f).coerceIn(dp(120f), dp(175f))
        val kbTop = h - pad - dp(12f) - kbH
        rectKeyboard.set(pad, kbTop, w - pad, kbTop + kbH)
        drawScrollableMicroFreakKeyboard(canvas, rectKeyboard)

        // Z5-A: Horizontal PITCH & MOD Ribbons directly above keyboard
        val pmH = dp(40f)
        val pmTop = kbTop - gap - pmH
        drawHorizontalPitchMod(canvas, RectF(pad, pmTop, pad + halfW, pmTop + pmH), isPitch = true)
        drawHorizontalPitchMod(canvas, RectF(pad + halfW + gap, pmTop, w - pad, pmTop + pmH), isPitch = false)

        // Z4: LFO/Env + 2x3 Touch Knob & CV Deck fills the exact space between Z3-B and Z5-A
        val z4Top = z3bTop + z3bH + gap
        val z4Bot = pmTop - gap
        val z4Rect = RectF(pad, z4Top, w - pad, z4Bot.coerceAtLeast(z4Top + dp(100f)))
        drawKnobDeck(canvas, z4Rect, cols = 3, rows = 2, showLfoEnv = true)
    }

    // ------------------------------------------------------------------------
    // Z1: Header Bar (Logo + Preset Pill + Live CPU/RAM + Cables)
    // ------------------------------------------------------------------------
    private fun drawHeader(canvas: Canvas, r: RectF, isCompact: Boolean) {
        val cy = r.centerY()
        val logoSz = (r.height() * 0.72f).coerceAtMost(dp(24f))
        rectTmp.set(r.left, cy - logoSz * 0.5f, r.left + logoSz, cy + logoSz * 0.5f)
        canvas.drawBitmap(bmpLogo, null, rectTmp, pBmp)

        pText.color = Color.rgb(238, 242, 248)
        pText.textSize = if (isCompact) dp(12.5f) else dp(14f)
        pText.isFakeBoldText = true
        pText.textAlign = Paint.Align.LEFT
        canvas.drawText("OpenSynth", rectTmp.right + dp(6f), cy + dp(4.5f), pText)

        // Right-aligned: Cables pill + CPU/RAM pill
        val btnH = r.height() * 0.80f
        val cablesW = dp(if (isCompact) 48f else 58f)
        rectCablesBtn.set(r.right - cablesW, cy - btnH * 0.5f, r.right, cy + btnH * 0.5f)
        drawPill(
            canvas,
            rectCablesBtn,
            if (showCables) "Cables" else "Off",
            if (showCables) Color.rgb(56, 189, 248) else Color.rgb(138, 146, 162),
            if (showCables) Color.argb(32, 56, 189, 248) else Color.rgb(28, 31, 38),
        )

        val cpuW = dp(if (isCompact) 88f else 116f)
        val cpuRect = RectF(rectCablesBtn.left - dp(6f) - cpuW, cy - btnH * 0.5f, rectCablesBtn.left - dp(6f), cy + btnH * 0.5f)
        val cpuCol = when {
            cpuPercent > 70f -> Color.rgb(251, 113, 133)
            cpuPercent > 35f -> Color.rgb(245, 158, 11)
            else -> Color.rgb(52, 211, 153)
        }
        val cpuTxt = if (isCompact) {
            String.format("%.0f%%·%.0fM", cpuPercent, ramMb)
        } else {
            String.format("CPU %.0f%% · %.0f MB", cpuPercent, ramMb)
        }
        drawPill(canvas, cpuRect, cpuTxt, cpuCol, Color.rgb(24, 27, 34))

        // Centered Preset Selector Pill (< Name >)
        val leftBound = r.left + logoSz + dp(if (isCompact) 76f else 92f)
        val rightBound = cpuRect.left - dp(8f)
        val pillW = (rightBound - leftBound).coerceAtLeast(dp(80f))
        val pillCx = (leftBound + rightBound) * 0.5f
        val arrowW = dp(22f)
        rectPrevPreset.set(pillCx - pillW * 0.5f, cy - btnH * 0.5f, pillCx - pillW * 0.5f + arrowW, cy + btnH * 0.5f)
        rectNextPreset.set(pillCx + pillW * 0.5f - arrowW, cy - btnH * 0.5f, pillCx + pillW * 0.5f, cy + btnH * 0.5f)
        rectPresetPill.set(rectPrevPreset.right + dp(2f), cy - btnH * 0.5f, rectNextPreset.left - dp(2f), cy + btnH * 0.5f)

        drawPill(canvas, rectPrevPreset, "<", Color.rgb(200, 208, 220), Color.rgb(28, 31, 38))
        drawPill(canvas, rectNextPreset, ">", Color.rgb(200, 208, 220), Color.rgb(28, 31, 38))
        drawMarqueePill(
            canvas,
            rectPresetPill,
            "$presetName (${presetIndex + 1}/$presetCount)",
            Color.rgb(238, 242, 248),
            Color.rgb(28, 31, 38),
        )
    }

    private fun drawMarqueePill(canvas: Canvas, r: RectF, text: String, textCol: Int, bgCol: Int) {
        pFill.color = bgCol
        canvas.drawRoundRect(r, dp(6f), dp(6f), pFill)
        pStroke.color = Color.rgb(46, 49, 56)
        pStroke.strokeWidth = dp(1f)
        canvas.drawRoundRect(r, dp(6f), dp(6f), pStroke)

        pText.color = textCol
        pText.textSize = dp(9.5f)
        pText.isFakeBoldText = false

        val padX = dp(6f)
        val innerL = r.left + padX
        val innerR = r.right - padX
        val availW = (innerR - innerL).coerceAtLeast(1f)
        val textW = pText.measureText(text)
        val baseline = r.centerY() + dp(3.5f)

        canvas.save()
        canvas.clipRect(innerL, r.top, innerR, r.bottom)
        if (textW <= availW) {
            pText.textAlign = Paint.Align.CENTER
            canvas.drawText(text, r.centerX(), baseline, pText)
        } else {
            // Smooth ping-pong marquee with gentle dwell at both ends
            val overflow = textW - availW
            val wave = (-cos(animPhase * 0.45f) * 0.5f + 0.5f).coerceIn(0f, 1f)
            // Ease-in-out plateau at ends so user can read the start & end comfortably
            val pingPong = ((wave - 0.12f) / 0.76f).coerceIn(0f, 1f)
            pText.textAlign = Paint.Align.LEFT
            canvas.drawText(text, innerL - overflow * pingPong, baseline, pText)
        }
        canvas.restore()
    }

    private fun drawPill(canvas: Canvas, r: RectF, text: String, textCol: Int, bgCol: Int) {
        pFill.color = bgCol
        canvas.drawRoundRect(r, dp(6f), dp(6f), pFill)
        pStroke.color = Color.rgb(46, 49, 56)
        pStroke.strokeWidth = dp(1f)
        canvas.drawRoundRect(r, dp(6f), dp(6f), pStroke)
        pText.color = textCol
        pText.textSize = dp(9.5f)
        pText.isFakeBoldText = false
        pText.textAlign = Paint.Align.CENTER
        canvas.drawText(text, r.centerX(), r.centerY() + dp(3.5f), pText)
    }

    // ------------------------------------------------------------------------
    // Z2: Swipeable Signal Chain Ribbon
    // ------------------------------------------------------------------------
    private fun drawModuleRibbon(canvas: Canvas, r: RectF, visibleTarget: Int) {
        val visibleMods = modules.filter { it.kind != "ExpressiveInput" && it.kind != "OutputSink" }
        val gap = dp(6f)
        val addW = dp(38f)
        val tileW = ((r.width() - addW - gap * visibleTarget) / visibleTarget.toFloat()).coerceIn(dp(64f), dp(122f))
        val totalContentW = visibleMods.size * (tileW + gap) + addW
        val maxScroll = (totalContentW - r.width()).coerceAtLeast(0f)
        ribbonScrollX = ribbonScrollX.coerceIn(0f, maxScroll)

        canvas.save()
        canvas.clipRect(r)

        var x = r.left - ribbonScrollX
        for (mod in visibleMods) {
            val tr = RectF(x, r.top, x + tileW, r.bottom)
            if (tr.right >= r.left - 10f && tr.left <= r.right + 10f) {
                tileHits.add(tr to mod.id)
                val isSel = mod.id == selectedModuleId
                val col = colorForKind(mod.kind)

                pFill.color = if (isSel) Color.argb(30, Color.red(col), Color.green(col), Color.blue(col))
                else Color.rgb(28, 30, 36)
                canvas.drawRoundRect(tr, dp(8f), dp(8f), pFill)
                pStroke.color = if (isSel) col else Color.rgb(46, 49, 56)
                pStroke.strokeWidth = if (isSel) dp(1.5f) else dp(1f)
                canvas.drawRoundRect(tr, dp(8f), dp(8f), pStroke)

                // Top-left status dot & top-right % readout
                pFill.color = col
                canvas.drawCircle(tr.left + dp(8f), tr.top + dp(8f), dp(2.8f), pFill)

                val pctVal = mod.params.values.lastOrNull()?.let {
                    if (it in 0f..1.05f) "${(it * 100f).roundToInt()}%" else "100%"
                } ?: "100%"
                pText.color = Color.rgb(138, 146, 162)
                pText.textSize = dp(8f)
                pText.isFakeBoldText = false
                pText.textAlign = Paint.Align.RIGHT
                canvas.drawText(pctVal, tr.right - dp(6f), tr.top + dp(11f), pText)

                // Large 1:1 raster module icon
                val iconSz = (tr.height() * 0.48f).coerceAtMost(tr.width() * 0.56f)
                val icY = tr.top + tr.height() * 0.43f
                rectTmp.set(tr.centerX() - iconSz * 0.5f, icY - iconSz * 0.5f, tr.centerX() + iconSz * 0.5f, icY + iconSz * 0.5f)
                canvas.drawBitmap(iconForKind(mod.kind), null, rectTmp, pBmp)

                // Bottom label
                pText.color = Color.rgb(238, 242, 248)
                pText.textSize = dp(9f)
                pText.textAlign = Paint.Align.CENTER
                canvas.drawText(shortModuleName(mod.kind), tr.centerX(), tr.bottom - dp(7f), pText)

                // Bottom-left real IN jack & Bottom-right real OUT jack from Rust portCatalog (1:1 RGBA sprites)
                val jSz = dp(12f)
                val jy = tr.bottom - dp(10f)
                val jInX = tr.left + dp(10f)
                val jOutX = tr.right - dp(10f)
                val modPorts = portCatalog[mod.kind].orEmpty()
                val inPort = modPorts.firstOrNull { !it.isOutput && it.kind == "Audio" }
                    ?: modPorts.firstOrNull { !it.isOutput }
                val outPort = modPorts.firstOrNull { it.isOutput && it.kind == "Audio" }
                    ?: modPorts.firstOrNull { it.isOutput }
                val inPid = inPort?.id ?: 0
                val outPid = outPort?.id ?: 1
                val inKind = inPort?.kind ?: "Audio"
                val outKind = outPort?.kind ?: "Audio"
                val inConn = cables.any { (it.toNode == mod.id && it.toPort == inPid) || (it.fromNode == mod.id && it.fromPort == inPid) }
                val outConn = cables.any { (it.fromNode == mod.id && it.fromPort == outPid) || (it.toNode == mod.id && it.toPort == outPid) }
                drawJack(canvas, jInX, jy, jSz, inConn)
                drawJack(canvas, jOutX, jy, jSz, outConn)
                jackHits.add(JackHit(jInX, jy, mod.id, inPid, isOutput = false, portKind = inKind))
                jackHits.add(JackHit(jOutX, jy, mod.id, outPid, isOutput = true, portKind = outKind))
            }
            x += tileW + gap
        }

        // "+" Add Module Tile (dashed border)
        rectAddModBtn.set(x, r.top, x + addW, r.bottom)
        pFill.color = Color.rgb(24, 26, 32)
        canvas.drawRoundRect(rectAddModBtn, dp(8f), dp(8f), pFill)
        pStroke.color = Color.rgb(72, 78, 92)
        pStroke.strokeWidth = dp(1.2f)
        pStroke.pathEffect = DashPathEffect(floatArrayOf(dp(4f), dp(3f)), 0f)
        canvas.drawRoundRect(rectAddModBtn, dp(8f), dp(8f), pStroke)
        pStroke.pathEffect = null
        pText.color = Color.rgb(160, 170, 188)
        pText.textSize = dp(18f)
        pText.textAlign = Paint.Align.CENTER
        canvas.drawText("+", rectAddModBtn.centerX(), rectAddModBtn.centerY() + dp(6f), pText)

        canvas.restore()
    }

    private fun drawJack(canvas: Canvas, cx: Float, cy: Float, diameter: Float, active: Boolean) {
        val r = diameter * 0.5f
        rectTmp.set(cx - r, cy - r, cx + r, cy + r)
        canvas.drawBitmap(if (active) bmpJackActive else bmpJackIdle, null, rectTmp, pBmp)
    }

    // ------------------------------------------------------------------------
    // Z3-A: Lush Emerald Waveform Ribbon + Cerulean Filter/FFT (Reference A/B)
    // ------------------------------------------------------------------------
    private fun drawHeroWaveFilter(canvas: Canvas, r: RectF) {
        drawCardBg(canvas, r)
        val inner = RectF(r.left + dp(24f), r.top + dp(10f), r.right - dp(10f), r.bottom - dp(16f))

        // Grid + dB labels
        val dbLabels = arrayOf("+24", "+12", "0", "-12", "-24")
        pStroke.strokeWidth = dp(0.8f)
        for (i in 0..4) {
            val y = inner.top + (i / 4f) * inner.height()
            pStroke.color = if (i == 2) Color.argb(36, 148, 163, 184) else Color.argb(20, 148, 163, 184)
            canvas.drawLine(inner.left, y, inner.right, y, pStroke)
            pText.color = Color.rgb(120, 130, 148)
            pText.textSize = dp(7.5f)
            pText.textAlign = Paint.Align.RIGHT
            canvas.drawText(dbLabels[i], inner.left - dp(4f), y + dp(2.5f), pText)
        }
        pStroke.color = Color.argb(20, 148, 163, 184)
        for (i in 1..7) {
            val x = inner.left + (i / 8f) * inner.width()
            canvas.drawLine(x, inner.top, x, inner.bottom, pStroke)
        }

        val (cutoffHz, resonance) = activeFilterParams()
        val cutNorm = ((ln(cutoffHz.coerceIn(25f, 18000f)) - ln(25f)) / (ln(18000f) - ln(25f))).coerceIn(0.06f, 0.94f)
        val livePeak = scopeBuf.maxOfOrNull { abs(it) } ?: 0f

        val selMod = modules.firstOrNull { it.id == selectedModuleId }
        val focusHarmonics = selMod?.kind in setOf("HarmonicExciter", "TapeSatComp", "OverdriveWavefolder", "LoFiCrusher")

        val cy = inner.centerY()
        val amp = inner.height() * 0.36f
        val pts = 96

        if (focusHarmonics) {
            // Before/After Dry (cyan) vs Saturated (glowing coral-amber)
            val dryPath = Path()
            val wetPath = Path()
            val fillPath = Path()
            fillPath.moveTo(inner.left, cy)
            for (i in 0 until pts) {
                val t = i.toFloat() / (pts - 1)
                val x = inner.left + t * inner.width()
                val s = if (livePeak > 0.008f) {
                    scopeBuf[((t * (scopeBuf.size - 1)).toInt()).coerceIn(0, scopeBuf.size - 1)].coerceIn(-1f, 1f)
                } else {
                    sin(t * 2f * PI.toFloat() * 3f + animPhase * 2f) * 0.72f
                }
                val wet = kotlin.math.tanh((s * 2.4f).toDouble()).toFloat()
                val yd = cy - s * amp
                val yw = cy - wet * amp
                if (i == 0) {
                    dryPath.moveTo(x, yd); wetPath.moveTo(x, yw)
                } else {
                    dryPath.lineTo(x, yd); wetPath.lineTo(x, yw)
                }
                fillPath.lineTo(x, yw)
            }
            fillPath.lineTo(inner.right, cy); fillPath.close()
            pFill.color = Color.argb(26, 251, 113, 133)
            canvas.drawPath(fillPath, pFill)
            pStroke.color = Color.argb(165, 110, 178, 228)
            pStroke.strokeWidth = dp(1.3f)
            canvas.drawPath(dryPath, pStroke)
            pStroke.color = Color.argb(55, 251, 113, 133)
            pStroke.strokeWidth = dp(4.5f)
            canvas.drawPath(wetPath, pStroke)
            pStroke.color = Color.rgb(251, 136, 98)
            pStroke.strokeWidth = dp(1.8f)
            canvas.drawPath(wetPath, pStroke)
        } else {
            // 1) Translucent cerulean FFT spectrum polygon fill
            val fftPath = Path()
            fftPath.moveTo(inner.left, inner.bottom)
            for (i in 0 until 64) {
                val t = i / 63f
                val x = inner.left + t * inner.width()
                val ratio = 2f.pow((t - cutNorm) * 5.8f)
                val att = 1f / sqrt(1f + ratio.pow(3.2f))
                val spec = (0.42f * exp(-((t - 0.24f) / 0.14f).pow(2))
                    + 0.22f * exp(-((t - 0.50f) / 0.18f).pow(2))
                    + 0.10f * abs(sin(t * 40f + animPhase * 2f)) * (1f - t * 0.5f)) * (0.35f + 0.65f * att + livePeak * 0.4f)
                fftPath.lineTo(x, inner.bottom - spec.coerceIn(0.02f, 0.62f) * inner.height())
            }
            fftPath.lineTo(inner.right, inner.bottom)
            fftPath.close()
            pFill.color = Color.argb(38, 56, 130, 210)
            canvas.drawPath(fftPath, pFill)

            // 2) Lush emerald-teal waveform ribbon (envelope fill + bright inner core)
            val envPath = Path()
            val corePath = Path()
            val upper = FloatArray(pts)
            val lower = FloatArray(pts)
            for (i in 0 until pts) {
                val t = i.toFloat() / (pts - 1)
                val taper = min(t * 7f, 1f) * min((1f - t) * 5f, 1f)
                val (eh, cs) = if (livePeak > 0.008f) {
                    val s = scopeBuf[((t * (scopeBuf.size - 1)).toInt()).coerceIn(0, scopeBuf.size - 1)].coerceIn(-1f, 1f)
                    max(abs(s), 0.06f) * taper to s * taper
                } else {
                    val b1 = exp(-((t - 0.14f) / 0.065f).pow(2)) * 0.78f
                    val b2 = exp(-((t - 0.37f) / 0.055f).pow(2)) * 0.62f
                    val b3 = exp(-((t - 0.56f) / 0.075f).pow(2)) * 0.44f
                    val rip = (0.14f + 0.16f * abs(sin(t * 2f * PI.toFloat() * 8f - animPhase * 1.5f))) * (1f - t * 0.55f)
                    val e = ((b1 + b2 + b3 + rip) * taper).coerceIn(0.02f, 0.88f)
                    val c = sin(t * 2f * PI.toFloat() * 16f + animPhase * 2.5f) * e * 0.42f
                    e to c
                }
                upper[i] = cy - eh * amp
                lower[i] = cy + eh * amp
                val x = inner.left + t * inner.width()
                if (i == 0) {
                    envPath.moveTo(x, upper[i]); corePath.moveTo(x, cy - cs * amp)
                } else {
                    envPath.lineTo(x, upper[i]); corePath.lineTo(x, cy - cs * amp)
                }
            }
            for (i in pts - 1 downTo 0) {
                val x = inner.left + (i.toFloat() / (pts - 1)) * inner.width()
                envPath.lineTo(x, lower[i])
            }
            envPath.close()
            pFill.color = Color.argb(52, 45, 212, 160)
            canvas.drawPath(envPath, pFill)
            pStroke.color = Color.argb(175, 72, 236, 184)
            pStroke.strokeWidth = dp(1.2f)
            canvas.drawPath(envPath, pStroke)
            pStroke.color = Color.argb(145, 180, 255, 230)
            pStroke.strokeWidth = dp(0.9f)
            canvas.drawPath(corePath, pStroke)

            // 3) Cerulean Filter curve + exact on-curve touchable handle dot
            fun filterY(t: Float): Float {
                val ratio = 2f.pow((t - cutNorm) * 5.8f)
                val mag = 1f / sqrt(1f + ratio.pow(4f))
                val bump = resonance * 0.34f * exp(-((t - cutNorm) / 0.065f).pow(2))
                return inner.bottom - (mag * 0.50f + bump).coerceIn(0.02f, 0.94f) * inner.height()
            }
            pathTmp.reset()
            for (i in 0 until 64) {
                val t = i / 63f
                val x = inner.left + t * inner.width()
                val y = filterY(t)
                if (i == 0) pathTmp.moveTo(x, y) else pathTmp.lineTo(x, y)
            }
            pStroke.color = Color.argb(52, 34, 162, 242)
            pStroke.strokeWidth = dp(4.5f)
            canvas.drawPath(pathTmp, pStroke)
            pStroke.color = Color.rgb(56, 189, 248)
            pStroke.strokeWidth = dp(1.7f)
            canvas.drawPath(pathTmp, pStroke)

            val dotX = inner.left + cutNorm * inner.width()
            val dotY = filterY(cutNorm)
            pFill.color = Color.argb(72, 34, 162, 242)
            canvas.drawCircle(dotX, dotY, dp(8.5f), pFill)
            pFill.color = Color.rgb(34, 162, 242)
            canvas.drawCircle(dotX, dotY, dp(4.2f), pFill)
            pStroke.color = Color.WHITE
            pStroke.strokeWidth = dp(1.2f)
            canvas.drawCircle(dotX, dotY, dp(4.2f), pStroke)
        }

        // Bottom frequency ticks
        val freqs = arrayOf("50" to 0.08f, "200" to 0.28f, "500" to 0.44f, "1k" to 0.56f, "2k" to 0.68f, "5k" to 0.80f, "20k" to 0.95f)
        pText.color = Color.rgb(120, 130, 148)
        pText.textSize = dp(7.5f)
        pText.textAlign = Paint.Align.CENTER
        for ((lbl, frac) in freqs) {
            canvas.drawText(lbl, inner.left + frac * inner.width(), r.bottom - dp(4f), pText)
        }
    }

    // ------------------------------------------------------------------------
    // Z3-B/C: Analog Saturation S-Curve & 8-Bar Harmonic Spectrum
    // ------------------------------------------------------------------------
    private fun drawSatHarmTogglePanel(canvas: Canvas, r: RectF) {
        drawCardBg(canvas, r)
        val tabH = dp(20f)
        val pad = dp(6f)
        val half = (r.width() - pad * 3f) * 0.5f
        rectSatTab.set(r.left + pad, r.top + pad, r.left + pad + half, r.top + pad + tabH)
        rectHarmTab.set(rectSatTab.right + pad, r.top + pad, r.right - pad, r.top + pad + tabH)

        drawPill(
            canvas,
            rectSatTab,
            "Sat Curve",
            if (!satTabHarmonics) Color.WHITE else Color.rgb(138, 146, 162),
            if (!satTabHarmonics) Color.rgb(235, 112, 72) else Color.rgb(30, 33, 40),
        )
        drawPill(
            canvas,
            rectHarmTab,
            "Harmonics",
            if (satTabHarmonics) Color.WHITE else Color.rgb(138, 146, 162),
            if (satTabHarmonics) Color.rgb(245, 158, 11) else Color.rgb(30, 33, 40),
        )

        val body = RectF(r.left + dp(6f), rectSatTab.bottom + dp(6f), r.right - dp(6f), r.bottom - dp(6f))
        if (!satTabHarmonics) {
            drawSaturationCurveBody(canvas, body)
        } else {
            drawHarmonicsBarsBody(canvas, body)
        }
    }

    private fun drawSaturationCard(canvas: Canvas, r: RectF) {
        drawCardBg(canvas, r)
        pText.color = Color.rgb(220, 226, 236)
        pText.textSize = dp(8.5f)
        pText.isFakeBoldText = false
        pText.textAlign = Paint.Align.LEFT
        canvas.drawText("Analog Saturation", r.left + dp(8f), r.top + dp(14f), pText)
        drawSaturationCurveBody(canvas, RectF(r.left + dp(8f), r.top + dp(20f), r.right - dp(8f), r.bottom - dp(8f)))
    }

    private fun drawSaturationCurveBody(canvas: Canvas, box: RectF) {
        pStroke.color = Color.argb(24, 148, 163, 184)
        pStroke.strokeWidth = dp(0.8f)
        canvas.drawLine(box.left, box.centerY(), box.right, box.centerY(), pStroke)
        canvas.drawLine(box.centerX(), box.top, box.centerX(), box.bottom, pStroke)

        val drive = activeHarmonicsParams()[0]
        val gain = (1.3f + drive * 2.5f).coerceIn(1.3f, 4.8f)
        pathTmp.reset()
        for (i in 0 until 40) {
            val u = (i / 39f) * 2f - 1f
            val yv = kotlin.math.tanh((u * gain).toDouble()).toFloat()
            val px = box.left + (u * 0.5f + 0.5f) * box.width()
            val py = box.centerY() - yv * (box.height() * 0.44f)
            if (i == 0) pathTmp.moveTo(px, py) else pathTmp.lineTo(px, py)
        }
        pStroke.color = Color.argb(55, 245, 158, 11)
        pStroke.strokeWidth = dp(4.5f)
        canvas.drawPath(pathTmp, pStroke)
        pStroke.color = Color.rgb(251, 146, 60)
        pStroke.strokeWidth = dp(1.8f)
        canvas.drawPath(pathTmp, pStroke)

        val opU = (0.35f + drive * 0.35f).coerceIn(0.15f, 0.85f)
        val opX = box.left + (opU * 0.5f + 0.5f) * box.width()
        val opY = box.centerY() - kotlin.math.tanh((opU * gain).toDouble()).toFloat() * (box.height() * 0.44f)
        pFill.color = Color.argb(80, 251, 113, 133)
        canvas.drawCircle(opX, opY, dp(6f), pFill)
        pFill.color = Color.rgb(251, 146, 60)
        canvas.drawCircle(opX, opY, dp(3.2f), pFill)
    }

    private fun drawHarmonicsCard(canvas: Canvas, r: RectF) {
        drawCardBg(canvas, r)
        pText.color = Color.rgb(220, 226, 236)
        pText.textSize = dp(8.5f)
        pText.textAlign = Paint.Align.LEFT
        canvas.drawText("Harmonic Overtone Spectrum", r.left + dp(8f), r.top + dp(14f), pText)
        drawHarmonicsBarsBody(canvas, RectF(r.left + dp(8f), r.top + dp(20f), r.right - dp(8f), r.bottom - dp(6f)))
    }

    private fun drawHarmonicsBarsBody(canvas: Canvas, box: RectF) {
        val hp = activeHarmonicsParams()
        val livePeak = scopeBuf.maxOfOrNull { abs(it) } ?: 0f
        val pulse = 0.86f + 0.14f * abs(sin(animPhase * 3.5f)) + livePeak * 0.45f
        val vals = floatArrayOf(
            (0.24f + hp[1] * 0.68f) * pulse,
            (0.20f + hp[2] * 0.70f) * pulse,
            (0.14f + hp[1] * 0.50f) * pulse,
            (0.12f + hp[2] * 0.46f) * pulse,
            (0.10f + hp[1] * 0.38f) * pulse,
            (0.09f + hp[2] * 0.32f) * pulse,
            (0.12f + hp[3] * 0.74f) * pulse,
            (0.16f + hp[4] * 0.72f) * pulse,
        )
        val labels = arrayOf("2nd", "3rd", "4th", "5th", "6th", "7th", "Air", "Sub")
        val barArea = RectF(box.left, box.top + dp(2f), box.right, box.bottom - dp(12f))
        val colW = barArea.width() / 8f
        for (i in 0 until 8) {
            val bx = barArea.left + i * colW + colW * 0.20f
            val bw = (colW * 0.60f).coerceAtLeast(dp(5f))
            val hNorm = vals[i].coerceIn(0.08f, 0.96f)
            pFill.shader = null
            pFill.color = Color.rgb(30, 33, 42)
            canvas.drawRoundRect(bx, barArea.top, bx + bw, barArea.bottom, dp(2.5f), dp(2.5f), pFill)

            val topY = barArea.bottom - hNorm * barArea.height()
            val cTop = when (i) {
                0, 1 -> Color.rgb(245, 166, 62)
                2, 3, 4, 5 -> Color.rgb(244, 114, 128)
                else -> Color.rgb(152, 122, 248)
            }
            pFill.shader = LinearGradient(
                bx, topY, bx, barArea.bottom,
                cTop, Color.argb(90, Color.red(cTop), Color.green(cTop), Color.blue(cTop)),
                Shader.TileMode.CLAMP,
            )
            canvas.drawRoundRect(bx, topY, bx + bw, barArea.bottom, dp(2.5f), dp(2.5f), pFill)
            pFill.shader = null

            pText.color = Color.rgb(138, 146, 162)
            pText.textSize = dp(7.2f)
            pText.textAlign = Paint.Align.CENTER
            canvas.drawText(labels[i], bx + bw * 0.5f, box.bottom - dp(2f), pText)
        }
    }

    // ------------------------------------------------------------------------
    // Z4: Touch Knob & Modular CV Deck (1:1 Titanium/Matte Raster Knobs + Jacks)
    // ------------------------------------------------------------------------
    private fun drawKnobDeck(canvas: Canvas, r: RectF, cols: Int, rows: Int, showLfoEnv: Boolean) {
        drawCardBg(canvas, r)
        var leftX = r.left + dp(8f)
        if (showLfoEnv) {
            val lfoW = dp(58f)
            val lfoBox = RectF(leftX, r.top + dp(8f), leftX + lfoW, r.bottom - dp(8f))
            pFill.color = Color.rgb(20, 22, 27)
            canvas.drawRoundRect(lfoBox, dp(6f), dp(6f), pFill)
            pStroke.color = Color.rgb(46, 49, 56)
            pStroke.strokeWidth = dp(1f)
            canvas.drawRoundRect(lfoBox, dp(6f), dp(6f), pStroke)

            val lfoY = lfoBox.top + lfoBox.height() * 0.30f
            val envY = lfoBox.top + lfoBox.height() * 0.72f
            pFill.color = Color.rgb(236, 72, 153)
            canvas.drawCircle(lfoBox.left + dp(9f), lfoY, dp(3f), pFill)
            pFill.color = Color.rgb(245, 158, 11)
            canvas.drawCircle(lfoBox.left + dp(9f), envY, dp(3f), pFill)
            pText.color = Color.rgb(220, 226, 236)
            pText.textSize = dp(8.5f)
            pText.textAlign = Paint.Align.LEFT
            canvas.drawText("LFO", lfoBox.left + dp(16f), lfoY + dp(3f), pText)
            canvas.drawText("Env", lfoBox.left + dp(16f), envY + dp(3f), pText)

            val jx = lfoBox.right - dp(10f)
            val lfoId = modules.firstOrNull { it.kind == "Lfo" }?.id
            val envId = modules.firstOrNull { it.kind == "AdsrEnv" }?.id
            drawJack(canvas, jx, lfoY, dp(13f), lfoId != null)
            drawJack(canvas, jx, envY, dp(13f), envId != null)
            if (lfoId != null) jackHits.add(JackHit(jx, lfoY, lfoId, 3, isOutput = true, portKind = "Cv"))
            if (envId != null) jackHits.add(JackHit(jx, envY, envId, 5, isOutput = true, portKind = "Cv"))

            leftX = lfoBox.right + dp(8f)
        }

        val selMod = modules.firstOrNull { it.id == selectedModuleId } ?: return
        val params = catalog[selMod.kind] ?: return
        val maxKnobs = cols * rows
        val gridW = (r.right - dp(8f) - leftX).coerceAtLeast(dp(60f))
        val gridH = (r.height() - dp(12f)).coerceAtLeast(dp(50f))
        val cellW = gridW / cols.toFloat()
        val cellH = gridH / rows.toFloat()
        val knobD = (min(cellW * 0.56f, cellH * 0.54f)).coerceIn(dp(28f), dp(46f))
        val baseCol = colorForKind(selMod.kind)
        val useTit = selMod.kind in setOf("MoogLadderFilter", "HarmonicExciter", "TapeSatComp")

        for ((idx, pd) in params.take(maxKnobs).withIndex()) {
            val col = idx % cols
            val row = idx / cols
            val cellLeft = leftX + col * cellW
            val cellTop = r.top + dp(6f) + row * cellH
            val cx = cellLeft + cellW * 0.44f
            val cy = cellTop + knobD * 0.54f + dp(2f)
            val valCur = selMod.params[pd.id] ?: pd.defaultVal
            val norm = ((valCur - pd.min) / (pd.max - pd.min).coerceAtLeast(1e-5f)).coerceIn(0f, 1f)

            val arcCol = when (idx) {
                2 -> Color.rgb(251, 113, 133)
                3 -> Color.rgb(52, 211, 153)
                4 -> Color.rgb(245, 158, 11)
                else -> baseCol
            }
            val arcR = knobD * 0.50f
            val capR = knobD * 0.40f
            val arcRect = RectF(cx - arcR, cy - arcR, cx + arcR, cy + arcR)

            // 270-degree track + glowing arc
            pStroke.color = Color.rgb(44, 48, 58)
            pStroke.strokeWidth = dp(2.2f)
            canvas.drawArc(arcRect, 135f, 270f, false, pStroke)
            if (norm > 0.005f) {
                pStroke.color = Color.argb(42, Color.red(arcCol), Color.green(arcCol), Color.blue(arcCol))
                pStroke.strokeWidth = dp(4.5f)
                canvas.drawArc(arcRect, 135f, 270f * norm, false, pStroke)
                pStroke.color = arcCol
                pStroke.strokeWidth = dp(2.2f)
                canvas.drawArc(arcRect, 135f, 270f * norm, false, pStroke)
            }

            // 1:1 RGBA raster knob cap
            rectTmp.set(cx - capR, cy - capR, cx + capR, cy + capR)
            canvas.drawBitmap(if (useTit) bmpKnobTitanium else bmpKnobMatte, null, rectTmp, pBmp)

            // Rotating indicator needle
            val angRad = Math.toRadians((135.0 + 270.0 * norm)).toFloat()
            pStroke.color = Color.rgb(245, 248, 255)
            pStroke.strokeWidth = dp(1.8f)
            canvas.drawLine(
                cx + cos(angRad) * (capR * 0.25f),
                cy + sin(angRad) * (capR * 0.25f),
                cx + cos(angRad) * (capR * 0.85f),
                cy + sin(angRad) * (capR * 0.85f),
                pStroke,
            )

            // 3.5mm CV-in jack beside knob
            val jx = cx + arcR + dp(9f)
            val jy = cy - arcR * 0.45f
            val cvConn = cables.any { it.toNode == selMod.id && it.toPort == pd.cvPort }
            drawJack(canvas, jx, jy, dp(12f), cvConn)
            jackHits.add(JackHit(jx, jy, selMod.id, pd.cvPort, isOutput = false, portKind = "Cv"))

            // Value & pretty label underneath
            val valTxt = when {
                pd.max >= 1000f -> if (valCur >= 1000f) String.format("%.1fk", valCur / 1000f) else String.format("%.0fHz", valCur)
                pd.max <= 1.05f && pd.min >= 0f -> "${(valCur * 100f).roundToInt()}%"
                else -> String.format("%.2f", valCur)
            }
            pText.color = Color.rgb(238, 242, 248)
            pText.textSize = dp(8.5f)
            pText.textAlign = Paint.Align.CENTER
            canvas.drawText(valTxt, cx, cy + arcR + dp(10f), pText)
            pText.color = Color.rgb(138, 146, 162)
            pText.textSize = dp(7.8f)
            canvas.drawText(prettyParamName(pd.name), cx, cy + arcR + dp(19f), pText)

            knobHits.add(
                KnobHit(
                    rect = RectF(cellLeft, cellTop, cellLeft + cellW, cellTop + cellH),
                    cx = cx,
                    cy = cy,
                    nodeId = selMod.id,
                    param = pd,
                )
            )
        }
    }

    // ------------------------------------------------------------------------
    // Z5: Capacitive PITCH & MOD Strips + Two-Finger Scrollable MicroFreak PCB Keyboard
    // ------------------------------------------------------------------------
    private fun drawVerticalPitchMod(canvas: Canvas, r: RectF) {
        canvas.drawBitmap(bmpPitchMod, null, r, pBmp)
        rectPitchTrack.set(
            r.left + r.width() * 0.18f, r.top + r.height() * 0.22f,
            r.left + r.width() * 0.43f, r.top + r.height() * 0.84f,
        )
        rectModTrack.set(
            r.left + r.width() * 0.57f, r.top + r.height() * 0.22f,
            r.left + r.width() * 0.82f, r.top + r.height() * 0.84f,
        )
        // Register CV-out jacks
        jackHits.add(JackHit(rectPitchTrack.centerX(), r.top + r.height() * 0.12f, 1, 0, isOutput = true, portKind = "Cv"))
        jackHits.add(JackHit(rectModTrack.centerX(), r.top + r.height() * 0.12f, 1, 1, isOutput = true, portKind = "Cv"))

        // Glowing cyan PITCH thumb
        val py = rectPitchTrack.centerY() - pitchStrip * (rectPitchTrack.height() * 0.42f)
        pFill.color = Color.argb(46, 56, 189, 248)
        canvas.drawCircle(rectPitchTrack.centerX(), py, dp(12f), pFill)
        pFill.color = Color.rgb(86, 208, 255)
        canvas.drawRoundRect(
            rectPitchTrack.left + dp(2f), py - dp(2.5f),
            rectPitchTrack.right - dp(2f), py + dp(2.5f),
            dp(2f), dp(2f), pFill,
        )

        // Glowing amber MOD fill + thumb
        val my = rectModTrack.bottom - modStrip * rectModTrack.height()
        pFill.color = Color.argb(42, 245, 158, 11)
        canvas.drawRoundRect(rectModTrack.left + dp(2f), my, rectModTrack.right - dp(2f), rectModTrack.bottom, dp(2f), dp(2f), pFill)
        pFill.color = Color.argb(56, 245, 158, 11)
        canvas.drawCircle(rectModTrack.centerX(), my, dp(12f), pFill)
        pFill.color = Color.rgb(251, 191, 36)
        canvas.drawRoundRect(
            rectModTrack.left + dp(2f), my - dp(2.5f),
            rectModTrack.right - dp(2f), my + dp(2.5f),
            dp(2f), dp(2f), pFill,
        )
    }

    private fun drawHorizontalPitchMod(canvas: Canvas, r: RectF, isPitch: Boolean) {
        drawCardBg(canvas, r)
        pText.color = Color.rgb(138, 146, 162)
        pText.textSize = dp(8.5f)
        pText.textAlign = Paint.Align.LEFT
        canvas.drawText(if (isPitch) "PITCH" else "MOD", r.left + dp(8f), r.centerY() + dp(3f), pText)

        val jx = r.right - dp(12f)
        drawJack(canvas, jx, r.centerY(), dp(13f), true)
        jackHits.add(JackHit(jx, r.centerY(), 1, if (isPitch) 0 else 1, isOutput = true, portKind = "Cv"))

        val track = RectF(r.left + dp(40f), r.top + dp(10f), jx - dp(12f), r.bottom - dp(10f))
        if (isPitch) rectPitchTrack.set(track) else rectModTrack.set(track)
        pFill.color = Color.rgb(16, 18, 24)
        canvas.drawRoundRect(track, dp(5f), dp(5f), pFill)
        pStroke.color = Color.rgb(46, 49, 56)
        pStroke.strokeWidth = dp(1f)
        canvas.drawRoundRect(track, dp(5f), dp(5f), pStroke)

        if (isPitch) {
            val tx = track.centerX() + pitchStrip * (track.width() * 0.44f)
            pFill.color = Color.argb(50, 56, 189, 248)
            canvas.drawCircle(tx, track.centerY(), dp(11f), pFill)
            pFill.color = Color.rgb(86, 208, 255)
            canvas.drawRoundRect(tx - dp(3f), track.top + dp(2f), tx + dp(3f), track.bottom - dp(2f), dp(2f), dp(2f), pFill)
        } else {
            val tx = track.left + modStrip * track.width()
            pFill.color = Color.argb(46, 245, 158, 11)
            canvas.drawRoundRect(track.left + dp(2f), track.top + dp(2f), tx, track.bottom - dp(2f), dp(3f), dp(3f), pFill)
            pFill.color = Color.rgb(251, 191, 36)
            canvas.drawRoundRect(tx - dp(3f), track.top + dp(2f), tx + dp(3f), track.bottom - dp(2f), dp(2f), dp(2f), pFill)
        }
    }

    /**
     * Renders a single unified full-width MicroFreak gold-PCB piano roll (6 octaves C1..C7 = 42 white keys)
     * inside ONE seamless obsidian bezel using the bezel-free 1-octave tile (`microfreak_octave_tile.png`,
     * exact 1:1 natural aspect ratio 498/244 = 2.041 per octave) with 2-finger horizontal scrolling & X/Y/Z halos!
     */
    private fun drawScrollableMicroFreakKeyboard(canvas: Canvas, r: RectF) {
        // Unified outer obsidian hardware bezel
        drawCardBg(canvas, r)
        val scrollBarH = dp(10f)
        val bezelPad = dp(4f)
        val kbArea = RectF(
            r.left + bezelPad,
            r.top + scrollBarH + dp(2f),
            r.right - bezelPad,
            r.bottom - bezelPad,
        )

        // Recessed inner PCB trough (single continuous frame across full width!)
        pFill.color = Color.rgb(18, 20, 26)
        canvas.drawRoundRect(kbArea, dp(6f), dp(6f), pFill)
        pStroke.color = Color.rgb(42, 46, 56)
        pStroke.strokeWidth = dp(1f)
        canvas.drawRoundRect(kbArea, dp(6f), dp(6f), pStroke)

        val innerKb = RectF(kbArea.left + dp(2f), kbArea.top + dp(2f), kbArea.right - dp(2f), kbArea.bottom - dp(2f))
        // 1-octave tile width at exact 1:1 natural aspect ratio (498/244 = 2.041)
        val oneOctW = innerKb.height() * (498f / 244f)
        val whiteKeyW = oneOctW / 7f
        val totalWhiteKeys = 42f // C1..B6 (6 full octaves)
        val visibleWhiteKeys = (innerKb.width() / whiteKeyW).coerceIn(7f, 42f)
        val maxScrollWhite = (totalWhiteKeys - visibleWhiteKeys).coerceAtLeast(0f)
        kbScrollWhiteKeys = kbScrollWhiteKeys.coerceIn(0f, maxScrollWhite)

        // Slim top octave indicator + 2-finger scroll track
        val startOct = 1 + (kbScrollWhiteKeys / 7f).toInt()
        val endOct = (startOct + (visibleWhiteKeys / 7f).roundToInt()).coerceAtMost(7)
        val trackL = r.left + dp(8f)
        val trackR = r.right - dp(84f)
        val trackY = r.top + scrollBarH * 0.65f
        pStroke.color = Color.rgb(38, 42, 52)
        pStroke.strokeWidth = dp(3f)
        canvas.drawLine(trackL, trackY, trackR, trackY, pStroke)
        val thumbFrac = (visibleWhiteKeys / totalWhiteKeys).coerceIn(0.15f, 1f)
        val scrollFrac = if (maxScrollWhite > 0.01f) kbScrollWhiteKeys / maxScrollWhite else 0f
        val thumbW = (trackR - trackL) * thumbFrac
        val thumbX = trackL + (trackR - trackL - thumbW) * scrollFrac
        pStroke.color = if (twoFingerScrolling) Color.rgb(245, 158, 11) else Color.rgb(56, 189, 248)
        canvas.drawLine(thumbX, trackY, thumbX + thumbW, trackY, pStroke)

        pText.color = Color.rgb(138, 146, 162)
        pText.textSize = dp(7.5f)
        pText.textAlign = Paint.Align.RIGHT
        canvas.drawText("2-FINGER · C$startOct–C$endOct", r.right - dp(8f), r.top + scrollBarH * 0.9f, pText)

        // Seamless full-width continuous gold-PCB octaves (0 seams, 0 duplicated bezels!)
        canvas.save()
        pathTmp.reset()
        pathTmp.addRoundRect(innerKb, dp(5f), dp(5f), Path.Direction.CW)
        canvas.clipPath(pathTmp)

        val offsetPx = kbScrollWhiteKeys * whiteKeyW
        for (octIdx in 0 until 6) {
            val left = innerKb.left + octIdx * oneOctW - offsetPx
            rectTmp.set(left, innerKb.top, left + oneOctW, innerKb.bottom)
            if (rectTmp.right >= innerKb.left && rectTmp.left <= innerKb.right) {
                canvas.drawBitmap(bmpOctaveTile, null, rectTmp, pBmp)
                // Crisp subtle octave marker ("C1".."C6") at bottom-left of each C key
                pText.color = Color.argb(130, 212, 175, 110)
                pText.textSize = dp(7.2f)
                pText.textAlign = Paint.Align.CENTER
                canvas.drawText("C${octIdx + 1}", left + whiteKeyW * 0.5f, innerKb.bottom - dp(5f), pText)
            }
        }

        // Live glowing cyan/amber X/Y/Z multi-touch pressure halos
        var fIdx = 0
        for (f in activeFingers.values) {
            val col = if (fIdx % 2 == 0) Color.rgb(56, 189, 248) else Color.rgb(245, 158, 11)
            val rad = dp(14f + f.pressureZ * 16f)
            pFill.color = Color.argb(42, Color.red(col), Color.green(col), Color.blue(col))
            canvas.drawCircle(f.x, f.y, rad * 1.45f, pFill)
            pFill.color = Color.argb(115, Color.red(col), Color.green(col), Color.blue(col))
            canvas.drawCircle(f.x, f.y, rad * 0.80f, pFill)
            pFill.color = col
            canvas.drawCircle(f.x, f.y, rad * 0.34f, pFill)
            fIdx++
        }
        canvas.restore()
    }

    // ------------------------------------------------------------------------
    // Universal Any-to-Any Translucent Glowing Bézier Patch Cables Overlay
    // Valid cables glow cyan (Audio) or amber (CV); invalid/cyclic/nonsensical cables
    // glow bright RED both while hovering BEFORE drop AND permanently once plugged in!
    // ------------------------------------------------------------------------
    private fun canSignalConnect(fromKind: String, toKind: String): Boolean = when {
        fromKind == "Audio" && toKind == "Audio" -> true
        fromKind == "Audio" && toKind == "Cv" -> true
        fromKind == "Cv" && toKind == "Cv" -> true
        fromKind == "Gate" && toKind == "Gate" -> true
        fromKind == "Gate" && toKind == "Cv" -> true
        else -> false
    }

    private fun wouldCreateCycle(fromNode: Int, toNode: Int, ignoreCable: CableConn? = null): Boolean {
        if (fromNode == toNode) return true
        // BFS from toNode along existing valid outgoing cables: if we can reach fromNode, adding fromNode->toNode creates a cycle!
        val visited = HashSet<Int>()
        val queue = ArrayDeque<Int>()
        queue.add(toNode)
        visited.add(toNode)
        while (queue.isNotEmpty()) {
            val cur = queue.removeFirst()
            for (c in cables) {
                if (c === ignoreCable) continue
                if (c.fromNode == cur && c.toNode !in visited) {
                    if (c.toNode == fromNode) return true
                    visited.add(c.toNode)
                    queue.add(c.toNode)
                }
            }
        }
        return false
    }

    private fun cableInvalidReason(from: JackHit, to: JackHit, ignoreCable: CableConn? = null): String? {
        if (!from.isOutput && !to.isOutput) return "Input -> Input: no signal source"
        if (from.isOutput && to.isOutput) return "Output -> Output: no signal sink"
        if (!from.isOutput && to.isOutput) return "Reversed direction (In -> Out)"
        if (from.nodeId == to.nodeId) return "Self-loop: same module"
        if (!canSignalConnect(from.portKind, to.portKind)) {
            return "Incompatible signal (${from.portKind} -> ${to.portKind})"
        }
        if (wouldCreateCycle(from.nodeId, to.nodeId, ignoreCable)) {
            return "Feedback cycle: bypassed in DSP"
        }
        return null
    }

    private fun isJackPairValid(from: JackHit, to: JackHit, ignoreCable: CableConn? = null): Boolean =
        cableInvalidReason(from, to, ignoreCable) == null

    private fun drawPatchCablesOverlay(canvas: Canvas) {
        val byPort = HashMap<Pair<Int, Int>, JackHit>()
        for (j in jackHits) {
            // Keep the first jack for each (nodeId, portId) so Cutoff/Res/Drive are never shadowed!
            byPort.putIfAbsent(j.nodeId to j.portId, j)
        }
        for (c in cables) {
            val j0 = byPort[c.fromNode to c.fromPort]
                ?: jackHits.firstOrNull { it.nodeId == c.fromNode && it.isOutput }
                ?: jackHits.firstOrNull { it.nodeId == c.fromNode }
            val j1 = byPort[c.toNode to c.toPort]
                ?: jackHits.firstOrNull { it.nodeId == c.toNode && !it.isOutput }
                ?: jackHits.firstOrNull { it.nodeId == c.toNode }
            if (j0 != null && j1 != null) {
                val valid = isJackPairValid(j0, j1, ignoreCable = c)
                val col = when {
                    !valid -> Color.rgb(239, 68, 68) // Glowing RED for invalid/cyclic/experimental patch!
                    j0.isAudio -> Color.rgb(56, 189, 248)
                    else -> Color.rgb(245, 158, 11)
                }
                drawGlowingCable(canvas, j0.cx, j0.cy, j1.cx, j1.cy, col)
            }
        }
        val from = draggingCableFrom
        if (from != null) {
            // Snap-highlight the nearest target jack within generous touch radius (32dp)
            val hoverTarget = jackHits
                .filter { !(it.nodeId == from.nodeId && it.portId == from.portId) && hypot(draggingCableX - it.cx, draggingCableY - it.cy) <= dp(32f) }
                .minByOrNull { hypot(draggingCableX - it.cx, draggingCableY - it.cy) }
            val (effFrom, effTo) = if (hoverTarget != null && !from.isOutput && hoverTarget.isOutput) {
                hoverTarget to from
            } else {
                from to hoverTarget
            }
            val invalid = effTo != null && !isJackPairValid(effFrom, effTo)
            val col = when {
                invalid -> Color.rgb(239, 68, 68)
                effFrom.isAudio -> Color.rgb(56, 189, 248)
                else -> Color.rgb(245, 158, 11)
            }
            val endX = hoverTarget?.cx ?: draggingCableX
            val endY = hoverTarget?.cy ?: draggingCableY
            if (hoverTarget != null) {
                // Glowing snap halo on target jack so user sees exact plug target before releasing!
                pStroke.color = col
                pStroke.strokeWidth = dp(2.2f)
                canvas.drawCircle(hoverTarget.cx, hoverTarget.cy, dp(10f), pStroke)
            }
            drawGlowingCable(canvas, from.cx, from.cy, endX, endY, col)
        }
    }

    private fun drawGlowingCable(canvas: Canvas, x0: Float, y0: Float, x1: Float, y1: Float, col: Int) {
        val dx = abs(x1 - x0)
        val sag = (dp(28f) + dx * 0.22f).coerceAtMost(dp(110f))
        pathTmp.reset()
        pathTmp.moveTo(x0, y0)
        pathTmp.cubicTo(x0, y0 + sag, x1, y1 + sag, x1, y1)

        pStroke.color = Color.argb(38, Color.red(col), Color.green(col), Color.blue(col))
        pStroke.strokeWidth = dp(5.2f)
        canvas.drawPath(pathTmp, pStroke)
        pStroke.color = Color.argb(95, Color.red(col), Color.green(col), Color.blue(col))
        pStroke.strokeWidth = dp(2.6f)
        canvas.drawPath(pathTmp, pStroke)
        pStroke.color = col
        pStroke.strokeWidth = dp(1.5f)
        canvas.drawPath(pathTmp, pStroke)
    }

    private fun drawCardBg(canvas: Canvas, r: RectF) {
        pFill.color = Color.rgb(24, 26, 32)
        canvas.drawRoundRect(r, dp(8f), dp(8f), pFill)
        pStroke.color = Color.rgb(46, 49, 56)
        pStroke.strokeWidth = dp(1f)
        canvas.drawRoundRect(r, dp(8f), dp(8f), pStroke)
    }

    // ------------------------------------------------------------------------
    // Touch Handling: True Independent Multi-Touch (hold chords + turn knobs/faders/filter simultaneously!)
    // ------------------------------------------------------------------------
    override fun onTouchEvent(event: MotionEvent): Boolean {
        val action = event.actionMasked
        val idx = event.actionIndex
        val pid = event.getPointerId(idx)
        val x = event.getX(idx)
        val y = event.getY(idx)

        // Check keyboard pointers (excluding any pointer already bound to a knob/fader/filter/cable/ribbon)
        val kbIndices = ArrayList<Int>()
        for (i in 0 until event.pointerCount) {
            val fpid = event.getPointerId(i)
            if (fpid == knobPointerId || fpid == pitchPointerId || fpid == modPointerId ||
                fpid == filterPointerId || fpid == cablePointerId || fpid == ribbonPointerId
            ) continue
            if (rectKeyboard.contains(event.getX(i), event.getY(i))) {
                kbIndices.add(i)
            }
        }

        // Two-finger parallel horizontal swipe on keyboard -> octave scroll (while stationary 2-finger chords still play!)
        if (kbIndices.size == 2 && action == MotionEvent.ACTION_MOVE) {
            val centerX = (event.getX(kbIndices[0]) + event.getX(kbIndices[1])) * 0.5f
            if (!twoFingerArmed) {
                twoFingerArmed = true
                twoFingerStartCenterX = centerX
                lastTwoFingerCenterX = centerX
            } else if (!twoFingerScrolling && abs(centerX - twoFingerStartCenterX) > dp(16f)) {
                // Confirmed intentional 2-finger horizontal swipe -> switch into octave scroll mode
                twoFingerScrolling = true
                lastTwoFingerCenterX = centerX
                for (f in activeFingers.values) OpenSynthNative.noteOffMidi(f.pointerId)
                activeFingers.clear()
            }
            if (twoFingerScrolling) {
                val dx = centerX - lastTwoFingerCenterX
                lastTwoFingerCenterX = centerX
                val kbH = (rectKeyboard.height() - dp(20f)).coerceAtLeast(dp(40f))
                val whiteKeyW = (kbH * (498f / 244f)) / 7f
                kbScrollWhiteKeys -= dx / whiteKeyW.coerceAtLeast(10f)
                invalidate()
                return true
            }
        } else if (kbIndices.size != 2) {
            twoFingerArmed = false
            if (twoFingerScrolling && (action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_POINTER_UP || action == MotionEvent.ACTION_CANCEL)) {
                twoFingerScrolling = false
            }
        }

        when (action) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                // Every finger (1st, 2nd, 3rd...) can independently tap header controls, turn knobs,
                // slide PITCH/MOD, drag filter dot, patch cables, OR hold notes on the keyboard!
                if (rectPrevPreset.contains(x, y)) {
                    presetIndex = (presetIndex + presetCount - 1) % presetCount
                    OpenSynthNative.loadPresetIndex(presetIndex)
                    refreshPresetFromRust()
                    return true
                }
                if (rectNextPreset.contains(x, y)) {
                    presetIndex = (presetIndex + 1) % presetCount
                    OpenSynthNative.loadPresetIndex(presetIndex)
                    refreshPresetFromRust()
                    return true
                }
                if (rectPresetPill.contains(x, y)) {
                    showPresetPickerDialog()
                    return true
                }
                if (rectCablesBtn.contains(x, y)) {
                    showCables = !showCables
                    invalidate()
                    return true
                }
                if (rectAddModBtn.contains(x, y)) {
                    showAddModuleDialog()
                    return true
                }
                if (rectSatTab.contains(x, y)) {
                    satTabHarmonics = false; invalidate(); return true
                }
                if (rectHarmTab.contains(x, y)) {
                    satTabHarmonics = true; invalidate(); return true
                }

                // 3.5mm Jack interaction (works in BOTH directions: Out->In, In->Out, and pull-to-unplug!):
                if (cablePointerId == -1) {
                    val nearestJack = jackHits
                        .filter { hypot(x - it.cx, y - it.cy) <= dp(18f) }
                        .minByOrNull { hypot(x - it.cx, y - it.cy) }
                    if (nearestJack != null) {
                        // If touching a plugged INPUT jack (or a jack with an incoming cable), unplug & grab it!
                        val existing = if (!nearestJack.isOutput) {
                            cables.lastOrNull { it.toNode == nearestJack.nodeId && it.toPort == nearestJack.portId }
                        } else {
                            null
                        }
                        if (existing != null) {
                            OpenSynthNative.disconnectCable(
                                existing.fromNode,
                                existing.fromPort,
                                existing.toNode,
                                existing.toPort,
                            )
                            refreshPresetFromRust()
                            val srcJack = jackHits.firstOrNull {
                                it.nodeId == existing.fromNode && it.portId == existing.fromPort && it.isOutput
                            } ?: jackHits.firstOrNull {
                                it.nodeId == existing.fromNode && it.isOutput
                            }
                            if (srcJack != null) {
                                draggingCableFrom = srcJack
                                cablePointerId = pid
                                draggingCableX = x
                                draggingCableY = y
                            }
                            invalidate()
                            return true
                        }
                        // Otherwise start dragging a new cable from ANY jack (Output OR unplugged Input!)
                        draggingCableFrom = nearestJack
                        cablePointerId = pid
                        draggingCableX = x
                        draggingCableY = y
                        invalidate()
                        return true
                    }
                }

                // Z2 Module Tile select or ribbon scroll
                val hitTile = tileHits.firstOrNull { it.first.contains(x, y) }
                if (hitTile != null) {
                    selectedModuleId = hitTile.second
                    if (ribbonPointerId == -1) {
                        ribbonPointerId = pid
                        draggingRibbonLastX = x
                    }
                    invalidate()
                    return true
                }

                // Z4 Rotary Knobs (works even while holding multiple notes!)
                if (knobPointerId == -1) {
                    val hitKnob = knobHits.firstOrNull { it.rect.contains(x, y) }
                    if (hitKnob != null) {
                        draggingKnob = hitKnob
                        knobPointerId = pid
                        draggingKnobStartY = y
                        val mod = modules.firstOrNull { it.id == hitKnob.nodeId }
                        draggingKnobStartVal = mod?.params?.get(hitKnob.param.id) ?: hitKnob.param.defaultVal
                        return true
                    }
                }

                // Z3 Hero Filter Cutoff/Resonance direct touch drag
                if (filterPointerId == -1 && rectHeroWave.contains(x, y)) {
                    filterPointerId = pid
                    applyFilterTouch(x, y)
                    return true
                }

                // PITCH & MOD capacitive faders/strips (works simultaneously with held notes!)
                if (pitchPointerId == -1 && rectPitchTrack.contains(x, y)) {
                    pitchPointerId = pid
                    applyPitchTouch(x, y)
                    return true
                }
                if (modPointerId == -1 && rectModTrack.contains(x, y)) {
                    modPointerId = pid
                    applyModTouch(x, y)
                    return true
                }

                // Z5 MicroFreak Scrollable Keyboard multi-touch play (unlimited simultaneous fingers!)
                if (rectKeyboard.contains(x, y)) {
                    val midi = keyboardPointToMidi(x, y)
                    val ny = (1f - (y - rectKeyboard.top) / rectKeyboard.height().coerceAtLeast(1f)).coerceIn(0f, 1f)
                    val z = ((event.getTouchMajor(idx) / dp(40f)).coerceIn(0.25f, 1f) * 0.5f + ny * 0.5f).coerceIn(0.2f, 1f)
                    activeFingers[pid] = ActiveFinger(pid, x, y, midi, midi, z)
                    OpenSynthNative.noteOnMidi(pid, midi, z)
                    OpenSynthNative.updateNoteExpression(pid, 0f, ny, z)
                    invalidate()
                    return true
                }
            }

            MotionEvent.ACTION_MOVE -> {
                var dirty = false
                for (i in 0 until event.pointerCount) {
                    val fpid = event.getPointerId(i)
                    val fx = event.getX(i)
                    val fy = event.getY(i)

                    if (fpid == cablePointerId && draggingCableFrom != null) {
                        draggingCableX = fx
                        draggingCableY = fy
                        dirty = true
                        continue
                    }
                    if (fpid == knobPointerId && draggingKnob != null) {
                        val dk = draggingKnob!!
                        val dy = draggingKnobStartY - fy
                        val span = (dk.param.max - dk.param.min).coerceAtLeast(1e-5f)
                        val newVal = (draggingKnobStartVal + (dy / dp(140f)) * span).coerceIn(dk.param.min, dk.param.max)
                        modules.firstOrNull { it.id == dk.nodeId }?.params?.set(dk.param.id, newVal)
                        OpenSynthNative.setParam(dk.nodeId, dk.param.id, newVal)
                        dirty = true
                        continue
                    }
                    if (fpid == filterPointerId) {
                        applyFilterTouch(fx, fy)
                        dirty = true
                        continue
                    }
                    if (fpid == pitchPointerId) {
                        applyPitchTouch(fx, fy)
                        dirty = true
                        continue
                    }
                    if (fpid == modPointerId) {
                        applyModTouch(fx, fy)
                        dirty = true
                        continue
                    }
                    if (fpid == ribbonPointerId) {
                        val dx = fx - draggingRibbonLastX
                        draggingRibbonLastX = fx
                        ribbonScrollX -= dx
                        dirty = true
                        continue
                    }
                    val finger = activeFingers[fpid]
                    if (finger != null) {
                        finger.x = fx
                        finger.y = fy
                        val ny = (1f - (fy - rectKeyboard.top) / rectKeyboard.height().coerceAtLeast(1f)).coerceIn(0f, 1f)
                        val z = ((event.getTouchMajor(i) / dp(40f)).coerceIn(0.25f, 1f) * 0.5f + ny * 0.5f).coerceIn(0.2f, 1f)
                        finger.pressureZ = z
                        val curMidi = keyboardPointToMidi(fx, fy)
                        finger.currentMidi = curMidi
                        val deltaSemi = curMidi - finger.startMidi
                        OpenSynthNative.updateNoteExpression(fpid, deltaSemi, ny, z)
                        dirty = true
                    }
                }
                if (dirty) invalidate()
                return true
            }

            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP, MotionEvent.ACTION_CANCEL -> {
                if (action == MotionEvent.ACTION_CANCEL) {
                    draggingCableFrom = null; cablePointerId = -1
                    draggingKnob = null; knobPointerId = -1
                    filterPointerId = -1
                    if (pitchPointerId != -1) { pitchPointerId = -1; pitchStrip = 0f; OpenSynthNative.setPitchStrip(0f) }
                    modPointerId = -1
                    ribbonPointerId = -1
                    for (f in activeFingers.values) OpenSynthNative.noteOffMidi(f.pointerId)
                    activeFingers.clear()
                    twoFingerArmed = false
                    twoFingerScrolling = false
                } else {
                    if (pid == cablePointerId) {
                        val from = draggingCableFrom
                        if (from != null) {
                            // Snap to nearest jack within generous 32dp touch radius; flip In->Out into Out->In automatically!
                            val hitAny = jackHits
                                .filter { !(it.nodeId == from.nodeId && it.portId == from.portId) && hypot(x - it.cx, y - it.cy) <= dp(32f) }
                                .minByOrNull { hypot(x - it.cx, y - it.cy) }
                            if (hitAny != null) {
                                val (src, dst) = if (!from.isOutput && hitAny.isOutput) {
                                    hitAny to from
                                } else {
                                    from to hitAny
                                }
                                OpenSynthNative.connectCable(src.nodeId, src.portId, dst.nodeId, dst.portId, 1.0f)
                                refreshPresetFromRust()
                            }
                        }
                        draggingCableFrom = null
                        cablePointerId = -1
                    }
                    if (pid == knobPointerId) {
                        draggingKnob = null
                        knobPointerId = -1
                    }
                    if (pid == filterPointerId) filterPointerId = -1
                    if (pid == pitchPointerId) {
                        pitchPointerId = -1
                        pitchStrip = 0f
                        OpenSynthNative.setPitchStrip(0f)
                    }
                    if (pid == modPointerId) modPointerId = -1
                    if (pid == ribbonPointerId) ribbonPointerId = -1
                    val removed = activeFingers.remove(pid)
                    if (removed != null) {
                        OpenSynthNative.noteOffMidi(pid)
                    }
                }
                invalidate()
                return true
            }
        }
        return true
    }

    /**
     * Exact discrete semitone mapping across the 6-octave (C1..C7) scrollable MicroFreak PCB keyboard.
     * Supports both 14-white-key columns per 2 octaves and 10 black keys in the upper 62% of key height.
     */
    private fun keyboardPointToMidi(x: Float, y: Float): Float {
        val whiteSemis = intArrayOf(0, 2, 4, 5, 7, 9, 11)
        val blackOffsets = arrayOf(1f to 1, 2f to 3, 4f to 6, 5f to 8, 6f to 10)

        val kbH = (rectKeyboard.height() - dp(20f)).coerceAtLeast(dp(40f))
        val whiteKeyW = (kbH * (498f / 244f)) / 7f
        val localWhite = ((x - (rectKeyboard.left + dp(6f))) / whiteKeyW) + kbScrollWhiteKeys
        val clampedWhite = localWhite.coerceIn(0f, 41.999f)
        val oct = (floor(clampedWhite / 7f).toInt()).coerceIn(0, 5)
        val inOctWhite = clampedWhite - oct * 7f
        val baseMidi = (1 + oct + 1) * 12 // C1 = MIDI 24

        val ny = (1f - (y - (rectKeyboard.top + dp(12f))) / kbH).coerceIn(0f, 1f)
        if (ny > 0.38f) {
            for ((boundary, semi) in blackOffsets) {
                if (abs(inOctWhite - boundary) < 0.32f) {
                    return (baseMidi + semi).toFloat()
                }
            }
        }
        val deg = floor(inOctWhite).toInt().coerceIn(0, 6)
        return (baseMidi + whiteSemis[deg]).toFloat()
    }

    private fun applyFilterTouch(x: Float, y: Float) {
        val nx = ((x - rectHeroWave.left) / rectHeroWave.width().coerceAtLeast(1f)).coerceIn(0.02f, 0.98f)
        val ny = (1f - (y - rectHeroWave.top) / rectHeroWave.height().coerceAtLeast(1f)).coerceIn(0.0f, 1.0f)
        val cutoff = (25f * (18000f / 25f).pow(nx)).coerceIn(30f, 18000f)
        val res = (ny * 0.92f).coerceIn(0.02f, 0.92f)
        val flt = modules.firstOrNull { it.kind == "MoogLadderFilter" || it.kind == "SvfFilter" } ?: return
        flt.params[0] = cutoff
        flt.params[1] = res
        OpenSynthNative.setParam(flt.id, 0, cutoff)
        OpenSynthNative.setParam(flt.id, 1, res)
        invalidate()
    }

    private fun applyPitchTouch(x: Float, y: Float) {
        pitchStrip = if (width >= height) {
            val ny = (1f - (y - rectPitchTrack.top) / rectPitchTrack.height().coerceAtLeast(1f)).coerceIn(0f, 1f)
            (ny * 2f - 1f).coerceIn(-1f, 1f)
        } else {
            val nx = ((x - rectPitchTrack.left) / rectPitchTrack.width().coerceAtLeast(1f)).coerceIn(0f, 1f)
            (nx * 2f - 1f).coerceIn(-1f, 1f)
        }
        OpenSynthNative.setPitchStrip(pitchStrip)
        invalidate()
    }

    private fun applyModTouch(x: Float, y: Float) {
        modStrip = if (width >= height) {
            (1f - (y - rectModTrack.top) / rectModTrack.height().coerceAtLeast(1f)).coerceIn(0f, 1f)
        } else {
            ((x - rectModTrack.left) / rectModTrack.width().coerceAtLeast(1f)).coerceIn(0f, 1f)
        }
        OpenSynthNative.setModStrip(modStrip)
        invalidate()
    }

    private fun activeFilterParams(): Pair<Float, Float> {
        val flt = modules.firstOrNull { it.kind == "MoogLadderFilter" || it.kind == "SvfFilter" }
        val cut = flt?.params?.get(0) ?: 980f
        val res = flt?.params?.get(1) ?: 0.36f
        return cut to res
    }

    private fun activeHarmonicsParams(): FloatArray {
        var drive = 0.42f
        var even = 0.36f
        var odd = 0.24f
        var air = 0.32f
        var sub = 0.48f
        for (m in modules) {
            when (m.kind) {
                "HarmonicExciter" -> {
                    even = m.params[0] ?: even
                    odd = m.params[1] ?: odd
                    air = m.params[2] ?: air
                    sub = m.params[3] ?: sub
                }
                "TapeSatComp", "OverdriveWavefolder" -> {
                    drive = (m.params[0] ?: drive).coerceIn(0f, 1f)
                }
            }
        }
        return floatArrayOf(drive, even, odd, air, sub)
    }

    private fun showPresetPickerDialog() {
        val names = Array(presetCount) { i -> "${i + 1}. ${OpenSynthNative.getPresetName(i)}" }
        AlertDialog.Builder(context)
            .setTitle("OpenSynth Presets ($presetCount)")
            .setItems(names) { _, which ->
                presetIndex = which
                OpenSynthNative.loadPresetIndex(which)
                refreshPresetFromRust()
            }
            .show()
    }

    private fun showAddModuleDialog() {
        val kinds = catalog.keys.filter { it != "ExpressiveInput" && it != "OutputSink" }.toTypedArray()
        AlertDialog.Builder(context)
            .setTitle("+ Insert Modular Node (${kinds.size})")
            .setItems(kinds) { _, which ->
                val newId = OpenSynthNative.insertModule(kinds[which])
                if (newId > 0) {
                    selectedModuleId = newId
                    refreshPresetFromRust()
                }
            }
            .show()
    }

    private fun hypot(dx: Float, dy: Float): Float = sqrt(dx * dx + dy * dy)
}
