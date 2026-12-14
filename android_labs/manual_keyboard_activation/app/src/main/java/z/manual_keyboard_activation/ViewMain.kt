package z.manual_keyboard_activation

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Job
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/**
 * Android side of manual_keyboard_activation.
 *
 * The web example is one click handler on the container that hit-tests the
 * click: if it lands on a .textbox, that box becomes the selected one, the
 * click's offset inside the text becomes the cursor placement, and input
 * toggles; if it lands anywhere else, input goes off. The delayed decision is
 * the point of the 200 ms timer there.
 *
 * Android has no bubbling DOM event to hit-test, so the same three decisions
 * are made here: one tap detector on the container, bounds recorded per box to
 * find which one was tapped, and TextLayoutResult.getOffsetForPosition for the
 * cursor. The 200 ms delay and the rule that a double tap does nothing are both
 * written out in the gesture handler; Compose's detectTapGestures cannot express
 * a 200 ms window.
 *
 * Input itself: there is exactly one text field and it is the only thing that
 * can receive input. It is never focused by a tap on it — the pointer is
 * consumed in the Initial pass, so the field cannot take focus on its own and
 * `receivingInput` stays the only thing that decides whether the keyboard is up.
 */

/** What one textbox knows about itself. Only [content] is read in composition. */
@Stable
private class TextBox(val id: Int) {
    var content by mutableStateOf("")

    // Written from layout, read from the tap handler: plain fields, so a scroll
    // does not invalidate composition once per box per frame.
    var tapBounds: Rect = Rect.Zero
    var textBounds: Rect = Rect.Zero
    var textLayout: TextLayoutResult? = null
}

/** Layout writes, the tap handler reads. No state, no recomposition. */
private class CoordinatesHolder {
    var value: LayoutCoordinates? = null
}

@OptIn(ExperimentalComposeUiApi::class)
@Composable
fun ViewMain(modifier: Modifier = Modifier) {
    val boxes = remember { List(5) { TextBox(it) } }

    val containerCoordinates = remember { CoordinatesHolder() }
    val focusRequester = remember { FocusRequester() }
    val focusManager = LocalFocusManager.current
    val keyboard = LocalSoftwareKeyboardController.current

    var input by remember { mutableStateOf("") }
    var receivingInput by remember { mutableStateOf(false) }
    var selectedBox by remember { mutableIntStateOf(0) }
    var cursorPlacement by remember { mutableIntStateOf(0) }

    /**
     * The one place the keyboard is turned on or off. Turning it on means the
     * field takes focus, which is what brings the IME up; turning it off means
     * nothing holds focus, so typing goes nowhere.
     */
    fun setReceivingInput(on: Boolean) {
        receivingInput = on
        if (on) {
            focusRequester.requestFocus()
        } else {
            focusManager.clearFocus()
            keyboard?.hide()
        }
    }

    /** The decision the web example makes in its timer callback. */
    fun tapLandedAt(root: Offset) {
        val hit = boxes.firstOrNull { it.tapBounds.contains(root) }
        if (hit == null) {
            // Not a textbox: input goes off, whatever it was before.
            setReceivingInput(false)
            return
        }
        // Read before writing. Comparing against selectedBox after assigning it
        // compares hit.id with itself, so every tap would read as "same box" and
        // close the keyboard.
        val sameBox = receivingInput && hit.id == selectedBox
        selectedBox = hit.id
        val insideTheText = root - hit.textBounds.topLeft
        cursorPlacement = hit.textLayout?.getOffsetForPosition(insideTheText) ?: 0
        // Tapping the box that already has input turns it off; tapping any other
        // box moves the cursor there and leaves input on. The web example toggles
        // on every tap, so a second box closes the keyboard mid-selection.
        setReceivingInput(!sameBox)
    }

    Box(
        modifier = modifier
            .fillMaxSize()
            .background(Color.White)
            .onGloballyPositioned { containerCoordinates.value = it }
            .pointerInput(Unit) {
                // The web example decides 200 ms after the click, and a second
                // click inside that window cancels the first one so that a double
                // tap does nothing at all. detectTapGestures can only use the
                // platform's ~300 ms window for that, so both halves are written
                // out here.
                //
                // A pending decision is a launched job. A tap that arrives while
                // one is still pending cancels it and does nothing itself, which
                // is the double-tap rule.
                coroutineScope {
                    var pending: Job? = null
                    awaitEachGesture {
                        awaitFirstDown(requireUnconsumed = false)
                        val isSecondTap = pending?.isActive == true
                        if (isSecondTap) {
                            pending?.cancel()
                            pending = null
                        }
                        val up = waitForUpOrCancellation() ?: return@awaitEachGesture
                        if (isSecondTap) return@awaitEachGesture
                        val at = up.position
                        pending = launch {
                            delay(200)
                            val coordinates = containerCoordinates.value
                            if (coordinates != null && coordinates.isAttached) {
                                tapLandedAt(coordinates.localToRoot(at))
                            }
                        }
                    }
                }
            }
    ) {
        Column(modifier = Modifier.fillMaxSize().padding(16.dp)) {
            Text(text = "Hidden textbox receiving input", color = Color.Black, fontSize = 16.sp)
            Spacer(Modifier.height(4.dp))
            BasicTextField(
                value = input,
                onValueChange = { input = it },
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 100.dp)
                    .border(1.dp, Color.Black)
                    .padding(8.dp)
                    // Swallow every pointer event this field sees, in the Initial
                    // pass so it happens before the field's own handlers. A tap
                    // on the field therefore cannot focus it: the toggle is the
                    // only thing that decides whether the keyboard is up.
                    .pointerInput(Unit) {
                        awaitPointerEventScope {
                            while (true) {
                                val event = awaitPointerEvent(PointerEventPass.Initial)
                                event.changes.forEach { it.consume() }
                            }
                        }
                    }
                    .focusRequester(focusRequester),
                textStyle = TextStyle(fontSize = 16.sp, color = Color.Black),
                cursorBrush = SolidColor(Color.Black),
            )

            Spacer(Modifier.height(8.dp))
            Box(
                modifier = Modifier
                    .size(50.dp)
                    .align(Alignment.CenterHorizontally)
                    .background(if (receivingInput) Color(0xFF2E7D32) else Color(0xFFC62828))
            )

            Spacer(Modifier.height(8.dp))
            Text(text = "Info", color = Color.Black, fontSize = 16.sp)
            Text(text = "Cursor placement: $cursorPlacement", color = Color.Black)
            Text(text = "Selected box: $selectedBox", color = Color.Black)

            Spacer(Modifier.height(8.dp))
            LazyColumn(modifier = Modifier.weight(1f)) {
                items(boxes, key = { it.id }) { box ->
                    Column {
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                // The web boxes are empty strings, so they have no
                                // height and cannot be hit. A minimum height is
                                // what makes them tappable at all.
                                .heightIn(min = 48.dp)
                                .background(Color(0xFFEEEEEE))
                                .onGloballyPositioned { box.tapBounds = it.boundsInRoot() },
                            contentAlignment = Alignment.CenterStart,
                        ) {
                            Text(
                                text = box.content,
                                color = Color.Black,
                                fontSize = 16.sp,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 8.dp)
                                    .onGloballyPositioned { box.textBounds = it.boundsInRoot() },
                                // A parameter of Text, not a modifier: there is no
                                // public Modifier.onTextLayout to call.
                                onTextLayout = { box.textLayout = it },
                            )
                        }
                        Spacer(Modifier.height(8.dp))
                    }
                }
            }
        }
    }
}