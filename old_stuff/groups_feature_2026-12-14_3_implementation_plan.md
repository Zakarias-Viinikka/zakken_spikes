# Groups feature: implementation plan (DRAFT)

Written 2026-12-14 (session 1), updated in session 2. Doc 3 of 3. DRAFT: phases depend on the open questions below. Do not start coding from this until the questions that gate a phase are answered.

Settled inputs (see doc 2): flat list with start/end rows, no nesting, box around children with show/hide stored in group_start metadata (synced), nicer styling than the spike, "group" and "delete group" as special menu actions.

## Nothing is waiting (session 3)

All four questions from session 2 were answered, see doc 2 "Session 3 answers".

- Backspace with a group edge above: merge across the edge into the nearest real block above. The group_start is editable text, so the first child merges into the group_start.
- The group_start row is the header: editable text plus a show/hide button to its left. group_end is not editable text.
- A whole group can be dragged to the other page.
- Cut/Delete across a group removes the text; an emptied group is removed. No refusal.

Also settled: a new mirror `meta` column (schema version 4), pairing by group_id, `group_thingy` start/end in the meta JSON, markers skip group_start text, the title is ignored (not refused) in a group range, groups are created and deleted in one love letter each. Still AI proposal only: Backspace at position 0 of a group_start's own text does nothing.

Where the numbered items below (Q4, Q15, Q16 and so on) conflict with this block, this block wins.

## Open questions (user input decides the design)

Each says why it matters. Ask the user one at a time.

Q1. ANSWERED: special menu action "group", available when both text markers are placed. It groups every block in the marker range. Deleting a group is another special menu action, targeted by where the caret is (inside a "group area"). Still open: a block only partly covered by a marker (assumed: included whole, never split), see Q13 and Q14.
Q2. ANSWERED: synced. The show/hide state is a JSON field in the metadata of the group_start block (example: hide_group:false). Consequences: a toggle is a metadata edit (an EditBlock with EditTarget::Meta, which yrs and the love letter already support) that still needs the mirror and the receive path to learn about meta (doc 2 corrections section, H14 to H16). Still open: the exact JSON shape, see Q5.
Q3. ANSWERED: no nesting. A group holds only normal blocks. A group is the span from a group_start to the next group_end, and the "group area" around the caret is a single span.
Q4. ANSWERED: pair by a shared group_id in the meta JSON of both rows. Start: group_thingy "start", group_id, hide_group. End: group_thingy "end", group_id.
Q5. PARTLY ANSWERED: group_start carries a JSON metadata field (hide_group). OPEN: is the row kind itself (text, group_start, group_end) also in metadata? AI proposal: yes, one JSON object per row, such as {"kind":"group_start","hide_group":false}. The mirror also needs a way to expose it to the UI (new column and migration, or read from yrs). Technical; the AI will recommend after reading yrs and merge_plan.rs. Gates phase 1.
Q6. ANSWERED: an unbalanced group must never happen; creation and deletion are one letter carrying both rows. No repair rule; defensive no-panic only.
Q7. ANSWERED: the whole group drags as one unit, including to the other page. The group_start row is the drag handle. Single blocks can be dragged into and out of a group.
Q8. ANSWERED: a group is never empty, it is removed automatically when its last child leaves (doc 2 H19). "Delete group" is targeted by the caret (answered). ANSWERED (AI's reading of "removes the group", confirm if wrong): it removes only the two group rows, the children stay. If the caret is not inside any group, show a popup like the "click into a block first" one.
Q9. ANSWERED: the group_start row is the header, holding editable text, with the show/hide button to its left.
Q10. ANSWERED: Enter at the end of the last child puts the new block inside the group. There is no special way to add a block after a group: the user drags a block out, so the drag box must allow a drop after a group's group_end, including at the very end of the page (doc 2 H18).
Q11. ANSWERED: cut/delete removes the text like normal; an emptied group is deleted. Markers cannot sit in group_start text (placement skips it).
Q12. Is Android in scope for this feature, or only web, with Android docs updated afterwards (GENERAL_TODO asks every feature to be reflected in the Android docs)? Old Android clients must at least not crash on group rows.
Q13. ANSWERED: refuse with a popup and write nothing when the marker range touches an existing group (starts inside one, ends inside one, fully contains one, or lies inside one). No range adjustment. See doc 2 decision 13.
Q14. ANSWERED: a marker range that includes the title row does not refuse; the title is ignored and the rest grouped.
Q15. AI RECOMMENDATION, needs the user's okay (the first estimate in session 2 was wrong, see doc 2 corrections). Decision 8 stands: the row kind and hide_group live in the row's METADATA, one JSON string per row, for example {"kind":"group_start","hide_group":false}. It is cheaper than first thought: yrs can edit meta after creation (EditTarget::Meta) and the EditBlock love letter already carries the edit target, so there is no new yrs function and no new letter variant. Remaining work (Option A): (1) a mirror column holding the raw meta string, as schema version 4 in client_table_blueprints/src/web_migrations (migrations exist, the step is unread), plus a new parameter in new_every_block_in_existence_row. (2) meta on ReconcileOp::Insert and a new ReconcileOp::UpdateMeta, and on FinalBlock and ExistingBlock, built from the yrs Block.metadata that merge_page.rs reconcile() already holds. These are uniffi types, so the Kotlin bindings and Android change. (3) BlockRow gets a raw meta field, and a pure fn derives the kind. (4) a meta argument on push_add_block and PendingWrite::AddBlock. (5) the builder's edit_block and the executor's edit path must support EditTarget::Meta without overwriting the mirror's content column (the executor writes content unconditionally today, builder edit_block.rs UNREAD). Option B, not recommended: JSON in the row's CONTENT. No migration, no ReconcileOp change, no uniffi change, but content is a text CRDT so concurrent toggles can merge character by character, group rows leak into copy, search, links and export as text, and old clients show the JSON. Meta is a plain string value in a yrs map (last writer wins per key), so A should not have the merge problem (UNVERIFIED until yrs_wrapper/text_edit.rs is read). Both options share one cost: an old Android client sees a group row as an empty text block (Q12). Gates phase 1.
Q15 UPDATE (third batch): Option A shrank on the yrs, builder and love letter side and grew on the web side. Verified: a Meta edit is a whole-string overwrite (last writer wins), so A has no concurrent-toggle problem. The remaining work is in doc 2 "Third batch" and the Phase 1 step order below. NEW Option C (unverified): no mirror column, meta only on FinalBlock, and the load path reads meta from the yrs doc. It skips the migration, the executor insert change, new_every_block_in_existence_row, ExistingBlock and ReconcileOp. Decide A or C after reading page_loading_logic.rs and reads_wrapper/pages.rs. AI leans C if the load path already holds a boss, A otherwise. Not confirmed by the user.
Q15 UPDATE 2 (fourth batch): Option C is much smaller to compile (FinalBlock only, no uniffi change on ExistingBlock, no migration, no z_db change) and the remote toggle path was checked and works once the refresh compares meta (doc 2, Fourth batch). Option A may also need a new z_db add-column op. AI still leans C, conditional on the load path having a boss (page_loading_logic.rs, unread). Costs of C to tell the user: the mirror (and SQL over it) never knows which rows are group rows, and every reader of meta goes through yrs. Not confirmed by the user.
Q16. ANSWERED: merge across the edge into the nearest real block above. The group_start is editable text, so the first child merges into the group_start's text; the block after a group merges into the last child (it becomes a child).

## Status (2026-12-15)

Phases 1-5 are implemented on web (see AI_UPDATES_THIS_DOC_EVERY_SESSION.md, 2026-12-14). Phase 6 open: Android bindings/docs (handed to the Android AI), export/import shape. Phases below kept as the design record.

## Phases (provisional)

Phase 0. Answer Q1 to Q5. Read the not-yet-read files in doc 1 (merge_plan.rs, yrs block fns, love_letter, drag box files, main_for_marker_actions.rs).

Phase 1. Data model and storage.
Session 2 findings that shape this phase: the mirror has no meta, ReconcileOp has no meta or kind, push_add_block takes no meta, and a meta edit needs no new op or letter variant if the builder's edit_block supports EditTarget::Meta (doc 2 corrections section) (doc 2, findings section). Creating a group_start or group_end row needs the kind to reach yrs, the mirror insert (and ReconcileOp::Insert for the receiving device), BlockRow, and the batcher's AddBlock entry or the non-batched ui_ops::add_block. Q15 decides how much of that is needed.
- Add a row kind (Text, GroupStart, GroupEnd; title stays as is_title) to BlockRow and the read in reads_wrapper/blocks.rs.
- Carry the kind through yrs, builder ctx, executor insert, mirror, love letter handling (shape depends on Q5).
- Mirror column for the raw meta string: a new schema version in client_table_blueprints/src/web_migrations (versions 0 to 3 exist, the step code is unread) and a new parameter in new_every_block_in_existence_row.
- The hide_group toggle is an EditBlock with EditTarget::Meta. yrs (edit_text_block) and the EditBlock love letter already support it. To verify and likely change: the builder's edit_block (accept a target and produce a meta-only edit), the executor's edit_block_requires_three_db_inserts (it writes the mirror's content column unconditionally, a meta edit has to write the meta column instead), ReconcileOp::UpdateMeta for the receiving device, and the uniffi types for Android.
- Regenerate uniffi bindings (android_output). Update Android docs.

Phase 1 UPDATE (fifth batch): the AI chose Option C. Concrete steps under C, bottom up:
1. builder merge_page.rs: FinalBlock gains `metadata: String`, filled at the FinalBlock construction (around line 206) from the yrs Block.metadata. Clone it before b.text is moved. ExistingBlock, ReconcileOp, the executor and the mirror stay untouched.
2. builder: new edit_block_meta(yrs, block_id, new_meta, session_id) with a new uniffi record, and a matching executor op that writes only the pages blob and the love letter (no mirror column). Not needed for a first version without the hide toggle.
3. web_interface: BlockRow gains `meta: String`. Update the literals: on_split.rs line 80 (""), reads_wrapper/blocks.rs line 55 (""), the remote apply file line 249 (b.metadata).
4. load_offline: after get_all_blocks_for_page, read boss.get_entire_page() and copy metadata onto the rows by block id, then page.blocks.set.
5. refresh_open_page_if_matches compares meta as well as id and content.
6. PendingWrite::AddBlock, push_add_block and flush.rs get a meta argument (flush.rs passes String::new() today). Single caller each: on_split.rs:43 and flush.rs:68.
7. Android: the FinalBlock uniffi change breaks the Kotlin bindings of data_builder, regenerate them.
The older step list below is the Option A version, kept for reference.

Phase 1 step order (third batch, bottom up so each step compiles). Items marked [A only] are skipped under Option C, [C only] are skipped under Option A.
1. [A only] client_table_blueprints: a META SchemaColumn, an entry in new_table_every_block_in_existence, a parameter in new_every_block_in_existence_row, schemas/version4.rs with arms in current.rs and update_from_old_schema.rs, a Version4 variant, a bumped CURRENT_VERSION. Existing rows get "". Read in session 2: version0's column list is shared by versions 0 to 3 and has been edited in place, so version4 needs its own list. Still open: whether an add-column db op exists in z_db (read protocol/src/payload/update.rs, create.rs, db/src/migration.rs, migration_template/src/schemas/version4.rs). If it does not, this step also grows into a z_db change.
2. builder: add meta to FinalBlock (both options), built from the yrs Block.metadata that reconcile() in merge_page.rs already holds. [A only] add meta to EveryBlockInExistenceInsertCtx (fill it in add_block from block_meta_data and in create_page), ExistingBlock and ReconcileOp::Insert, plus a new ReconcileOp::UpdateMeta. Both options: new edit_block_meta with EverythingForEditBlockMeta (the mirror write inside it is A only).
3. executor: [A only] insert_block_row takes meta (callers: insert_single_every_block_row, insert_into_every_block_in_existence twice, apply_reconcile_op), update_every_block_meta, an UpdateMeta arm in merge_plan.rs. Both options: edit_block_meta_requires_three_db_actions in operations.rs, exported.
4. web_interface: BlockRow gets meta: String (raw, a pure fn derives the kind). Update the three literals: on_split.rs line 80 (meta ""), reads_wrapper/blocks.rs line 55, the remote apply file line 249 (from FinalBlock.meta). PendingWrite::AddBlock, push_add_block and flush.rs get a meta argument (flush.rs passes String::new() today) and every push_add_block caller is updated. refresh_open_page_if_matches compares meta as well as id and content. [A only] meta in the column lists of reads_wrapper plus destruct_meta. [C only] the load path reads meta from the boss.
5. ui_ops: edit_block_meta under run_exclusive, used by the hide toggle.
6. Android: regenerate the Kotlin bindings of data_builder and client_table_blueprints. New record fields and a new ReconcileOp variant break constructors and exhaustive matches there.
Creating a group (phase 5): AI proposal, not confirmed: two push_add_block calls (one flush, one transaction, rows inserted locally first like on_split). The alternative is two non-batched ui_ops::add_block calls (two transactions, no optimistic row, the id is generated by the callee). A failing flush locks the app either way the batcher is used.

Phase 2. Pure group structure module with unit tests.
- Input: the page's rows in order plus collapse state. Output: skippable rows, group spans, next/previous caret-eligible row, balanced check.
- Must tolerate unbalanced input (doc 2 H10). No panics.
- Test in the style of keys.rs.

Phase 3. Caret and structural callbacks (the user's stated first problem).
- on_navigate uses the module to skip marker rows and hidden children.
- on_merge_with_above and on_delete_request never target a marker row, and their "only one normal block left" count ignores markers.
- on_split: for Enter at the end of the last child nothing changes, the new block lands before group_end (decided, Q10).
- Each path still ends with exactly one focus::* call.
- After any op that removes a child (delete, merge, drag out, marker delete or cut), run the shared "remove emptied group" step right after it (doc 2 H19). Deletes are not batcher entries (PendingWrite is only Edit and AddBlock), so this is two sequential ui_ops::delete_block calls, two transactions, not atomic, unless a PendingWrite::DeleteBlock or a multi-delete op is added (decide in phase 1).
- Concrete changes (code read in session 2):
  - on_navigate: replace `idx+1` and `idx-1` with the pure module's "next caret-eligible row from idx in direction d". The landing is still focus::at_start going down and focus::at_end going up. No eligible row means focus::stay.
  - on_merge_with_above: when the row above is a group row (start or end), call focus::stay and never reach the empty-above delete branch (Q16 proposal). Keep the title rule as is.
  - on_delete_request: count only text rows (not title, not group rows) for the "only one normal block" refusal. After the delete, the caret goes to the previous eligible row above (module), not `block_above`. If the deleted block was the last child, run the shared emptied-group removal in the same flush (decision 12).
  - on_split: no caret change, but its BlockRow literal gets the new kind field.
  - Compile breaks from adding a field to BlockRow (rg, verified): on_split.rs line 80 (insert_row_after), reads_wrapper/blocks.rs line 55, and owner_of_interacting_with_server/main_for_applying_love_letter_from_server_to_app.rs line 249 (the remote apply path, probably built from the merge plan's final_blocks, unread). rows.rs is the definition.
- Optional safety net: place_caret falls through to the nearest eligible row instead of waiting 2000 ms on a row with no editor.

Phase 4. Rendering and layout (touches bbox code, tell the user first).
- BlockRenderInput gains the kind. Marker rows render a header (show/hide button, optional label per Q9) and footer instead of a CodeMirror editor, and register no EditorHandle.
- Box behind the children, inner inset, nicer styling than the spike (own CSS).
- layout.rs: group extent, collapsed children take zero height and are skipped in the stack. Check rapier rebuild and heights.rs.
- Marker rows are not draggable by themselves. The whole group drags as one unit (decided), through its header. The drag box must treat group_start, children and group_end as one draggable, and MoveEvent and on_move must move many rows (doc 2 H17).
- Collapse comes from the group_start metadata, so it can change from a remote letter. If the caret is in a child that becomes hidden, it has to move (rule needed, doc 2 H16).

Phase 5. Creating and removing groups.
- UI per Q1: a "Group" button in MarkerMenu (marker_cmp.rs), next to Copy/Cut/Delete, backed by a new group_selection callback in MarkerMenuHandles (special_menu/internally_shared.rs, built in drag_reorder_container.rs, where blocks, last_edit and open are all in scope). "Delete group" is caret-targeted (target = the group area containing last_edit.block_id) and cannot live in MarkerMenu, which needs both markers. It gets its own special-menu entry: a "delete group" keyword special-cased like MARKER_KEYWORD in special_menu/core.rs, with a new GroupMenuHandles prop on SpecialMenu (AI proposal, doc 2 corrections section).
- Group = refuse check first, then two add_block ops in one batcher flush. Refuse check (decision 13): take the block ids from selection_segments() (first to last, whole blocks). Show a popup and write nothing when any of those rows is a group_start or group_end, or when the first or last block sits inside a group span (uses the Phase 2 pure module). The start row goes Between{above: row above the first block, below: first block}, the end row Between{above: last block, below: row below it, or AtEnd}. Both rows go in one flush so no device sees a half group from our side. Ungroup/delete per Q8.
- Cut and Delete (remove_selection) need a rule for group rows inside the range (Q11). Today they would delete them one by one and leave unbalanced groups.

Phase 6. Sync integrity and wrap-up.
- Repair rule for unbalanced groups per Q6, tolerated by every earlier phase.
- Export/import shape (server side).
- Android docs: what Android can reuse, what it must implement.
- Runtime test checklist: arrow through a group, collapsed group skipped, Backspace after a group, Enter at the end of the last child, split above and below a group, drag block in and out, reload, two devices with one deleting a marker.

## Out of scope for now

- Nested groups (decided: not supported).
- Redesigning the drag box beyond what groups need.
