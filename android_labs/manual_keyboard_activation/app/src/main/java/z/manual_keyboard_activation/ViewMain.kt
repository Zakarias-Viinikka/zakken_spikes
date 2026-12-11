package z.manual_keyboard_activation

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
/*
var layout by remember { mutableStateOf<TextLayoutResult?>(null) }

Text(
    text = text,
    onTextLayout = { layout = it },
    modifier = Modifier.pointerInput(Unit) {
        detectTapGestures { pos ->
            Log.d("tag", layout?.getOffsetForPosition(pos).toString())
        }
    }
)*/
@Composable
fun ViewMain(modifier: Modifier = Modifier) {
    var hiddenText by remember { mutableStateOf("") }

    var textboxes by remember {
        mutableStateOf(
            List(5) {
                i -> TextAreaData(id = i.toInt(), text = "")
            }
        )
    }
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color.White)
    ) {
        //Hidden text area
        OutlinedTextField(
            value = hiddenText,
            onValueChange = { hiddenText = it},
            singleLine = false,
            minLines = 3
        )
        //Actual text area
        LazyColumn() {
            items(textboxes, key = {it.id}) {textbox ->
                Text(text = textbox.text)
            }
        }
    }
}

data class TextAreaData (
    val id: Int,
    val text: String,
)
