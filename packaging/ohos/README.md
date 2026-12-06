# GridCraft for OpenHarmony

The host follows PhotoCraft and PdfCraft's OpenHarmony integration. `apps/gridcraft/src/lib.rs`
and `src/ohos/` contain the application host; `apps/gridcraft-ohos` contains only the Ability
registration macro. The desktop entry point is unchanged. The shim uses `unsafe_code = "deny"`
for the macro expansion; the application and the rest of the workspace retain `"forbid"`.

Requirements: stable Rust with `aarch64-unknown-linux-ohos`, DevEco Studio's OpenHarmony SDK,
Node/ohpm/hvigor from DevEco Studio, and the same `openharmony-ability` ArkTS checkout used by
PhotoCraft/PdfCraft at `../openharmony-ability` (override with `OPENHARMONY_ABILITY_DIR`). Rust
Ability dependencies come from crates.io. `DEVECO_HOME` defaults to
`/Applications/DevEco-Studio.app/Contents`.

Build the native library:

```sh
OHOS_NDK_HOME=/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony \
  ./packaging/ohos/build-rust.sh --features ohos-control
```

Build an unsigned HAP:

```sh
./packaging/ohos/build-hap.sh --features ohos-control
```

Both scripts use `cargo build --locked`. Generated ArkTS files, plugin copies, icons and build
outputs stay in `target/gridcraft-hap`; the save-picker patch only touches those copies. The
bundle is `ai.storyteller.gridcraft`, loads `libgridcraft_ohos.so`, and uses the existing GridCraft
256 px icon. Output: `target/gridcraft-hap/entry/build/default/outputs/default/entry-default-unsigned.hap`.
These scripts only build packages; they do not connect to or install on a device.

The host uses the Ability's preferences directory for `logs/`, `ui.ron`, `ui.json`, `prefs.json`
and `file-grants.json`. Open and picture pickers deliver bounded file contents asynchronously
through the existing `Services` inboxes. Imported workbooks use Save As to choose their output.
The host returns a receiver from `Services::save_dialog` so the frame loop continues while the picker is open.
Save/export requests the destination folder's persistent read/write grant before the engine's
atomic temporary-file replacement. Canceling the picker leaves the destination untouched. Saved
grants are reactivated at startup. Launch and subsequent Want file URIs open through the engine.
Clipboard writes publish HTML and plain text together; reads request `READ_PASTEBOARD`. URL
opening uses the Ability's URL plugin. Floating egui viewports stay embedded in one Ability
window, and wgpu defaults to GLES unless `WGPU_BACKEND` is set. CJK fallback fonts are read from
the installed system, including HarmonyOS Sans SC and TC; no fonts are packaged.

`ohos-control` is opt-in and intended for validation builds. It embeds the randomly generated
256-bit token from `target/ohos-validation/control.token` (created with mode 0600), starts the
existing authenticated control server on loopback port 7878, and writes `control.json` in the
preferences directory with its port and token. Control file operations use the `agents/` subdirectory there. The build exports
`GRIDCRAFT_OHOS_CONTROL_TOKEN_FILE` for the host to include. Do not distribute a validation HAP
or its token as a production build. Omit the feature for a normal build.

Validation here covers compilation and packaging. Picker UI, clipboard permission prompts,
Want delivery, rendering and lifecycle behavior still require separate runtime validation.

## Embedding in another application

A host may set `Services::branding` to `gridcraft_ui_egui::Branding { name, icon_png,
attribution }`. The window title, Product Information and About use that identity; About keeps
the upstream contributor/model credits and displays the host's attribution instead of upstream
product/community links. With `None`, the existing GridCraft identity is preserved.

Install the shared UI runtime with `gridcraft_ui_egui::framework::install_embedded(&cc.egui_ctx, app_id)` before
`SheetApp::setup_context_for_language`, using the same app id as the root viewport. In the eframe host, call `sheet.before_input(ctx)` after
`sheet.raw_input_hook(ctx, input)`, `sheet.close_path(ctx)` after `sheet.logic(ctx)`, and
`framework::before_ui(ui.ctx(), &*frame)` before `sheet.ui(ui)`. See `apps/gridcraft/src/ohos/mod.rs`.
