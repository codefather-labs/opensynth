package dev.opensynth.app

object OpenSynthNative {
    init {
        System.loadLibrary("c++_shared")
        System.loadLibrary("opensynth_android")
    }

    external fun initAudio(): Boolean
    external fun stopAudio()

    external fun getPresetCount(): Int
    external fun getPresetName(index: Int): String
    external fun loadPresetIndex(index: Int): Boolean
    external fun loadPresetJson(json: String): Boolean
    external fun getCurrentPresetJson(): String
    external fun getModuleCatalogJson(): String

    external fun insertModule(kindName: String): Int
    external fun removeModule(nodeId: Int): Boolean
    external fun connectCable(
        fromNode: Int,
        fromPort: Int,
        toNode: Int,
        toPort: Int,
        amount: Float,
    ): Boolean
    external fun disconnectCable(
        fromNode: Int,
        fromPort: Int,
        toNode: Int,
        toPort: Int,
    ): Boolean

    external fun setParam(nodeId: Int, paramId: Int, value: Float)
    external fun setMacro(macroIdx: Int, normalized: Float): Boolean
    external fun setMasterReverb(mix: Float, decay: Float, damping: Float)

    external fun noteOnMidi(noteId: Int, midiNote: Float, velocity: Float)
    external fun updateNoteExpression(
        noteId: Int,
        pitchBendSemi: Float,
        slideY: Float,
        pressureZ: Float,
    )
    external fun noteOffMidi(noteId: Int)
    external fun setPitchStrip(value: Float)
    external fun setModStrip(value: Float)
    external fun panicAllNotesOff()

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

    external fun copyScopeSamples(dst: FloatArray): Int
    external fun getMeterLevels(dst: FloatArray)
}
