# Groups feature: knowledge and decisions

Written 2026-12-14 (session 1), updated in session 2. Doc 2 of 3. Hard-to-rediscover knowledge plus decisions.
Items marked UNVERIFIED were not read on disk. Verify with cat before relying on them.

## Goal

Port the grouping idea from the spike (/home/zakke/ProgStuff/zakken_spikes/groups) into the real program. A user can group blocks inside a page. The caret must cope with group rows being in the way.

## Session 3 answers (final, these override anything below that disagrees)

All open questions were answered by the user on 2026-12-15.

Backspace at position 0 with a group edge above it: merge into the nearest real block above, across the edge. The group_start row is editable text, so the row above the first child IS the group_start; Backspace there merges the child into the group_start's text (the text leaves nothing, the child row is gone). The row above the first block after a group_end is the last child; Backspace there merges the outside block into the group. Backspace at position 0 of a group_start's own text: AI proposal is do nothing (like the title); user said "idk", not settled.

The group_start row IS the header: editable text, with the show/hide button to the LEFT of the text. The group_end row is not editable text. Collapsed shows only the group_start row.

A whole group can be dragged to the other page too; children and end arrive still grouped. Single blocks can be dragged into and out of a group.

Cut or Delete over a marker range that spans a group: the text inside the group is cut/removed like any text. If the group ends up empty it is deleted. No refusal.

Storage: a new `meta` column in the mirror (`every_block_in_existence`), so a new schema version 4. Meta is one JSON string per row. Both group rows carry `group_thingy` ("start" / "end") and a shared `group_id`; `hide_group` sits on the start only. Exact key names are not fixed; group_thingy is the user's word.

Text markers: a marker cannot be placed inside a group_start's text; marker placement skips group_start text.

Marker range including the title row: do not refuse; the title is ignored and the rest grouped.

Marker range touching an existing group: Group refuses with a popup and writes nothing (decision 13 stands).

Group creation and group deletion each go in ONE love letter carrying both rows (or both removals). An unbalanced group is a logical error and must never happen (overrides H10).

Dragging a group: start, children and end move in one transaction and one letter (agreed as easy enough; shape not designed).

## Decisions made by the user (do not relitigate)

1. Storage model: flat list with start/end marker rows. A group is a start row and an end row in the same frac_position-ordered list. Its children are the rows between them. NOT nested ownership (the spike's `Group { children: Vec<Block> }` is not the real model).
2. Visual: a box drawn around the children, like the spike, with a show/hide button. It must look nicer than the spike (which is a plain 1px grey border).
3. The caret has to learn to move across group marker rows.
4. Work is split into three docs: 1 = files to re-read, 2 = this one, 3 = plan.
5. Creating a group: a special menu action "group", available when both text markers (marker1 and marker2) are placed. It groups every block in the marker range ("any blocks in the marker radius"). The range comes from the existing MarkerState (blocks between the two markers in document order). Interpretation, not yet confirmed: a block only partly covered by a marker is included whole, blocks are never split.
6. Deleting a group: a special menu action "delete group". The target is decided by where the caret is (last_edit.block_id): if the caret is inside a "group area", that group. If it is not inside any group, show a popup like the existing "click into a block first" one. It removes only the two group rows; the children stay as ordinary blocks (an ungroup). This is the AI's reading of the user's answer "removes the group", confirm if wrong. Implementation shape: two delete_block ops (group_start and group_end). Correction (session 2, second batch): deletes are not batcher entries, so these are two sequential ui_ops::delete_block calls (two transactions, not atomic) unless a batched or multi-delete op is added.
7. No nesting: a group holds only normal blocks, never another group. A group is the span from a group_start to the next group_end, and the caret is inside at most one group.
8. Show/hide state is stored as a JSON field in the metadata of the group_start block (the user's example: hide_group:false). It is therefore synced to every device. The spike's local collapsed signal is not the model. The exact JSON shape beyond that example is not fixed.
9. The whole group can be dragged as one unit. Assumed, not confirmed: single blocks can still be dragged into and out of a group as they are dragged today.
10. Enter at the end of the last block in a group puts the new block INSIDE the group (same as today's on_split, the below neighbour is then group_end).
11. No special way to add a block after a group: the user drags a block out. This confirms that single blocks must be draggable into and out of a group (decision 9's assumption holds).
12. A group is never empty: when its last child leaves (drag out, delete, merge, cut), the group_start and group_end rows are removed automatically.
13. Creating a group when the marker range touches an existing group: refuse with a popup and write nothing. "Touches" means any row from the first to the last block of the range (whole blocks) is a group_start or group_end, or the first or last block of the range sits inside an existing group. That covers a range that starts inside a group, ends inside one, fully contains one, or lies entirely inside one. No range adjustment. Answered by the user in session 2.

## Proposed by the AI, NOT confirmed by the user

- Naming: call these rows "group_start" and "group_end" (code: GroupStart / GroupEnd), and "group marker rows" in prose. The word "marker" alone already means something else (see Terminology).
- A `kind` on the row instead of more bools next to is_title.
- Put group-structure logic in one pure Rust module with unit tests, like keys.rs, not scattered across callbacks.

## Terminology collision

The container already has "text markers" (marker1, marker2): two caret positions that define a cross-block selection for copy/cut/delete (bbox_drag_reorder_container/marker_state.rs, TextMarker, main_for_marker_actions.rs, special menu marker_cmp.rs). They are unrelated to groups. Never use "marker" alone for group rows.

## What the spike is

/home/zakke/ProgStuff/zakken_spikes/groups/src/app_main.rs: Leptos app. `Block { id: u64, kind }`, `BlockKind::Text{content}` or `BlockKind::Group{children}`. Renders groups recursively in a div with a 1px #888 border, 8px padding, a button toggling a local `collapsed` signal, children wrapped in a div with display none/block. Nothing else: no editing, no caret, no ordering, no sync. It is a visual reference only.

## How the real program works (verified, with where)

Data
- BlockRow { block_id, page_id, content, is_title } (complex_state/rows.rs). No kind field.
- A page is `Page.blocks: RwSignal<Vec<BlockRow>>`, flat, in document order (page_state.rs). OpenPages has page1 and optional page2; MainContent only passes page1 to the container.
- Db mirror table every_block_in_existence has columns: is_title, is_part_of_main_menu_page, content, my_id_as_given_by_yrs, id_of_page_i_belong_to, frac_position, page_is_disabled. Reads order by frac_position ASC, my_id_as_given_by_yrs ASC (db/reads_wrapper/blocks.rs). The mirror has NO kind and NO metadata column.
- yrs holds each block with content, a metadata string, and a frac_position. Evidence: ui_ops::add_block takes block_meta_data, builder add_block passes it to yrs, move_block_to_another_page reads read_block_meta, and the server export writes `{content, metadata, frac_index}` per block. How the mirror gets meta is UNVERIFIED (builder's EveryBlockInExistenceInsertCtx has no meta field).
- LoveLetterSketch::CreateNewBlock carries only position_to_insert and target_page_id, CreateNewBlockWithId adds block_id, MoveBlock carries block_id, target_page_id, new_frac_position, RemoveBlock carries block_id and target_page_id. Content and meta therefore travel in the yrs diff snapshot (inference, UNVERIFIED for meta).
- Builder records are `uniffi::Record`, so changing them changes the Kotlin bindings in data_builder.../android_output/. Android is a second consumer.
- Every op: builder (pure, makes ctx) then executor (db writes in one transaction) then main_send_unsent_love_letters. All ui_ops go through batcher_handle::run_exclusive (write lock).
- Schema migration EXISTS (client_table_blueprints/src/web_migrations, versions 0 to 3, step code unread). GENERAL_TODO's "proper schema migration" line is stale. A new mirror column is a new schema version. See the corrections section.

Moving and adding
- on_split: new block goes `Between{above: split block, below: rows[idx+1]}` and the row is inserted right after in page.blocks.
- on_move: MoveEvent{moved_block_id, from_page_id, to_page_id, above, below} from the drag box. `insert_position` puts the row after `above`, else before `below`, else at the end; position 0 becomes 1 when the first row is the title. The rows are reordered BEFORE the db work, so the screen agrees with the drag.
- Cross-page move is delete_block on the old boss plus add_block(Some(id)) on the new boss in one transaction. It moves ONE block.
- sync_from_props (drag box) has fast paths for exactly one added or removed block. Anything else falls to full_rebuild (reuses existing Block entries, so editors survive, but all blocks snap with no animation).

Layout (bbox)
- Blocks are absolutely positioned boxes. layout.rs `commit` stacks them top to bottom per page: y starts at PAGE_TOP + EDGE_PAD, each block advances by its measured height + GAP. x = block_x(page). There is no notion of one block containing another, no indentation, no per-block width.
- Block struct has `is_title`; the title has no drag handle. That is the existing precedent for a non-draggable row.
- Heights come from a ResizeObserver per box. Unmeasured blocks use UNMEASURED_HEIGHT (56).

Caret and input pipeline (how one arrow key becomes a caret move)
1. Window capture turns input into QueuedInput items (TypedText, KeyPress, UserPointedAtEditor, EditorReportedText, PlaceCaret, ReconcileBlockWithContent). Applied strictly in order, one in flight.
2. KeyPress: executor reconciles, snapshots the editor, then runs keys::decide (pure, UTF-16 offsets). Reported keys: ArrowUp, ArrowDown, Enter, Backspace, Delete. ArrowUp at head 0 gives Intent::NavUp, ArrowDown at doc end gives NavDown, Backspace at 0 gives MergeUp.
3. A structural intent runs the block's dispatch_intent (markdown_conversion.rs), which calls on_navigate / on_split / on_merge_with_above / on_delete_request.
4. Every structural callback MUST end with exactly one focus::at_start / at_end / at_pos / stay (complex_state/page_input_queue/focus.rs). A forgotten path freezes input for STRUCTURAL_DESTINATION_TIMEOUT_MS (1000).
5. focus::at_* pushes a caret destination through the queue's caller handle. The executor calls place_caret_in_block_once_its_editor_is_ready, which waits up to EDITOR_READY_TIMEOUT_MS (2000) for that block's EditorHandle in editor_handles_registry. No handle in time means ItemOutcome::FailedAndQueuedInputShouldBeDropped: the queue is dropped.
6. Only blocks that mount a MarkdownConversion editor register an EditorHandle (once ready).
7. current_target rule: an item applies to current_target if set, else the block of the editor where the input physically happened. No other fallback.

Key consequence: keys::decide only knows ONE block's text. "Which block is next" is decided in the callbacks, from page.blocks. That is where group-skipping belongs, not in keys.rs.

## Marker machinery and the special menu (verified, session 2)

Everything a "group" action starts from already exists. "Marker" here means the text markers, see Terminology.

- MarkerState (marker_state.rs) is Copy: marker1 and marker2 (Option<TextMarker{block_id, position}>) and `blocks: Signal<Vec<BlockRow>>`, which is the same signal the drag box renders from. A `kind` added to BlockRow is therefore visible to selection code for free.
- selection_segments() returns None unless both markers exist, both blocks are still in the list, and the markers are not at the identical spot. Otherwise it walks page.blocks from the first to the last marker block INCLUSIVE, one segment per block, middle blocks whole. That block list is the "marker range" for grouping.
- has_selection() is stricter: some segment must be non-empty, so two markers at touching block edges are not a selection. Copy, Cut and Delete are disabled on it. For Group the AI proposes enabling on selection_segments().is_some() instead, because grouping whole blocks does not need selected text. NOT confirmed by the user.
- Markers always sit in editor blocks: place_marker1/2 copy last_edit, which only an editor's on_caret_moved writes, so a marker is never in a group_start or group_end row (they have no editor). place_marker does not check is_title. A comment in main_for_marker_actions says a marker cannot be placed in the title, but nothing read so far enforces it (UNVERIFIED, see Q14).
- MarkerMenuHandles (special_menu/internally_shared.rs, read in session 2) has has_marker1, has_marker2, has_selection, place_marker1, place_marker2, clear_markers, copy_selection, cut_selection, delete_selection. It is built inline in drag_reorder_container.rs, which also owns last_edit, `blocks` and `open: OpenPages`. "Group" = a new callback field there plus a button in MarkerMenu (marker_cmp.rs: a row of Copy/Cut/Delete, reached through a "Marker Menu" button that only appears once both markers exist).
- "Delete group" is caret-targeted, not marker-targeted, so it cannot live in MarkerMenu (which needs both markers). It needs its own special-menu entry. Where depends on special_menu/core.rs (unread, MenuOption enum).
- remove_selection (main_for_marker_actions.rs): the one-block case is a text edit. Across blocks: push_text_edit on both end blocks (get_diff, batcher push_edit, update the row), then every block strictly between is deleted ONE AT A TIME with db::ui_ops::delete_block in spawn_local, each followed by page.blocks.retain, then markers are cleared and focus::at_pos runs. It only skips is_title rows. It is not one flush, so a failure part-way leaves a half-removed range, and group rows in the middle would be deleted like text blocks (H9).
- Cut = copy_text then remove_selection. copy_text joins whole segments with a newline and drops only empty EDGE pieces, so a group row in the middle contributes an empty line.
- Popup helpers: small_components::popup show_popup(msg), show_error(msg), show_popup_as(PopupKind::Success, msg). The refusal in decision 13 uses show_popup.
- complex_state/caret/ is an empty folder.

## Findings in session 2: callbacks, rendering, storage, sync (verified in code)

Callbacks and caret
- on_navigate (callbacks/on_navigate.rs): `open.get_blocks_for_page_with_specific_block`, then `idx+1` or `idx-1`, then focus::at_start or focus::at_end. No filtering at all. At the page edge it calls focus::stay. That is the whole caret-in-the-way problem, and one pure function "next caret-eligible row from idx in direction d" fixes it.
- dispatch_intent in markdown_conversion.rs: NavUp and NavDown go to on_navigate for EVERY block including the title. Split and MergeUp are ignored for the title (`if !is_title`). MergeUp on empty text goes to on_delete_request, on non-empty text to on_merge_with_above.
- on_split builds the new row with a `BlockRow { block_id, page_id, content, is_title: false }` literal in insert_row_after. Adding a kind field to BlockRow breaks that literal and the one in reads_wrapper/blocks.rs. Find every other literal with `rg -F "BlockRow {" web_interface/src`.
- batcher_handle::push_add_block is called as (boss, new_block_id, content, PositionToInsert, is_part_of_main_menu_page = false, session_id). There is NO meta argument. The builder's add_block does take block_meta_data, and ui_ops::add_block takes it too, so the batcher path cannot carry meta today (PendingWrite::AddBlock is unread). Creating group rows needs either the non-batched ui_ops::add_block (it flushes first) or a meta argument on the batcher path.
- focus.rs: at_start, at_end, at_pos(utf16), stay. Nothing in it knows which rows can hold a caret.
- A marker can probably be placed in the title: MarkdownConversion forwards on_caret_moved regardless of is_title. cm.rs is unread, so confirm at runtime. A comment in main_for_marker_actions.rs claims it cannot be.

Rendering
- render_block in DragReorderContainer receives a BlockRenderInput and has the `blocks` signal in scope. It can look up the row's kind by block_id and render a header or footer instead of MyBlockContent, without changing BlockRenderInput. A group row then mounts no MarkdownConversion, registers no EditorHandle, and is caret-ineligible for free. Layout (inset around children, zero height when collapsed) is still bbox work.

Storage and sync
- Mirror read: reads_wrapper/blocks.rs uses one generic `blocks_in_frac_order(page_id, columns)` and destructs each column by hand (destruct.rs, unread). Adding a mirror column means a column name in that list plus a destruct fn.
- EveryBlockInExistenceInsertCtx (uniffi::Record): my_id_as_given_by_yrs, content, id_of_page_i_belong_to, frac_position, is_part_of_main_menu_page. No is_title, no meta. The builder's add_block gives meta to yrs only, then reads the content and frac position back from yrs. Its love letter is CreateNewBlock or CreateNewBlockWithId, which carries position and page only. The new row and its meta travel in snapshot_of_edit.
- Received side (merge_plan.rs): `ReconcileOp` is Insert{block_id, content, frac_position, is_title}, UpdateContent, UpdateFrac, Delete. No meta or kind field anywhere, and no op for a meta change. Consequence: a group row from another device reaches the mirror as a plain block, and a remote hide_group toggle never reaches the mirror at all. Fixing it means touching ReconcileOp (built in the builder, probably uniffi, so Android too). Where ReconcileOp::Insert's is_title comes from is UNVERIFIED (probably the builder's merge reading yrs).
- operations.rs has seven ops: insert_page, edit_block, disable_page, enable_page, add_block, move_block, delete_block. Each is run_in_transaction with three writes: update the pages blob, one mirror write, insert the love letter. A set-meta op would be an eighth with the same shape. The executor row writers are insert_single_every_block_row and insert_block_row(is_title, block_id, content, page_id, frac_position, is_main_menu_page). Neither takes meta.

## Corrections and findings, session 2 (second batch: yrs, love_letter, builder merge, executor, batcher, special menu)

CORRECTION to the first findings, H14 and Q15: a metadata change after creation is NOT missing infrastructure. yrs has BossOfYrs::edit_text_block(block_id, TextEdit, EditTarget) with EditTarget::{Text, Meta}, and LoveLetterSketch::EditBlock { text_edit, edit_target, target_page_id, block_id } (LoveLetter::EditBlock adds snapshot_of_edit) carries the target. A hide_group toggle needs no new yrs fn and no new love letter variant. Earlier text in these docs that said otherwise was wrong.

Meta in yrs (verified, yrs_wrapper/keys.rs, boss.rs, block_lookup.rs)
- Each block is a yrs Map with keys id, text (XmlTextRef), meta (plain String), frac_position (String). read_block_at, used by get_entire_page, errors when meta is missing or not a String, so every existing block has a meta string. What callers pass today is unknown (probably empty). The group JSON parser must treat "" and any non-JSON as an ordinary text row.
- A plain String under a map key is last-writer-wins per key, unlike content (a text CRDT). If apply_edit (yrs_wrapper/text_edit.rs, UNREAD) rewrites the whole string for a Meta edit, concurrent toggles converge on one whole value. UNVERIFIED.
- Block { text, metadata, id_in_yrs }. get_entire_page returns blocks sorted by (frac_position, id).

Receive path (verified)
- A received letter is applied through its snapshot_of_edit: build_merge_blob (builder merge_page.rs) calls merge_with_snapshot, reads the whole page back with get_entire_page and diffs it against the mirror's ExistingBlock list. So a remote meta change already reaches the local yrs doc. Only the mirror and page.blocks do not see it.
- ReconcileOp is Insert{block_id, content, frac_position, is_title}, UpdateContent, UpdateFrac, Delete. FinalBlock is {block_id, content, is_title}. ExistingBlock is {block_id, content, frac_position, is_title}. None carries meta, although reconcile() has the yrs Block.metadata in hand. All are uniffi types (so is EveryBlockInExistenceInsertCtx), so adding meta changes the Kotlin bindings.
- is_title in the merge path is `idx == 0` in frac order, not stored data. Nothing may sort before the title.
- The remote apply path (owner_of_interacting_with_server/main_for_applying_love_letter_from_server_to_app.rs, UNREAD) builds a BlockRow at line 249 (`.map(|b| BlockRow {`), probably from the plan's final_blocks. That is where a remote toggle would reach page.blocks. BlockRow literals: that file line 249, reads_wrapper/blocks.rs line 55, on_split.rs line 80. rows.rs line 2 is the definition.

Executor and mirror
- edit_block_requires_three_db_inserts always writes update_pages_blob, update_every_block_content and the love letter. A meta-only edit must not write content. The builder's edit_block.rs is UNREAD.
- insert_block_row(is_title, id, content, page_id, frac_position, is_main_menu_page) builds the row with new_every_block_in_existence_row (positional args, client_table_blueprints) and then patches PAGE_IS_DISABLED in the returned values. A new column means a new arg or the same kind of patch.
- Schema migration EXISTS: client_table_blueprints/src/web_migrations has schemas/version0..3.rs, current.rs, update_from_old_schema.rs, main_for_bringing_the_db_to_the_newest_schema_version.rs. A mirror column is a version 4. All UNREAD, as is client_table_blueprints/BREAKING_CHANGES.md.

Batcher and atomicity
- PendingWrite is only Edit and AddBlock. AddBlock{boss, block_id, content, position, is_part_of_main_menu_page, session_id} and push_add_block have no meta. Per the 2026-10-27 notes a flush writes the pending edits then the adds in one transaction (flush.rs UNREAD), so two push_add_block calls would add the two group rows atomically once a meta argument exists.
- Deletes are not batcher entries. ui_ops::delete_block is its own run_exclusive (flush_now, then the write lock, then one transaction). Removing both group rows is two transactions unless a PendingWrite::DeleteBlock or a multi-delete op is added. A crash between them leaves an unbalanced group, which H10 already requires every layer to tolerate.
- ui_ops::add_block (non-batched) takes meta but always generates the id, returns it, and flushes first.

Special menu (verified, special_menu/core.rs)
- Ctrl+E opens it (drag_reorder_container.rs). SpecialMenu props: cb_finish_linking_to_existing_page, cb_link_to_new_page, marker_menu: MarkerMenuHandles.
- KEYWORD_PICKER: &[(&str, MenuOption)] has ("new page", MakeNewPageAndLinkToIt), ("link to existing page", LinkToExistingPage), ("marker", MarkerMenu). Typing filters by key.contains(text). A match renders a button that sets menu_state to that MenuOption, which SpecialMenu maps to a component. "marker" is special-cased by MARKER_KEYWORD in the For loop and renders MarkerWidget (inline buttons) instead.
- AI proposal for "delete group", NOT confirmed: a keyword entry "delete group" special-cased the same way, rendering a button that calls a new callback. Put it in a new GroupMenuHandles struct passed as a new SpecialMenu prop, not in MarkerMenuHandles (a group is not a text marker, see Terminology). The "Group" action itself stays in MarkerMenu with a new field on MarkerMenuHandles, because it acts on the marker selection.
- last_edit keeps the caret block while the menu's input has focus (comment in drag_reorder_container.rs), so "delete group" can read last_edit the way place_marker1 does, close the menu, and return the caret with focus::at_pos.

Caret (verified)
- place_caret_in_block_once_its_editor_is_ready calls wait_for_editor_handle for EDITOR_READY_TIMEOUT_MS and returns TargetEditorNeverBecameReady otherwise. That confirms H1. The pure "next caret-eligible row" fix goes in the callbacks, before any focus::* call.

AI proposals, NOT confirmed
- The mirror stores the raw meta string in one column, BlockRow carries the raw meta, and a pure function derives the kind (Text, GroupStart, GroupEnd) and the hide flag. ReconcileOp gets meta on Insert and a new UpdateMeta. One JSON object per row, for example {"kind":"group_start","hide_group":false}, with an optional group_id if Q4 decides on ids.

## Third batch, session 2: meta edit, builder edit, flush, remote apply, mirror schema, migrations (verified in code)

Supersedes the earlier UNVERIFIED and UNREAD notes on the same topics.

Meta edit in yrs (yrs_wrapper/text_edit.rs)
- EditTarget::Meta runs edit_block_meta: read the block's meta String, apply the TextEdit to it as a char vector (Insert, Delete or Replace, all char-indexed), then write the WHOLE new string back with block.insert(META_KEY, ...). That is a map key overwrite, last writer wins per key. Two devices toggling at once converge on one whole valid value, no character-level merge. If two devices changed different fields of the JSON at once, one change would be lost. That is acceptable while hide_group is the only field that changes after creation.
- A toggle is TextEdit::Replace { old_text: whole old meta, new_text: whole new meta, position: 0 }. It errors if old_text does not fit the current string, so the old meta has to be read right before.
- Remote devices never replay the edit. They apply the snapshot.

Builder (edit_block.rs, delete_block.rs)
- edit_block(yrs, block_id, diff, session_id) returns Option<EverythingForEditBlock> (None for an empty diff). It hardcodes EditTarget::Text in the yrs call AND in the love letter sketch. Its ctx has every_block_in_existence_update { block_id, new_content }, and the executor's edit_block_requires_three_db_inserts writes the content column unconditionally. So a meta edit cannot reuse it.
- AI proposal, NOT confirmed: a new builder fn edit_block_meta(yrs, block_id, new_meta, session_id): read the old meta with read_block_meta, build the Replace edit, call edit_text_block with EditTarget::Meta, use EditTarget::Meta in the sketch, return None when old == new. New uniffi record EverythingForEditBlockMeta { pages_update, block_id, new_meta, client_love_letter }. New executor op edit_block_meta_requires_three_db_actions (update pages blob, update the mirror meta column if one exists, insert the love letter), the eighth op in operations.rs.
- delete_block builder: bookmark, yrs delete, diff snapshot, RemoveBlock sketch. Nothing group-specific.

Receive path (main_for_applying_love_letter_from_server_to_app.rs)
- apply_letter ignores every letter field except the target page and snapshot_of_edit. EditBlock, CreateNewBlock, CreateNewBlockWithId, MoveBlock and RemoveBlock all go to apply_blob. A meta change inside a snapshot reaches the local yrs doc with no new letter handling.
- apply_blob: read the mirror's blocks, run_exclusive, editing lock on, build_merge_blob (merge into the boss, get_entire_page, diff against the mirror), apply_merge_plan, refresh_open_page_if_matches, editing lock off. On error the open page's boss is discarded and rebuilt from the db.
- refresh_open_page_if_matches builds rows from plan.final_blocks as BlockRow { block_id, page_id, content, is_title } and calls them "unchanged" when block_id and content match index by index. It never looks at meta. A remote hide_group toggle (same ids, same content) would be classified unchanged and page.blocks would NOT update, even once FinalBlock carries meta. The comparison must include meta. It only refreshes page1, never page2.
- A remote group creation arrives as two new rows and replaces the whole rows list with page.blocks.set (a full rebuild in the drag box, acceptable).
- H16 lands here: nothing moves the caret when a remote letter hides the group it sits in, so the rule has to be added in this path or in the drag box.

Batcher flush (db/batcher/flush.rs)
- flush_pending_writes takes the write lock, runs write_pending_in_order in ONE run_in_transaction, then main_send_unsent_love_letters. On any error it calls lock_app_after_failed_flush: APP_LOCKED = true and the popup "Data corrupted. Copy any recent changes...". A failing group add through the batcher therefore locks the whole app, same as a failing split does today.
- PendingWrite::AddBlock goes through writes::add_block_unflushed(boss, block_id, content, String::new(), position, ...). The meta is hardcoded to the empty string, so every block added through the batcher (every split) has meta "". The group parser must treat "" and any non-JSON as an ordinary text row. Meta from other paths (create_page, import, ui_ops::add_block) is unknown, see create_page.rs and import_page.rs (unread).
- Edits are grouped per block into runs and written before the next AddBlock, so edit-then-add order is kept. A meta edit is not a PendingWrite. AI proposal, NOT confirmed: do the toggle as a direct ui_op under run_exclusive (it flushes first, so order holds) instead of adding PendingWrite::EditMeta.

Mirror schema and migrations (client_table_blueprints)
- tbl_every_block_in_existence.rs: id, is_title, is_part_of_main_menu_page, content, my_id_as_given_by_yrs, id_of_page_i_belong_to, frac_position, page_is_disabled, all NOT NULL Text except id. Each is a SchemaColumn const. new_every_block_in_existence_row(is_title, is_part_of_main_menu_page, content, my_id, page_id, frac_position) is #[uniffi::export], positional, and writes page_is_disabled "false". A new column means a const, a line in new_table_every_block_in_existence, and a new parameter (Kotlin binding change) or a patch after the call, like insert_block_row already does for PAGE_IS_DISABLED.
- Migrations: SchemaVersion has Version0..3 and a CURRENT_VERSION const (schema_versions.rs, unread). current.rs matches on CURRENT_VERSION for entire_table and create_fts_table. update_from_old_schema.rs steps one version at a time. Each version module has update_from_old_version, which runs inside begin_all_or_nothing, everything_went_perfectly and regret_everything. A fresh db is created from current::entire_table() and stamped CURRENT_VERSION. A Version4 is: new schemas/version4.rs (entire_table, create_fts_table, update_from_old_version), a variant in the enum, arms in current.rs and update_from_old_schema.rs, and a bumped CURRENT_VERSION.
- version3's entire_table reuses version0::every_block_in_existence_columns(). version0.rs is unread. If that function is the one shared definition, version4 must not edit it in place (it would change versions 0 to 3 silently) and needs its own column list.
- The existing migrations use db_helper::fundamentally_edit_existing_col (change type or rename, ColumnSource::SameName) and edit_col_in_row_where. Whether an "add column with default" op exists is UNVERIFIED (z_db protocol payload, tree not read).
- BREAKING_CHANGES.md: the frac_position change was a wipe with no migration (pre-data project). That precedent may not apply now, since there is real migration machinery.
- create_fts_table exists since version2. What it indexes is unread. If it indexes content, putting group JSON in content (Option B) would leak group rows into search, while meta in its own column (A) or only in yrs (C) would not.

Reading the mirror: reads_wrapper/destruct.rs has one fn per column (destruct_title for CONTENT, destruct_block_id, destruct_page_id, destruct_frac_position, destruct_is_title) on SchemaColumn::try_destruct_db_col. A new column needs destruct_meta and its name in the column lists of get_all_blocks_for_page and get_existing_blocks_for_page.

Option C (new, UNVERIFIED): no mirror column. FinalBlock is built from the yrs blocks and already drives page.blocks after a remote merge, so meta can ride on FinalBlock (one uniffi record) and the load path can read meta from the yrs doc instead of the mirror. That skips the migration, the executor insert change, new_every_block_in_existence_row, ExistingBlock and ReconcileOp. It needs page_loading_logic.rs and reads_wrapper/pages.rs (get_yrs_unblobbed) read to confirm the load path has a boss. The cost is that the mirror, and anything querying it with SQL, never knows about groups.

## Fourth batch, session 2: migration shape, FTS, compile sites (verified in code)

Migrations (client_table_blueprints/src/web_migrations)
- schema_versions.rs: enum SchemaVersion Version0..3, `CURRENT_VERSION = Version3`, to_int and from_int. A Version4 touches the enum, both int fns, CURRENT_VERSION, current.rs (two matches), update_from_old_schema.rs (update_once arm) and a new schemas/version4.rs.
- schemas/version0.rs every_block_in_existence_columns() already contains frac_position and page_is_disabled: version0 is NOT frozen, it was edited in place (BREAKING_CHANGES.md says frac_position came with no migration, the 2026-10-06 note says page_is_disabled needed none). version2::entire_table() is version0::entire_table() and version3 reuses version0's every-block list. So versions 0 to 3 share one live definition. A Version4 must have its own column list, because the fresh-db path (current::entire_table()) and the migration path (update_from_old_version) have to agree.
- Migrations seen only use db_helper::{fundamentally_edit_existing_col, edit_col_in_row_where, drop_table, create_fts5_table, rebuild_fts5_index, create_table}. No add-column op seen. UNVERIFIED whether one exists in z_db (files to read are in doc 1, fourth batch). If none exists, a new column means adding one to z_db (four files by hand, see CURRENT_STATE and the 2026-10-03 notes) or a copy-table migration.
- FTS (version2.rs): create_fts5_table over every_block_in_existence with columns ["content"] only. Meta in its own column, or only in yrs, never reaches search. Group JSON in content (Option B) would be indexed.
- z_db tree (read): protocol/src/payload/{create,delete,read,types,update}.rs, db/src/migration.rs, migration_template/src/schemas/version0..4.rs (a template with a version4, may show the add-column pattern).

Compile sites (rg from the workspace folder, verified)
- push_add_block: defined in complex_state/batcher_handle.rs:43, ONE caller, callbacks/on_split.rs:43.
- add_block_unflushed: defined in db/writes.rs:30, ONE caller, db/batcher/flush.rs:68 (it passes String::new() as meta).
- new_every_block_in_existence_row (#[uniffi::export]): the only Rust callers are the executor's every_block.rs lines 149 (insert_block_row) and 212 (insert_block_row_and_get_db_id). Kotlin callers unknown.
- EveryBlockInExistenceInsertCtx: add_block.rs:20 (definition) and :110 (construct), re-export in lib.rs:14, used in the executor's every_block.rs. BlocksToInsertCtx (create_page.rs, unread) holds two of them (title and normal block), so adding a field also touches create_page.rs.
- FinalBlock: defined merge_page.rs:59, constructed ONLY at merge_page.rs:206, consumed in the apply file (fn signature line 242, BlockRow literal line 249). lib.rs:28 re-exports it.
- ExistingBlock: defined merge_page.rs:66, constructed ONLY in reads_wrapper/blocks.rs:79, and exposed to Android through uniffi_exports.rs:128 (build_merge_blob wrapper). Changing it changes the Kotlin API.
- So Option C (meta only on FinalBlock) touches: merge_page.rs definition and line 206, the apply file line 249. Option A additionally touches ExistingBlock (blocks.rs:79, uniffi_exports.rs:128), ReconcileOp::Insert, create_page.rs, add_block.rs, the executor, tbl_every_block_in_existence.rs and a migration.

Option C check (verified half)
- A meta-only remote change gives NO ReconcileOp (reconcile() compares only content and frac), so plan.changed is false. But write_page_row still writes the new blob whenever plan.new_blob is Some (build_merge_blob always sets it), and refresh_open_page_if_matches runs after apply_merge_plan on every merge, with final_blocks. ApplyOutcome.changed comes from the refresh result, not plan.changed. So under C a remote toggle reaches pages.blobbed_page and page.blocks once the refresh comparison includes meta.
- Under C a local toggle writes the pages blob plus the love letter and no mirror column. The pages blob is then the only persisted copy of meta, which is fine because it is the authoritative yrs doc.
- UNVERIFIED half: the load path. get_all_blocks_for_page reads the mirror only, so meta must come from a boss at load time (get_entire_page gives Block.metadata, joined to the rows by block id). reads_wrapper/pages.rs has get_yrs_unblobbed (used by pick_boss_for_page). Whether page_loading_logic.rs loads a boss before or alongside the blocks is in the unread load-path cat.

## Fifth batch, session 2: load path, writes, other meta sources, z_db add_column (verified in code)

Load path (leptos_components/main_content/page_loading_logic.rs)
- Two effects per page. State Loading runs preload_pages (writes preload_request, seeds preload_response with an empty Vec). The second effect sets page.blocks to that empty Vec and the state to PreloadLoaded(0). That state runs load_offline: flush_now, then reads_pages::get_yrs_unblobbed, then page.boss_of_yrs.set(Some(boss)), THEN reads_blocks::get_all_blocks_for_page (mirror), then page.blocks.set(rows) and state Loaded. load_from_server is a no-op.
- So the yrs doc is loaded BEFORE the blocks are read. Option C works: right after the mirror read, call boss.get_entire_page() (Block { text, metadata, id_in_yrs }) and copy metadata onto the rows by block id. A row with no match gets "". Cost: one extra yrs read per load.

Writes (db/writes.rs)
- edit_block, add_block_unflushed (takes meta, called from the batcher with String::new()), edit_title_for_page. Nothing there is meta-aware.

Where meta comes from today
- create_page (builder): boss with hardcoded user "1" and FAKE_TIME "", title and first normal block both inserted with meta "".
- Batcher adds (every split): meta "".
- import_page (builder build_import_page): passes each imported Block.metadata straight into insert_new_block_with_preexisting_id, then goes through build_merge_new_page, which builds the plan from yrs. So imported group meta survives import with no change under Option C. Only imports can carry non-empty meta today. A group parser must treat "" and any non-JSON as a normal text row.
- CORRECTION of the fourth-batch note: BlocksToInsertCtx (create_page.rs) holds TitleBlock and NormalBlock, two separate uniffi records with the same five fields as EveryBlockInExistenceInsertCtx. It does not hold two EveryBlockInExistenceInsertCtx. Under Option A adding meta touches both records, create_page.rs, add_block.rs and the executor. Under Option C none of them.

z_db add_column (db/src/migration.rs, protocol/src/payload/update.rs)
- AddColumnIn { table_name, column: ColumnDef } exists and add_column implements it. It refuses PRIMARY KEY and AUTOINCREMENT, and refuses a NOT NULL column whose default_value is empty (so a NOT NULL meta column with default "" is refused, it needs a quoted default or a nullable column). UNIQUE is handled with an index. UNVERIFIED: whether web_internal_db/src/db_helper.rs exposes add_column (the payload struct exists, which suggests yes), and how ColumnDef.default_value must be quoted.
- This withdraws the earlier worry that Option A needs a new z_db op. A Version4 for Option A is: version4.rs with its own every_block_in_existence column list plus update_from_old_version calling add_column.
- migration_template/src/schemas/version4.rs is only a fundamentally_edit_existing_col example, not an add-column example.

Decisions the AI made, user can object (session 2)
- SUPERSEDED in session 3: Option A. A new mirror `meta` column (schema version 4); kind, group_id and hide flag live in the yrs block meta as one JSON string per row and the mirror stores the raw string too.
- Pairing by a group_id in both group rows' meta, not by order.
- A marker range that includes the title row refuses with a popup, like a range touching an existing group.
- Web only for now. Android just must not crash on the new rows. Android docs updated afterwards.
- "Delete group" removes only the two group rows. The children stay as normal blocks.

## Hazards: where a group marker row breaks existing code

H1. on_navigate: takes idx+1 or idx-1 in page.blocks and calls focus::at_start/at_end on it. If that is a group marker row, the caret request targets a row with no editor, waits 2000 ms, fails, and the queue drops the rest of the burst. This is the problem the user described.
H2. on_merge_with_above: `block_above` is idx-1. It only refuses when above `is_title`. If above is an empty-content group_end, the empty-above branch (delete_above_and_clear_row) deletes the end marker and corrupts the group. Backspace at position 0 of the first block after a group triggers this. Session 2 (code read): it is worse than that. The first child of a group also triggers it, because the row above is the group_start. Both group rows have empty content (assumed), so both land in the empty-above branch and the group row is deleted. The callback uses `open.page1` directly and `block_above` from on_delete_request.rs.
H3. on_delete_request: counts `!is_title` rows as "normal blocks" (markers would count), and sets focus::at_end(block above) which can be a marker (H1). Session 2 (code read): deleting the only child of a group also has to trigger the auto-removal of the emptied group (decision 12). The caret target after that is the previous caret-eligible row above the group, not `block_above`.
H4. on_split: new block is inserted directly below the split block. Enter at the end of the last child creates a block INSIDE the group. Decided: that is the intended behaviour (decision 10). The user drags a block out to get one after the group (decision 11).
H5. on_move / drag: markers must not be draggable (copy the title precedent). Dragging a group as a unit means moving start + children + end, but the drag box and MoveEvent move one block at a time. Dropping between last child and group_end vs between group_end and the next block gives different neighbours, so inside/outside is resolvable from above/below, but a collapsed group and dropping onto one is undefined. Cross-page move of a group moves many rows.
H6. sync_from_props fast paths: creating a group adds two rows at once, so full_rebuild runs (acceptable, but know it). If collapsing REMOVES children from the list given to the drag box, it looks like N deletions and also falls to full_rebuild. Prefer keeping rows in the list and hiding at render or layout level (not decided).
H7. layout.rs: no containment, no indentation, so the box and children inset need new layout logic in bbox code. Collapsed children need zero height and must be skipped in the vertical stack while the rapier world stays consistent (rebuild.rs not read).
H8. Hidden editors and focus: on 2026-10-24 a `visibility: hidden` textarea accepted .focus() but did not receive keystrokes. Children of a collapsed group must never receive a caret. Navigation must skip hidden rows exactly like marker rows ("skippable" rows).
H9. Text selection markers: selection_segments walks every block between marker1 and marker2 and copy_text joins their content with newlines; group rows would add empty lines. remove_selection (read in session 2, see the marker section above) deletes every block strictly between the endpoints one at a time, group rows included; deleting a range that contains a group_start but not its group_end leaves an unbalanced group.
H10. SUPERSEDED in session 3: an unbalanced group is a logical error and must never happen. A group is created and removed in one love letter carrying both rows. Code should still not panic or loop if it somehow sees one, as a defensive measure only.
H11. Storage: BlockRow and the mirror have no kind. The row kind must travel through yrs (meta is the existing per-block string), the mirror, the builder ctx structs (uniffi), the executor insert, the read in reads_wrapper/blocks.rs and BlockRow.
H12. Export/import: server export writes blocks as `{content, metadata, frac_index}`. Group rows would appear in exports and imports must understand them (server side, todo!()s exist).
H13. Android shares editor.js and mirrors the queue shape. It needs to know group rows exist, at minimum to not break on them.
H14. Toggling show/hide changes the METADATA of the group_start block. Every edit op seen so far changes content (edit_block through text_diff), position (move_block) or existence (add/delete). CORRECTED in session 2 (second batch): yrs CAN set meta after creation (edit_text_block with EditTarget::Meta) and LoveLetter::EditBlock carries the edit_target, so a toggle needs no new letter variant and no frozen-order change. What is still missing is on the mirror and receive side, see the corrections section. Still UNVERIFIED: yrs_wrapper/text_edit.rs (how a Meta edit lands on the plain-string meta) and the builder's edit_block.
H15. The UI cannot see the flag today. BlockRow has no meta field and the mirror table has no meta column. Either BlockRow plus the mirror gain a field (new column and migration) or the page reads the flag from the yrs boss. A remote toggle must also reach page.blocks live through the receive path (owner_of_interacting_with_server/main_for_applying_love_letter_from_server_to_app.rs, UNREAD).
H16. Because the flag is synced, a remote toggle can hide the child the caret is in on this device. The caret would sit in a hidden row (see H8). A rule is needed for where the caret goes.
H17. Dragging a whole group means moving group_start, every child and group_end. move_block in the builder moves ONE block (bookmark, yrs move, snapshot, one letter), and MoveEvent carries one moved id. A group move is N+2 position writes and N+2 letters, ideally inside one run_exclusive transaction, or a new multi-move op. Another device can receive the letters one at a time and briefly see a torn group (see H10). The drag box also has to treat start, children and end as one draggable (bbox change, tell the user first). A collapsed group drags as a single header box, which is the simple case.
H18. Drag-out is the only way to add a block after a group (decision 11), so the drag box must offer two different drop slots at a group's bottom edge: between the last child and group_end (inside) and after group_end (outside), including when the group is the last thing on the page. The drop neighbours come from above/below in MoveEvent, so group_end needs a visible footer row tall enough to separate the two slots. Dragging out the last child empties the group, which is then removed automatically (decision 12, H19). bbox code, tell the user first.
H19. Auto-removing an emptied group (decision 12). Triggers: any op that takes the last child out of a group: drag out (on_move, same page or cross page), on_delete_request, on_merge_with_above, and delete or cut through the text markers (main_for_marker_actions, UNREAD). Every caller needs the same follow-up, so it should be one shared step built on the pure group module: after the op, if a group has zero rows between group_start and group_end, delete both rows (two delete_block ops). Run it on the device where the user acted, right after the triggering op. It is NOT atomic with it: deletes are separate run_exclusive transactions (see the corrections section). Do NOT run it as a reaction to received letters: both devices would delete the same rows. A concurrent remote add into the group just leaves that block as a normal block outside any group, which is acceptable. The page's "at least one normal block" rule in on_delete_request must not count group rows.

## Not verified yet

Session 2's second batch answered several of the bullets below: yrs meta, the builder half of merge_plan, special_menu core.rs. See the corrections section. Only treat a bullet as live after checking it there. The third batch (section "Third batch") also answered: how a Meta edit lands in yrs (whole-string overwrite), the builder's edit_block, delete_block, flush.rs, and the remote apply path. Those UNVERIFIED notes elsewhere in this doc are superseded by that section.

- How yrs stores/reads block meta, and whether meta is used for anything today.
- merge_plan.rs ANSWERED for the executor half (no meta reaches the mirror, see the session 2 findings). Still unverified: where the builder makes ReconcileOp::Insert and where its is_title comes from, i.e. how a received letter's yrs diff turns into mirror rows (would a kind in meta reach the mirror?).
- Whether the drag box's rapier world and rebuild.rs tolerate zero-height or hidden boxes.
- special_menu core.rs (internally_shared.rs was read: MenuOption is MakeNewPageAndLinkToIt, LinkToExistingPage, MarkerMenu; core.rs is still unread, and decides where "delete group" would live).
- Whether the title editor can hold a marker: markdown_conversion.rs forwards on_caret_moved for the title too, so probably yes. cm.rs is unread.
- Whether yrs can set a block's meta after creation, whether any letter variant carries a meta change, and whether meta is used for anything today.
- Everything about the feature is untested at runtime (nothing is built yet).
