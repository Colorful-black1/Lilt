package dev.lilt.player.library

import org.junit.Assert.assertEquals
import org.junit.Test

class PlayerR1LogicTest {
    @Test
    fun flacMimeMapsToFlac() {
        assertEquals("FLAC", shortAudioFormatLabel("audio/flac", "a.mp3"))
        assertEquals("FLAC", shortAudioFormatLabel("audio/x-flac", "a.bin"))
    }

    @Test
    fun mpegMimeMapsToMp3() {
        assertEquals("MP3", shortAudioFormatLabel("audio/mpeg", "a.flac"))
        assertEquals("MP3", shortAudioFormatLabel("audio/mp3", "a.bin"))
    }

    @Test
    fun mp4AndM4aMimesMapToM4a() {
        assertEquals("M4A", shortAudioFormatLabel("audio/mp4"))
        assertEquals("M4A", shortAudioFormatLabel("audio/m4a"))
        assertEquals("M4A", shortAudioFormatLabel("audio/x-m4a"))
    }

    @Test
    fun aacMimeMapsToAac() {
        assertEquals("AAC", shortAudioFormatLabel("audio/aac"))
    }

    @Test
    fun wavOggAndOpusMimesMapToTheirTags() {
        assertEquals("WAV", shortAudioFormatLabel("audio/wav"))
        assertEquals("WAV", shortAudioFormatLabel("audio/x-wav"))
        assertEquals("WAV", shortAudioFormatLabel("audio/wave"))
        assertEquals("OGG", shortAudioFormatLabel("audio/ogg"))
        assertEquals("OGG", shortAudioFormatLabel("application/ogg"))
        assertEquals("OPUS", shortAudioFormatLabel("audio/opus"))
    }

    @Test
    fun mimeParametersAndCaseAreIgnored() {
        assertEquals("FLAC", shortAudioFormatLabel("Audio/FLAC; codecs=flac"))
        assertEquals("MP3", shortAudioFormatLabel(" audio/mpeg ;"))
    }

    @Test
    fun unknownMimeFallsBackToFileExtension() {
        assertEquals("MP3", shortAudioFormatLabel("application/octet-stream", "song.mp3"))
        assertEquals("M4A", shortAudioFormatLabel("application/octet-stream", "song.m4a"))
        assertEquals("OGG", shortAudioFormatLabel("audio/x-unknown", "song.ogg"))
    }

    @Test
    fun nullMimeFallsBackToWavFromFilename() {
        assertEquals("WAV", shortAudioFormatLabel(null, "field-recording.wav"))
    }

    @Test
    fun invalidOrMissingExtensionFallsBackToAudio() {
        assertEquals("AUDIO", shortAudioFormatLabel(null, "no_extension"))
        assertEquals("AUDIO", shortAudioFormatLabel("application/octet-stream", ""))
        assertEquals("AUDIO", shortAudioFormatLabel("audio/x-unknown", "track.a"))
        assertEquals("AUDIO", shortAudioFormatLabel("", "track.12345"))
    }

    @Test
    fun centeredTripletMiddleReturnsNeighbours() {
        val lines = listOf("zero", "one", "two", "three")
        assertEquals(Triple("zero", "one", "two"), centeredTriplet(lines, 1))
        assertEquals(Triple("one", "two", "three"), centeredTriplet(lines, 2))
    }

    @Test
    fun centeredTripletFirstHasEmptyPrevious() {
        val lines = listOf("zero", "one", "two")
        assertEquals(Triple("", "zero", "one"), centeredTriplet(lines, 0))
    }

    @Test
    fun centeredTripletLastHasEmptyNext() {
        val lines = listOf("zero", "one", "two")
        assertEquals(Triple("one", "two", ""), centeredTriplet(lines, 2))
    }

    @Test
    fun centeredTripletMinusOneUsesFirstLine() {
        val lines = listOf("first", "second")
        assertEquals(Triple("", "first", "second"), centeredTriplet(lines, -1))
    }

    @Test
    fun centeredTripletEmptyListReturnsEmptyTriple() {
        assertEquals(Triple("", "", ""), centeredTriplet(emptyList(), 0))
        assertEquals(Triple("", "", ""), centeredTriplet(emptyList(), -1))
    }

    @Test
    fun previewCellTextUsesNonBreakingSpaceForBlank() {
        assertEquals("\u00A0", previewCellText(""))
        assertEquals("\u00A0", previewCellText("   "))
        assertEquals("lyric line", previewCellText("lyric line"))
    }
}
