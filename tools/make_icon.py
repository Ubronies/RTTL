"""Рисует иконку RTTL (надпись на ледяном градиенте) -> assets/icon.png + assets/icon.ico. Запуск: python tools/make_icon.py"""
import pathlib
from PIL import Image, ImageDraw, ImageFilter, ImageFont

S = 1024
out = pathlib.Path(__file__).resolve().parent.parent / "assets"

# фон: скруглённый квадрат с вертикальным градиентом
grad = Image.new("RGBA", (S, S))
top, bot = (14, 165, 233), (23, 37, 84)
for y in range(S):
    t = y / (S - 1)
    grad.paste(tuple(int(a + (b - a) * t) for a, b in zip(top, bot)) + (255,), (0, y, S, y + 1))
mask = Image.new("L", (S, S))
ImageDraw.Draw(mask).rounded_rectangle((40, 40, S - 40, S - 40), radius=230, fill=255)
img = Image.new("RGBA", (S, S))
img.paste(grad, mask=mask)

# надпись RTTL по центру с мягким свечением
font = ImageFont.truetype(r"C:\Windows\Fonts\seguibl.ttf", 330)
txt = Image.new("RGBA", (S, S))
ImageDraw.Draw(txt).text((S / 2, S / 2), "RTTL", font=font, fill=(240, 249, 255, 255), anchor="mm")
img.alpha_composite(txt.filter(ImageFilter.GaussianBlur(30)))
img.alpha_composite(txt)

img.resize((256, 256), Image.LANCZOS).save(out / "icon.png")
img.save(out / "icon.ico", sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])
