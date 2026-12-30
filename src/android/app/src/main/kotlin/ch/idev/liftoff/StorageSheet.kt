package ch.idev.liftoff

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

private class Move(val from: ModelFolder, val to: ModelFolder, val count: Int)

/** Where the models and airfoils of the user are. */
@Composable
fun StorageSheet(session: Session, close: () -> Unit) {
    val storage = session.storage
    val picker = rememberFilePicker()
    val scope = rememberCoroutineScope()
    var isBusy by remember { mutableStateOf(false) }
    var question by remember { mutableStateOf<Move?>(null) }
    var problem by remember { mutableStateOf<String?>(null) }

    fun run(action: suspend () -> Unit) {
        if (isBusy) return
        isBusy = true
        scope.launch {
            try {
                action()
            } catch (reason: Exception) {
                problem = reason.explanation
            } finally {
                isBusy = false
            }
        }
    }

    suspend fun choose(place: Storage.Place) {
        val before = storage.folder
        val count = session.shelf.models?.size ?: 0
        if (place == Storage.Place.DEVICE) storage.changeToDevice() else storage.change(picker.pickFolder() ?: return)
        session.shelf.refresh()
        val folder = storage.folder
        if (before != null && folder != null && before.root.key != folder.root.key && count > 0) question = Move(before, folder, count)
    }

    suspend fun move(question: Move) {
        val left = inBackground { question.from.moveModels(question.to) }
        session.shelf.refresh()
        if (left.isNotEmpty()) problem = t("These models stayed in the old place: %@", left.joinToString())
    }

    SheetStack(t("Storage"), close) { modifier ->
        Box(modifier) {
            Cards(Modifier.fillMaxSize()) {
                CardSection(
                    t("Where are your models and airfoils?"),
                    t("Everything also works without the internet. Liftoff itself never sends your models anywhere. Not every storage app lets Liftoff choose a folder. Then it is missing in the selection."),
                ) {
                    row {
                        PlaceRow(t("Only This Device"), t("In the Files app under “Liftoff”"), storage.place == Storage.Place.DEVICE) {
                            if (storage.place != Storage.Place.DEVICE) run { choose(Storage.Place.DEVICE) }
                        }
                    }
                    row {
                        val name = storage.folder?.root?.name.takeIf { storage.place == Storage.Place.FOLDER && !storage.isMissing }
                        val note = if (name == null) t("For example on a memory card or in a storage app") else t("Folder “%@”", name)
                        PlaceRow(t("Another Folder…"), note, storage.place == Storage.Place.FOLDER) { run { choose(Storage.Place.FOLDER) } }
                    }
                }
                if (storage.isMissing) ProblemRow(t("Liftoff cannot reach the chosen storage. Until it is back, new models stay on this device."))
                CardSection(t("On the computer"), t("Choose the same folder in Liftoff on the computer, in the settings under “Storage”. Then both have the same models."))
            }
            if (isBusy) CircularProgressIndicator(Modifier.align(Alignment.Center))
        }
    }
    question?.let { move ->
        Message(
            t("There are models in the old place: %lld. If you leave them there, they no longer appear in the list.", move.count),
            t("Take your models along?"),
            Answer(t("Move")) { run { move(move) } },
            refusal = t("Leave Them There"),
        ) { question = null }
    }
    problem?.let { Message(it) { problem = null } }
}

@Composable
private fun PlaceRow(name: String, note: String, isChosen: Boolean, choose: () -> Unit) {
    Row(Modifier.fillMaxWidth().selectable(isChosen, role = Role.RadioButton, onClick = choose).padding(vertical = 6.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        Column(Modifier.weight(1f), Arrangement.spacedBy(2.dp)) {
            Text(name, fontWeight = FontWeight.Medium)
            Note(note)
        }
        if (isChosen) Icon(Icons.check, null, Modifier.size(20.dp), tint = palette.accent)
    }
}
