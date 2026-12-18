package dev.lilt.player.benchmark

import androidx.benchmark.macro.CompilationMode
import androidx.benchmark.macro.FrameTimingMetric
import androidx.benchmark.macro.StartupMode
import androidx.benchmark.macro.junit4.MacrobenchmarkRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.uiautomator.By
import androidx.test.uiautomator.Until
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

private const val TARGET_PACKAGE = "dev.lilt.player"

/**
 * Frame timing scenarios for the main scrolling surfaces. Uses the profileable
 * `benchmark` build type so results reflect release-like ART behaviour.
 */
@RunWith(AndroidJUnit4::class)
class FrameTimingBenchmarks {
    @get:Rule
    val rule = MacrobenchmarkRule()

    @Test
    fun scrollLibraryList() = rule.measureRepeated(
        packageName = TARGET_PACKAGE,
        metrics = listOf(FrameTimingMetric()),
        iterations = 5,
        startupMode = StartupMode.WARM,
        compilationMode = CompilationMode.DEFAULT,
        setupBlock = {
            pressHome()
            startActivityAndWait()
            device.wait(Until.hasObject(By.pkg(TARGET_PACKAGE).depth(0)), 5_000)
            // Open the library section from the home quick entries when present.
            device.findObject(By.textContains("Library"))?.click()
            device.findObject(By.textContains("曲库"))?.click()
            device.waitForIdle()
        },
    ) {
        val width = device.displayWidth
        val height = device.displayHeight
        repeat(4) {
            device.swipe(width / 2, (height * 0.78f).toInt(), width / 2, (height * 0.25f).toInt(), 12)
            device.swipe(width / 2, (height * 0.25f).toInt(), width / 2, (height * 0.78f).toInt(), 12)
        }
    }

    @Test
    fun scrollSettings() = rule.measureRepeated(
        packageName = TARGET_PACKAGE,
        metrics = listOf(FrameTimingMetric()),
        iterations = 5,
        startupMode = StartupMode.WARM,
        compilationMode = CompilationMode.DEFAULT,
        setupBlock = {
            pressHome()
            startActivityAndWait()
            device.wait(Until.hasObject(By.pkg(TARGET_PACKAGE).depth(0)), 5_000)
            device.findObject(By.textContains("Settings"))?.click()
            device.findObject(By.textContains("设置"))?.click()
            device.waitForIdle()
        },
    ) {
        val width = device.displayWidth
        val height = device.displayHeight
        repeat(3) {
            device.swipe(width / 2, (height * 0.78f).toInt(), width / 2, (height * 0.25f).toInt(), 12)
            device.swipe(width / 2, (height * 0.25f).toInt(), width / 2, (height * 0.78f).toInt(), 12)
        }
    }
}
