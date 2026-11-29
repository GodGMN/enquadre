#!/bin/bash
# The built-in macOS tool: turns on its Cmd+Shift+4 shortcut (symbolic hotkey 30) for the run,
# then puts the previous setting back. The tool has no resident process, so no memory sample.
set -u
apply=/System/Library/PrivateFrameworks/SystemAdministration.framework/Resources/activateSettings
restore() {
  defaults write com.apple.symbolichotkeys AppleSymbolicHotKeys -dict-add 30 "<dict><key>enabled</key><false/><key>value</key><dict><key>parameters</key><array><integer>52</integer><integer>21</integer><integer>1179648</integer></array><key>type</key><string>standard</string></dict></dict>"
  "$apply" -u
}
trap restore EXIT
defaults write com.apple.symbolichotkeys AppleSymbolicHotKeys -dict-add 30 "<dict><key>enabled</key><true/><key>value</key><dict><key>parameters</key><array><integer>52</integer><integer>21</integer><integer>1179648</integer></array><key>type</key><string>standard</string></dict></dict>"
"$apply" -u
~/bench-mac/run-tool.sh builtin "" cmd+shift+4 ~/bench-mac/results
