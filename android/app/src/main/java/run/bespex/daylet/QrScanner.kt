package run.bespex.daylet

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.MultiFormatReader
import com.google.zxing.NotFoundException
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.common.HybridBinarizer
import java.util.concurrent.Executors

/**
 * A square camera view that reads QR codes with ZXing, as in Tasqlet: CameraX for the picture, decoding on
 * the phone, nothing leaves it. [onText] gets each text read; the same text is not repeated.
 */
@Composable
fun QrScanner(modifier: Modifier, onText: (String) -> Unit) {
    val context = LocalContext.current
    var allowed by remember {
        mutableStateOf(ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED)
    }
    var refused by remember { mutableStateOf(false) }
    var cameraFailed by remember { mutableStateOf(false) }
    val ask = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        allowed = it
        refused = !it
    }
    LaunchedEffect(Unit) { if (!allowed) ask.launch(Manifest.permission.CAMERA) }
    val shape = RoundedCornerShape(28.dp)
    Box(
        modifier.fillMaxWidth().aspectRatio(1f).clip(shape).background(Color.Black)
            .border(1.dp, dl.line, shape),
        contentAlignment = Alignment.Center,
    ) {
        if (allowed && !cameraFailed) {
            Camera(onText, onError = { cameraFailed = true })
            // A frame to aim with.
            Box(Modifier.fillMaxSize().padding(48.dp).border(2.dp, Color.White.copy(alpha = 0.7f), RoundedCornerShape(20.dp)))
        } else {
            Column(horizontalAlignment = Alignment.CenterHorizontally, modifier = Modifier.padding(24.dp)) {
                Text(
                    when {
                        cameraFailed -> "Die Kamera lässt sich hier nicht öffnen. Tippe den Zugang stattdessen ein."
                        refused -> "Ohne Kamera geht es nicht mit dem Code. Erlaube sie in den App-Einstellungen oder tippe den Zugang ein."
                        else -> "Für den Code braucht Daylet die Kamera."
                    },
                    color = Color.White, fontSize = 16.sp, textAlign = TextAlign.Center,
                )
            }
        }
    }
}

@Composable
private fun Camera(onText: (String) -> Unit, onError: () -> Unit) {
    val context = LocalContext.current
    val owner = LocalLifecycleOwner.current
    val latest by rememberUpdatedState(onText)
    val latestError by rememberUpdatedState(onError)
    val view = remember { PreviewView(context).apply { scaleType = PreviewView.ScaleType.FILL_CENTER } }
    DisposableEffect(owner) {
        val worker = Executors.newSingleThreadExecutor()
        val future = ProcessCameraProvider.getInstance(context)
        val reader = MultiFormatReader().apply {
            setHints(mapOf(DecodeHintType.POSSIBLE_FORMATS to listOf(BarcodeFormat.QR_CODE)))
        }
        var last: String? = null
        future.addListener({
            try {
                val provider = future.get()
                val selector = when {
                    provider.hasCamera(CameraSelector.DEFAULT_BACK_CAMERA) -> CameraSelector.DEFAULT_BACK_CAMERA
                    provider.hasCamera(CameraSelector.DEFAULT_FRONT_CAMERA) -> CameraSelector.DEFAULT_FRONT_CAMERA
                    else -> {
                        latestError()
                        return@addListener
                    }
                }
                val preview = Preview.Builder().build().also { it.surfaceProvider = view.surfaceProvider }
                val analysis = ImageAnalysis.Builder()
                    .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                    .build()
                analysis.setAnalyzer(worker) { image ->
                    try {
                        // The luminance plane is all a QR code needs. Some devices omit trailing
                        // stride padding on the last row, so size the buffer for rowStride * height.
                        val plane = image.planes[0]
                        val remaining = plane.buffer.remaining()
                        val needed = plane.rowStride * image.height
                        val bytes = ByteArray(maxOf(remaining, needed))
                        plane.buffer.get(bytes, 0, remaining)
                        val source = PlanarYUVLuminanceSource(
                            bytes, plane.rowStride, image.height, 0, 0, image.width, image.height, false,
                        )
                        val text = reader.decodeWithState(BinaryBitmap(HybridBinarizer(source))).text
                        if (text != last) {
                            last = text
                            ContextCompat.getMainExecutor(context).execute { latest(text) }
                        }
                    } catch (_: NotFoundException) {
                    } catch (_: Exception) {
                    } finally {
                        reader.reset()
                        image.close()
                    }
                }
                provider.unbindAll()
                provider.bindToLifecycle(owner, selector, preview, analysis)
            } catch (_: Exception) {
                latestError()
            }
        }, ContextCompat.getMainExecutor(context))
        onDispose {
            runCatching { future.get().unbindAll() }
            worker.shutdown()
        }
    }
    AndroidView({ view }, Modifier.fillMaxSize())
}
