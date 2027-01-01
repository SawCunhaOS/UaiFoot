# Sources

- The skeletons in `scripts/letters.py` and the pixels in `assets/pixel-base.txt` were drawn for this project. No font was copied.
- Building the file: fontTools (https://github.com/fonttools/fonttools, MIT). Joining and cutting shapes: skia-pathops (https://github.com/fonttools/skia-pathops, BSD). Reading the photo: OpenCV (Apache 2.0) and NumPy (BSD). They are installed when the script runs; none comes in this repository.
- Changing an open font, renaming it and keeping its license: https://openfontlicense.org/ofl-faq/
- Spacing: this project's own method. It averages the open space beside each letter and tightens the pairs that stay loose, such as `AV` and `To`. A type designer still does it better.
- Not tested: a real photo of handwriting (only a simulated one, tilted and with shadow), and the files inside Unity and Unreal.
