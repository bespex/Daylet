package run.bespex.daylet

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels

class MainActivity : ComponentActivity() {
    private val model: DayletModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        // once: neither after turning the phone nor when called back from the recent apps
        val again = intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
        if (savedInstanceState == null && !again) show(intent)
        setContent { DayletTheme { App(model) } }
    }

    override fun onStop() {
        super.onStop()
        // what was deleted is deleted once Daylet is left, its undo is out of sight
        model.settle()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        show(intent)
    }

    /** A tap on a reminder leads to the day of the event. */
    private fun show(intent: Intent) {
        if (intent.getBooleanExtra(DayletWidget.EXTRA_NEW_EVENT, false)) {
            model.open(java.time.LocalDate.now().toString(), null)
            model.newEvent()
            return
        }
        val date = intent.getStringExtra(Reminders.EXTRA_DATE) ?: return
        model.open(date, intent.getStringExtra(Reminders.EXTRA_UID))
    }
}
