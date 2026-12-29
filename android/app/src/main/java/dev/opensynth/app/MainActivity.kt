package dev.opensynth.app

import android.app.Activity
import android.os.Bundle
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout

/**
 * Standalone Android host activity for OpenSynth with live 1-tap 6-skin switcher
 * above the full-width MicroFreakTouchSurface.
 */
class MainActivity : Activity() {
    private lateinit var touchSurface: MicroFreakTouchSurface
    private lateinit var skinBar: LinearLayout

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            layoutParams = ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT,
            )
        }

        skinBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(12, 8, 12, 8)
        }

        touchSurface = MicroFreakTouchSurface(this).apply {
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                0,
                1f,
            )
        }

        for (skinOption in OpenSynthSkin.values()) {
            val btn = Button(this).apply {
                text = skinOption.label
                textSize = 11f
                setOnClickListener {
                    touchSurface.skin = skinOption
                    skinBar.setBackgroundColor(skinOption.bgColor)
                }
            }
            skinBar.addView(btn)
        }
        skinBar.setBackgroundColor(touchSurface.skin.bgColor)

        root.addView(skinBar)
        root.addView(touchSurface)
        setContentView(root)
    }

    override fun onResume() {
        super.onResume()
        OpenSynthNative.initAudio()
    }

    override fun onPause() {
        OpenSynthNative.stopAudio()
        super.onPause()
    }
}
