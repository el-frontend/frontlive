#!/usr/bin/env python3
"""Generate the Flive app icon and web assets from the ElFrontend SVG.

Requires rsvg-convert, Pillow and iconutil on macOS.
Usage: ./scripts/make-icon.py [preview.png]
"""
import io
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 1024


def draw(root: Path) -> tuple[Image.Image, Image.Image]:
    svg = root / "web/img/elfrontend-logo.svg"
    png = subprocess.check_output(["rsvg-convert", "-w", str(SIZE), "-h", str(SIZE), str(svg)])
    with Image.open(io.BytesIO(png)) as raster:
        rgba = raster.convert("RGBA")
    mark = rgba.crop(rgba.getchannel("A").getbbox())

    def centered(image: Image.Image, width: int) -> None:
        height = round(mark.height * width / mark.width)
        image.alpha_composite(
            mark.resize((width, height), Image.Resampling.LANCZOS),
            ((SIZE - width) // 2, (SIZE - height) // 2),
        )

    logo = Image.new("RGBA", (SIZE, SIZE))
    centered(logo, 876)

    icon = Image.new("RGBA", (SIZE, SIZE))
    ImageDraw.Draw(icon).rounded_rectangle(
        (100, 100, 923, 923), radius=185, fill="#151515", outline="#353535", width=5
    )
    centered(icon, 672)
    return icon, logo


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    icon, logo = draw(root)
    if len(sys.argv) > 1:
        icon.save(sys.argv[1])
        return

    icon.resize((256, 256), Image.Resampling.LANCZOS).save(root / "docs/icon.png")
    logo.resize((512, 512), Image.Resampling.LANCZOS).save(root / "web/img/icon.png")
    logo.resize((64, 64), Image.Resampling.LANCZOS).save(root / "web/img/favicon.png")

    with tempfile.TemporaryDirectory() as tmp:
        iconset = Path(tmp) / "AppIcon.iconset"
        iconset.mkdir()
        for size in (16, 32, 128, 256, 512):
            for scale in (1, 2):
                pixels = size * scale
                suffix = "@2x" if scale == 2 else ""
                icon.resize((pixels, pixels), Image.Resampling.LANCZOS).save(
                    iconset / f"icon_{size}x{size}{suffix}.png"
                )
        out = root / "resources/AppIcon.icns"
        subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(out)], check=True)
        print(f"Listo: {out}")


if __name__ == "__main__":
    main()
