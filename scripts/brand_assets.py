"""Resize/convert the user-provided logo; never redraw or recolor it."""
from pathlib import Path
import base64
import shutil
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
SOURCE = ASSETS / "brand/shoumirencut-source.png"


def main():
    with Image.open(SOURCE) as original:
        logo = original.convert("RGBA")
        targets = list(ASSETS.rglob("*.png"))
        targets += list((ROOT / "android-native/app/src/main/res").glob("mipmap-*/ic_launcher.png"))
        for path in targets:
            if path == SOURCE:
                continue
            with Image.open(path) as previous:
                width, height = previous.size
            if width == height:
                output = logo.resize((width, height), Image.Resampling.LANCZOS)
            else:
                output = Image.new("RGBA", (width, height), (0, 0, 0, 255))
                side = min(width, height)
                output.alpha_composite(logo.resize((side, side), Image.Resampling.LANCZOS), ((width - side) // 2, (height - side) // 2))
            output.save(path)
        master = logo.resize((512, 512), Image.Resampling.LANCZOS)
        master.save(ASSETS / "brand/shoumirencut.png")
        master.save(ASSETS / "icons/shoumirencut.ico", format="ICO", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
        shutil.copy2(ASSETS / "icons/shoumirencut.ico", ASSETS / "icons/concat.ico")
    encoded = base64.b64encode(SOURCE.read_bytes()).decode("ascii")
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 200 200" role="img" aria-label="守密人 shoumirencut">'
           f'<title>守密人 shoumirencut</title><image width="200" height="200" href="data:image/png;base64,{encoded}"/></svg>\n')
    for path in list(ASSETS.rglob("*.svg")) + [ASSETS / "brand/shoumirencut.svg"]:
        path.write_text(svg, encoding="utf-8")
    print("Generated shoumirencut icons from the supplied black logo")


if __name__ == "__main__":
    main()
