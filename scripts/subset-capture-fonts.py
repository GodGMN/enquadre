"""Regenerate the capture overlay's typefaces from the bundled editor fonts."""
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

fonts = Path(__file__).resolve().parents[1] / "assets" / "fonts"
# Selection labels are English button names. Coordinates, dimensions and the countdown
# use decimal digits and punctuation. The editor uses the complete fonts for user text.
for name, text, dest in [
    ("Inter-Medium.ttf", "CopySaveEdit", "capture-labels.ttf"),
    ("JetBrainsMono-Medium.ttf", "0123456789-, ×", "capture-numbers.ttf"),
]:
    face = TTFont(fonts / name, recalcTimestamp=False)
    options = subset.Options()
    options.name_IDs = ["*"]
    options.layout_features = ["*"]
    glyphs = subset.Subsetter(options=options)
    glyphs.populate(text=text)
    glyphs.subset(face)
    face.save(fonts / dest)
