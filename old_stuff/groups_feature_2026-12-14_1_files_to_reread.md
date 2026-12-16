# Groups feature: files to re-read after an AI memory reset

Written 2026-12-14 (session 1), updated in session 2. Doc 1 of 3.
Doc 2 = knowledge and decisions. Doc 3 = implementation plan (draft).

Workspace: /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization
Reference spike: /home/zakke/ProgStuff/zakken_spikes/groups

## How to use this doc

1. Read docs 2 and 3 first. Decisions in doc 2 are settled, do not relitigate them.
2. Run `t` on the workspace to get the cwd and tree. Build every path from it.
3. Pick the tiers below that match the task. Each tier is ONE cat command, one paste into zap.
4. The clipboard is overwritten by every read, so run one command at a time and paste each result back.
5. Code beats docs. Several older docs are stale (see "Stale docs").

## Tier A: orientation (always)

    t /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/groups_feature/2_knowledge_and_decisions.md /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/groups_feature/3_implementation_plan.md /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/CONTEXT.md /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/CURRENT_STATE.md /home/zakke/ProgStuff/ZakkeN/docs/coding_style.md

Newest session notes (newest entry is at the top of the file):

    read /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/AI_UPDATES_THIS_DOC_EVERY_SESSION.md 1:60

Not read in session 1: coding_style.md. Read it before writing code (naming vocabulary: handle, wrapper, core, main, shared, guard, plex, bbox).

## Tier B: block data model, persistence, sync

Use for: where a group row is stored, what a row looks like, how ops reach db and love letters.

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/complex_state/rows.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/page_state.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/db/reads_wrapper/blocks.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/db/ui_ops/blocks.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/db/ui_ops/move_block.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/data_builder_for_operations_that_need_to_be_correct/src/add_block.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/data_builder_for_operations_that_need_to_be_correct/src/move_block.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/data_builder_for_operations_that_need_to_be_correct/src/delete_block.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/executor_of_what_the_builder_built_because_the_builder_shouldnt_touch_the_db/src/page_executor/table_writes_internals/every_block.rs

Not read in session 1 but needed for the storage decision (how a received letter becomes a mirror row):

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/executor_of_what_the_builder_built_because_the_builder_shouldnt_touch_the_db/src/page_executor/merge_plan.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/executor_of_what_the_builder_built_because_the_builder_shouldnt_touch_the_db/src/page_executor/operations.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/data_builder_for_operations_that_need_to_be_correct/src/shared.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/data_builder_for_operations_that_need_to_be_correct/src/uniffi_exports.rs

Sibling crates (yrs block functions, love_letter enums). Trees were read in session 2. yrs: src/yrs_wrapper/{mod,types,keys,block_lookup,boss,frac_position,text_edit,snapshots,apply_update}.rs, src/yrs_active_pages.rs, tests/move_block_tests.rs. love_letter: src/{sketch,letter,broken_heart,build_a_love_letter,bytes,lib}.rs. client_table_blueprints: src/tbl_every_block_in_existence.rs, src/web_migrations/{schemas/version0..3.rs, schemas/current.rs, update_from_old_schema.rs, main_for_bringing_the_db_to_the_newest_schema_version.rs}, BREAKING_CHANGES.md. Contents read in the second batch of session 2: yrs_wrapper/{mod,types,keys,block_lookup,boss}.rs, love_letter sketch.rs and letter.rs. Everything else listed here is still unread. The trees can be re-run with:

    t /home/zakke/ProgStuff/ZakkeN/yrs
    t /home/zakke/ProgStuff/ZakkeN/love_letter

yrs block functions all live in yrs/src/yrs_wrapper/boss.rs (insert_new_block, insert_new_block_with_preexisting_id, edit_text_block, delete_block, move_block, set_frac_position, get_frac_position_of_block, read_block_meta, read_block, get_entire_page). love_letter variants are in love_letter/src/sketch.rs (LoveLetterSketch) and letter.rs (LoveLetter, the same plus snapshot_of_edit).

## Tier C: caret, keys, input queue (the "caret in the way" problem)

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/complex_state/page_input_queue/queued_input.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/complex_state/page_input_queue/focus.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/complex_state/page_input_queue/editor_handles_registry.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/page_input_executor/main_for_applying_queued_page_input_in_order.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/page_input_executor/decide_and_apply_one_key_press_on_the_target_editor.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/page_input_executor/place_caret_in_block_once_its_editor_is_ready.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/markdown_conversion/keys.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/markdown_conversion/markdown_conversion.rs

The structural callbacks (they decide which block the caret goes to):

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/main_content/callbacks/on_navigate.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/main_content/callbacks/on_merge_with_above.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/main_content/callbacks/on_delete_request.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/main_content/callbacks/on_split.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/main_content/callbacks/on_move.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/main_content/main_content.rs

complex_state/caret/ is empty (session 2: tree and ls both show nothing), skip it. Not read yet: page_input_queue/editor_handle.rs, page_input_queue_main.rs, task_that_owns_the_page_input_queue.rs, markdown_js/src/input_capture.js, editor.js.

## Tier D: container, drag box, layout (the box-around-children problem)

Rule from the existing docs: bbox_drag_reorder_container/drag_reorder_black_box/ and markdown_conversion/ are "bbox" code the user has not reviewed. If a feature needs changes inside them, tell the user BEFORE changing.

Read in session 1:

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_container.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/my_block_content.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/marker_state.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/types.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/sync.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/layout.rs

NOT read yet, needed before any layout or drag work:

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/drag_reorder_black_box.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/rebuild.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/write_back.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/heights.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/black_box_state.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/mouse.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/apply_move.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/drag_state.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/cascade.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/rapier_world.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/drag_reorder_black_box/drag_reorder_black_box.css

Text selection markers and the special menu (the likely home of a "make group" action). Read in session 2: marker_state.rs, main_for_marker_actions.rs, marker_cmp.rs, drag_reorder_container.rs, my_block_content.rs, rows.rs, page_state.rs. Still unread: special_menu/core.rs and special_menu/internally_shared.rs (MenuOption enum, MarkerMenuHandles). The command below re-reads all of them, trim it to the two unread files if only those are needed:

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/main_for_marker_actions.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/special_menu/core.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/special_menu/internally_shared.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/special_menu/cmp/marker_cmp.rs

## Tier E: the spike (visual reference only)

    cat /home/zakke/ProgStuff/zakken_spikes/groups/src/app_main.rs /home/zakke/ProgStuff/zakken_spikes/groups/src/main.rs /home/zakke/ProgStuff/zakken_spikes/groups/css/global.scss

The spike is ~80 lines. It only renders a nested tree with a show/hide button. It has no caret, no editing, no ordering, no sync. Do not expect more from it.

## Stale docs (trust code over these)

- web_interface/drag_cont_and_markdown_stored_context.md names caret_owner.rs and caret_handlers_registry.rs. They are gone. Caret placement is now the page input queue (complex_state/page_input_queue/) plus the executor (page_input_executor/). Its special-menu file list is also old (tree shows cmp/link_to_existing.rs, link_to_new.rs, marker_cmp.rs). It does not mention the text markers (marker_state.rs).
- CURRENT_STATE.md and CONTEXT.md are append-only with dated updates. Later entries override earlier ones. Example: "dev sidebar has two buttons" is out of date.
- AI_UPDATES_THIS_DOC_EVERY_SESSION.md: newest entry on top. The 2026-12-13 entry is the best description of how input reaches editors.

## Read log, session 2 (what was actually pasted, so the next session does not re-read it)

Read: the five orientation docs, the three spike files, rows.rs, page_state.rs, marker_state.rs, main_for_marker_actions.rs, drag_reorder_container.rs, my_block_content.rs, special_menu/cmp/marker_cmp.rs, special_menu/internally_shared.rs, navigation_request.rs, page_executor/merge_plan.rs, page_executor/operations.rs, builder add_block.rs and shared.rs, db/reads_wrapper/blocks.rs, callbacks on_navigate, on_merge_with_above, on_delete_request, on_split, page_input_queue/focus.rs, markdown_conversion.rs. complex_state/caret/ is empty.

Still to read, in priority order (the second batch of session 2 covered items 1 and 2 and most of 4 and 5, and half of 3; the "Next reads" section below is the up-to-date list):
1. yrs: yrs_wrapper/{mod,types,keys,block_lookup,boss}.rs. Can yrs set block meta after creation, where is_title comes from.
2. love_letter: sketch.rs, letter.rs. Frozen variant order, where a meta-change variant would go.
3. builder merge_page.rs (where ReconcileOp::Insert is built), executor every_block.rs, client_table_blueprints tbl_every_block_in_existence.rs (schema, migration cost).
4. batcher: db/batcher/types.rs, complex_state/batcher_handle.rs, db/ui_ops/blocks.rs (push_add_block has no meta argument), db/reads_wrapper/destruct.rs.
5. special_menu/core.rs and special_menu/cmp/mod.rs (where "delete group" goes), page_input_executor/place_caret_in_block_once_its_editor_is_ready.rs, page_input_queue/editor_handles_registry.rs (caret safety net).
6. owner_of_interacting_with_server/main_for_applying_love_letter_from_server_to_app.rs (how a remote change reaches page.blocks).
7. Before any drag or layout work: the drag box files listed in Tier D as NOT read.

## Next reads (end of session 2, second batch)

Read in the second batch: yrs_wrapper/{mod,types,keys,block_lookup,boss}.rs, love_letter sketch.rs and letter.rs, builder merge_page.rs, executor every_block.rs and operations.rs, db/batcher/types.rs, complex_state/batcher_handle.rs, db/ui_ops/blocks.rs, special_menu core.rs and cmp/mod.rs, place_caret_in_block_once_its_editor_is_ready.rs, trees of yrs, love_letter and client_table_blueprints, and the `rg` for BlockRow literals.

DONE in the third batch of session 2: both cat commands below were run and pasted (text_edit.rs, builder edit_block.rs and delete_block.rs, batcher flush.rs, the remote apply file, reads_wrapper/destruct.rs, tbl_every_block_in_existence.rs, schemas/current.rs, version3.rs, update_from_old_schema.rs, main_for_bringing_the_db_to_the_newest_schema_version.rs, BREAKING_CHANGES.md). Their findings are in doc 2, section "Third batch". Do not re-read them unless the code changed. The current list is under "Next reads, fourth batch" below.

    cat /home/zakke/ProgStuff/ZakkeN/yrs/src/yrs_wrapper/text_edit.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/data_builder_for_operations_that_need_to_be_correct/src/edit_block.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/data_builder_for_operations_that_need_to_be_correct/src/delete_block.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/db/batcher/flush.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/owner_of_interacting_with_server/main_for_applying_love_letter_from_server_to_app.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/db/reads_wrapper/destruct.rs

    cat /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/src/tbl_every_block_in_existence.rs /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/src/web_migrations/schemas/current.rs /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/src/web_migrations/schemas/version3.rs /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/src/web_migrations/update_from_old_schema.rs /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/src/web_migrations/main_for_bringing_the_db_to_the_newest_schema_version.rs /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/BREAKING_CHANGES.md

Later, before phase 3 and phase 4: callbacks/on_move.rs, db/ui_ops/move_block.rs, markdown_conversion/cm.rs (can a marker sit in the title), then the drag box files listed in Tier D as NOT read.

## Next reads, fourth batch (end of session 2)

Status: the migration cat, `t /home/zakke/ProgStuff/z_db` and the rg were run and pasted (findings in doc 2, "Fourth batch"). Fifth batch (DONE, pasted in session 2): page_loading_logic.rs, writes.rs, reads_wrapper/pages.rs, create_page.rs, import_page.rs, z_db protocol/src/payload/update.rs and create.rs, z_db db/src/migration.rs, migration_template version4.rs. Findings are in doc 2, "Fifth batch". Do not re-read them. (Superseded, already read in the fifth batch:)

    cat /home/zakke/ProgStuff/z_db/protocol/src/payload/update.rs /home/zakke/ProgStuff/z_db/protocol/src/payload/create.rs /home/zakke/ProgStuff/z_db/db/src/migration.rs /home/zakke/ProgStuff/z_db/migration_template/src/schemas/version4.rs

Original fourth-batch description follows.

What these settle: Option A (mirror column) or Option C (meta only on FinalBlock, read from the yrs doc on load), what a schema version 4 needs, what meta the other block-creating paths pass, and every compile site a new meta argument touches.

Migrations (is version0's every_block column list shared, is there an add-column db op, what the FTS table indexes):

    cat /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/src/web_migrations/schema_versions.rs /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/src/web_migrations/schemas/version0.rs /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/src/web_migrations/schemas/version2.rs /home/zakke/ProgStuff/ZakkeN/client_table_blueprints/src/web_migrations/helpers.rs

    t /home/zakke/ProgStuff/z_db

Load path, writes, other meta sources:

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/main_content/page_loading_logic.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/db/writes.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/db/reads_wrapper/pages.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/data_builder_for_operations_that_need_to_be_correct/src/create_page.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/data_builder_for_operations_that_need_to_be_correct/src/import_page.rs

Compile sites (run from the workspace folder):

    rg "push_add_block|add_block_unflushed|new_every_block_in_existence_row|EveryBlockInExistenceInsertCtx|FinalBlock|ExistingBlock" web_interface/src data_builder_for_operations_that_need_to_be_correct/src executor_of_what_the_builder_built_because_the_builder_shouldnt_touch_the_db/src

## Next reads, sixth batch (before phase 3 and 4, caret and layout)

What these settle: how a drag becomes MoveEvent and then a db move (group drag), what a caret needs to be placed (EditorHandle), whether a text marker can sit in the title (cm.rs), and what LastEditInfo holds.

    cat /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/leptos_components/main_content/callbacks/on_move.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/db/ui_ops/move_block.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/complex_state/page_input_queue/editor_handles_registry.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/complex_state/page_input_queue/editor_handle.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/markdown_conversion/cm.rs /home/zakke/ProgStuff/ZakkeN/cqrs_state_synchronization/web_interface/src/bbox_drag_reorder_container/shared_internally.rs

After that: the drag box files listed in Tier D as NOT read, one batch, before any layout work.

## Skip list

Do not cat: vendor/, android_output/, zdb_web_output/, target/, markdown_web_output/cm_bridge.js (generated). Reconnect, login, reconcile-page and dev-panel code is unrelated to groups.
