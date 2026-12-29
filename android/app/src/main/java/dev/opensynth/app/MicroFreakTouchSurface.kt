package dev.opensynth.app

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
import android.util.AttributeSet
import android.view.MotionEvent
import android.view.View

/**
 * Multi-skin MicroFreak-style capacitive multi-touch surface for Android.
 * Reads per-pointer X (pitch/slide), Y (timbre), and contact area (touchMajor / size / pressure)
 * directly from Android MotionEvent and streams into opensynth-core via JNI.
 */
class MicroFreakTouchSurface @JvmOverloads constructor(
    context: Context,
    attrs: AttributeSet? = null,
) : View(context, attrs) {

    private data class ActiveFinger(val x: Float, val y: Float, val major: Float)
    private val fingers = LinkedHashMap<Int, ActiveFinger>()

    var skin: OpenSynthSkin = OpenSynthSkin.OMNIFX_OBSIDIAN
        set(value) {
            field = value
            applySkinColors(value)
            invalidate()
        }

    private val keyboardBitmap: Bitmap? by lazy {
        BitmapFactory.decodeResource(resources, R.drawable.microfreak_keyboard)
    }
    private val bitmapPaint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)

    private val gridPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { strokeWidth = 2f }
    private val keyPadPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val touchPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val touchRingPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = 3f
    }

    init {
        applySkinColors(skin)
    }

    private fun applySkinColors(s: OpenSynthSkin) {
        gridPaint.color = s.gridColor
        keyPadPaint.color = s.keyPadColor
        touchPaint.color = s.touchFillColor
        touchRingPaint.color = s.touchRingColor
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        val w = width.coerceAtLeast(1).toFloat()
        val h = height.coerceAtLeast(1).toFloat()
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                val idx = event.actionIndex
                val pid = event.getPointerId(idx)
                val x = (event.getX(idx) / w).coerceIn(0f, 1f)
                val y = (1f - event.getY(idx) / h).coerceIn(0f, 1f)
                val major = event.getTouchMajor(idx)
                val size = event.getSize(idx)
                val press = event.getPressure(idx)
                fingers[pid] = ActiveFinger(event.getX(idx), event.getY(idx), major.coerceAtLeast(28f))
                OpenSynthNative.noteTouchDown(pid, x, y, major, size, press)
                invalidate()
            }
            MotionEvent.ACTION_MOVE -> {
                for (idx in 0 until event.pointerCount) {
                    val pid = event.getPointerId(idx)
                    val x = (event.getX(idx) / w).coerceIn(0f, 1f)
                    val y = (1f - event.getY(idx) / h).coerceIn(0f, 1f)
                    val major = event.getTouchMajor(idx)
                    val size = event.getSize(idx)
                    val press = event.getPressure(idx)
                    fingers[pid] = ActiveFinger(event.getX(idx), event.getY(idx), major.coerceAtLeast(28f))
                    OpenSynthNative.noteTouchMove(pid, x, y, major, size, press)
                }
                invalidate()
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                val idx = event.actionIndex
                val pid = event.getPointerId(idx)
                fingers.remove(pid)
                OpenSynthNative.noteTouchUp(pid)
                invalidate()
            }
            MotionEvent.ACTION_CANCEL -> {
                for (pid in fingers.keys.toList()) {
                    OpenSynthNative.noteTouchUp(pid)
                }
                fingers.clear()
                invalidate()
            }
        }
        return true
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        canvas.drawColor(skin.bgColor)
        val bmp = if (skin == OpenSynthSkin.OMNIFX_OBSIDIAN) keyboardBitmap else null
        if (bmp != null) {
            // Preserve exact 1:1 natural aspect ratio (1064x320 = 3.325) centered on canvas
            val pad = 16f
            val availW = (width - pad * 2f).coerceAtLeast(1f)
            val availH = (height - pad * 2f).coerceAtLeast(1f)
            val natAr = bmp.width.toFloat() / bmp.height.toFloat()
            val drawW: Float
            val drawH: Float
            if (availW / availH > natAr) {
                drawH = availH
                drawW = availH * natAr
            } else {
                drawW = availW
                drawH = availW / natAr
            }
            val left = ((width - drawW) * 0.5f).toInt()
            val top = ((height - drawH) * 0.5f).toInt()
            val dst = Rect(left, top, left + drawW.toInt(), top + drawH.toInt())
            canvas.drawBitmap(bmp, null, dst, bitmapPaint)
        } else {
            val step = width.toFloat() / 25f
            for (k in 0 until 25) {
                val left = k * step + 3f
                val right = (k + 1) * step - 3f
                canvas.drawRect(left, 12f, right, height.toFloat() - 12f, keyPadPaint)
                if (k > 0) {
                    canvas.drawLine(k * step, 0f, k * step, height.toFloat(), gridPaint)
                }
            }
        }
        for (f in fingers.values) {
            val r = f.major * 0.75f
            canvas.drawCircle(f.x, f.y, r, touchPaint)
            canvas.drawCircle(f.x, f.y, r, touchRingPaint)
        }
    }
}
