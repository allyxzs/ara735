#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (860x460): esteira de bagagens
de aeroporto — malas (passos da jornada) andando até o scanner; no GIF
elas avançam e ganham a etiqueta ✓/✗ ao passar."""
from PIL import Image, ImageDraw, ImageFont
import os

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 860, 460

MALAS = [("navegar", True), ("afirmar", True), ("clicar", True),
         ("clicar", True), ("preencher", True), ("preencher", True),
         ("esperar", True), ("clicar", True), ("afirmar", True),
         ("afirmar", True), ("afirmar", False)]
CORES = [(192, 57, 43), (36, 113, 163), (30, 132, 73), (183, 149, 11),
         (125, 60, 152), (202, 111, 30)]


def fonte(tam, negrito=False, mono=False):
    if mono:
        nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf" if negrito
                 else "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"]
    else:
        nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
                 else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in nomes:
        if os.path.exists(n):
            return ImageFont.truetype(n, tam)
    return ImageFont.load_default()


def cena(quadro=99):
    img = Image.new("RGB", (W, H), (23, 32, 42))
    d = ImageDraw.Draw(img)
    # parede do terminal + janelas
    d.rectangle([0, 0, W, 150], fill=(46, 64, 83))
    for x in range(30, W - 60, 110):
        d.rectangle([x, 18, x + 84, 96], fill=(169, 204, 227), outline=(23, 32, 42), width=4)
        d.line([x + 42, 18, x + 42, 96], fill=(23, 32, 42), width=3)
    # aviãozinho na janela
    d.polygon([(300, 62), (356, 50), (368, 58), (318, 70)], fill=(253, 254, 254))
    d.polygon([(330, 56), (344, 38), (354, 40), (344, 56)], fill=(36, 113, 163))
    # painel de voos
    d.rounded_rectangle([36, 118, 596, 196], 10, fill=(13, 19, 25),
                        outline=(245, 176, 65), width=4)
    d.text((58, 140), "ARA 735 · TESTES DE PONTA A PONTA", font=fonte(21, True, True),
           fill=(245, 176, 65))
    d.text((58, 172), "demo: 10/11 malas liberadas · score 91/100",
           font=fonte(17, False, True), fill=(249, 231, 159))
    # relógio
    d.ellipse([688, 112, 776, 200], fill=(253, 254, 254), outline=(23, 32, 42), width=6)
    d.line([732, 156, 732, 128], fill=(23, 32, 42), width=5)
    d.line([732, 156, 754, 168], fill=(23, 32, 42), width=5)
    # scanner
    d.rounded_rectangle([640, 216, 776, 396], 14, fill=(46, 64, 83),
                        outline=(133, 146, 158), width=4)
    d.ellipse([700, 228, 716, 244], fill=(231, 76, 60) if quadro % 2 == 0 else (120, 40, 32))
    d.text((708, 262), "SCANNER", font=fonte(15, True, True), fill=(245, 176, 65), anchor="mm")
    d.rectangle([664, 282, 752, 396], fill=(13, 19, 25))
    # esteira
    d.rectangle([24, 396, 836, 428], fill=(27, 38, 49), outline=(93, 109, 126), width=3)
    desloc = (quadro * 9) % 52 if quadro < 90 else 0
    for x in range(44 - desloc, 836, 52):
        d.ellipse([x, 402, x + 24, 426], fill=(93, 109, 126), outline=(46, 64, 83), width=3)
    # malas andando (no GIF avançam; no print, paradas em fila)
    avanco = min(quadro, 11) * 14 if quadro < 90 else 0
    for i, (tipo, ok) in enumerate(MALAS):
        x = 40 + i * 54 + avanco
        if x > 620:
            x = 620 - (len(MALAS) - i) * 4
        cor = CORES[i % len(CORES)]
        d.rounded_rectangle([x + 12, 300, x + 36, 322], 7, outline=(174, 182, 191), width=5)
        d.rounded_rectangle([x, 320, x + 48, 396], 8, fill=cor, outline=(13, 19, 25), width=3)
        d.line([x + 24, 320, x + 24, 396], fill=(13, 19, 25), width=3)
        # etiqueta aparece depois que a mala "passa" pelo scanner no GIF
        if quadro > i or quadro >= 90:
            d.rectangle([x + 7, 344, x + 41, 368], fill=(253, 254, 254))
            d.text((x + 24, 356), "✓" if ok else "✗", font=fonte(17, True),
                   fill=(30, 132, 73) if ok else (192, 57, 43), anchor="mm")
        d.text((x + 24, 440), str(i + 1), font=fonte(12, False, True),
               fill=(174, 182, 191), anchor="mm")
    d.text((430, 440), "", font=fonte(12), fill=(174, 182, 191))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(quadro=99).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(q) for q in range(13)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=240, loop=0)
    print("print.png e demo.gif gerados")


if __name__ == "__main__":
    main()
