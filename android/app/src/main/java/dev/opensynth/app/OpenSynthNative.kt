package dev.opensynth.app

object OpenSynthNative {
    init {
        System.loadLibrary("opensynth_android")
    }

    external fun initAudio(): Boolean
    external fun stopAudio()
    external fun loadPresetJson(json: String): Boolean
    external fun noteTouchDown(
        pointerId: Int,
        xNorm: Float,
        yNorm: Float,
        touchMajorPx: Float,
        sizeNorm: Float,
        pressureRaw: Float,
    )
    external fun noteTouchMove(
        pointerId: Int,
        xNorm: Float,
        yNorm: Float,
        touchMajorPx: Float,
        sizeNorm: Float,
        pressureRaw: Float,
    )
    external fun noteTouchUp(pointerId: Int)
    external fun setParam(nodeId: Int, paramId: Int, value: Float)
}
