package dev.opensynth.app

import android.app.Activity
import android.os.Bundle
import android.view.View
import android.view.WindowManager

/**
 * Adaptive Landscape + Portrait Android host activity for OpenSynth's OmniFX Obsidian Studio UI.
 * Hosts the full-screen hardware-accelerated `OmniFxStudioView` wired directly via JNI to
 * `opensynth-core` (`#![no_std]` zero-alloc DSP) and Google Oboe low-latency stereo audio.
 */
class MainActivity : Activity() {
    private lateinit var studioView: OmniFxStudioView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        studioView = OmniFxStudioView(this)
        setContentView(studioView)
        enableImmersiveMode()
    }

    override fun onResume() {
        super.onResume()
        enableImmersiveMode()
        OpenSynthNative.initAudio()
        studioView.refreshPresetFromRust()
    }

    override fun onPause() {
        OpenSynthNative.stopAudio()
        super.onPause()
    }

    @Suppress("DEPRECATION")
    private fun enableImmersiveMode() {
        window.decorView.systemUiVisibility = (
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                or View.SYSTEM_UI_FLAG_FULLSCREEN
                or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                or View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        )
    }
}
