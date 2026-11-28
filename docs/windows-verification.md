# Windows verification

## Framework and capture

The initial GPUI 0.2.2 build on C: stopped with Windows error 112, insufficient disk space. The native x64 retry built on D: and passed the bitmap, drag, and focus checks. The probe rendered a captured 220 × 160 bitmap with the expected color boundary, received down, move, and up events at the expected points, and accepted Escape. The native test-pattern window regained foreground focus when the probe closed.

Enquadre's editor uses GPUI for the canvas, toolbar, tool settings and input. Win32 provides the tray, global shortcut, selection overlay, clipboard and PNG save dialog. GDI BitBlt freezes the virtual desktop into one bitmap before the overlay appears. The overlay and drag coordinates use per-monitor DPI awareness. The editor composes annotations in original image pixels, then GPUI scales the composed bitmap for display. PNG and clipboard output use the same composition.

ShareX informed the frozen selection, dimming and gesture behavior. edit.here informed the canvas-first layout, toolbar and tool-specific settings. Enquadre uses original code and visuals.

- ShareX source for [desktop capture](https://github.com/ShareX/ShareX/blob/develop/ShareX.ScreenCaptureLib/Screenshot.cs), [selection overlay](https://github.com/ShareX/ShareX/blob/develop/ShareX.ScreenCaptureLib/Presentation/RegionCapture/RegionSelectionOverlay.cs) and [blur annotation](https://github.com/ShareX/ShareX/blob/develop/ShareX.ImageEditor/Core/Annotations/Effects/BlurAnnotation.cs).
- edit.here source for [image editor](https://github.com/opencoredev/edit.here/blob/main/apps/web/src/editors/image/ImageEditor.tsx), [toolbar and options](https://github.com/opencoredev/edit.here/blob/main/apps/web/src/editors/image/ImageDock.tsx) and [preview stage](https://github.com/opencoredev/edit.here/blob/main/apps/web/src/editors/image/PreviewStage.tsx).

## Check environment

Windows 10 Pro x64, build 19045, with three displays at 96 DPI. One display bordered the primary on the left at negative X coordinates. The locked x64 release was built on D: and tested from the portable executable. It imports system DLLs and embeds the Common Controls v6 and PerMonitorV2 manifest. Rust formatting and Clippy with warnings denied passed.

The available host did not run Windows 11. Scaled and mixed-DPI displays and physical pen input were unavailable for verification.


## Results with the portable release

| Check | Observed |
| --- | --- |
| Global hotkey and Enter | Focused the overlay over a separate Windows test-pattern window. Enter closed it and copied the expected 100 × 80 pixels. The blue-to-gold boundary fell at column 51. |
| Escape and repeat capture | Escape dismissed the overlay, restored the test window's foreground focus, and left the Windows clipboard sequence number unchanged. The next capture succeeded. |
| Cross-monitor selection | Dragged from x = −55 to x = 65 across the secondary display on the left. The crop was 120 × 48 pixels. Neighboring pixels on each side matched the test pattern, with the display boundary at column 55. |
| Editor sessions | Applied Blur, Highlight, Arrow, Freehand and Spotlight to one 240 × 160 capture. Checked each effect at known pixels. Five undo commands restored the original at the checked points. Five redos reproduced the edited image pixel for pixel. |
| Clipboard, PNG and Paint | Pasted both the untouched and edited images into Paint after closing the capture UI or editor. Saved the Paint results and compared every pixel against the clipboard bitmap. The editor PNG also matched the edited bitmap pixel for pixel. |
| Conflict recovery and Quit | A test window held Ctrl+Alt+F9. Enquadre showed a conflict, saved Ctrl+Shift+F10 and captured with it. The Quit menu item exited the process, and the test window could then register Ctrl+Shift+F10. |
| Tray Capture and Save PNG | Chose Capture in the native menu. Used Tab and Space to save a 100 × 80 PNG directly from the overlay. The crop edge matched, the overlay closed, and the clipboard sequence number stayed unchanged. |
| Scaled editor canvas | Resized the GPUI window so a 600 × 400 capture displayed at a smaller size. Drew a highlight in the preview and checked the corresponding original image pixels in the 600 × 400 clipboard output. |

