# -*- coding: utf-8 -*-
"""生成安装程序品牌位图：wizard.bmp（欢迎/完成页侧栏，492x942）与 header.bmp（内页页眉，450x171）。
全部按 3 倍分辨率绘制，NSIS 在 150% DPI 下缩放后依然清晰。"""
import ctypes
import os
import struct
from ctypes import wintypes

import make_icon

HERE = os.path.dirname(os.path.abspath(__file__))

g = ctypes.windll.gdi32
u = ctypes.windll.user32

SCALE = 3


class BMIH(ctypes.Structure):
    _fields_ = [("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG), ("biHeight", wintypes.LONG),
                ("biPlanes", wintypes.WORD), ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD),
                ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG), ("biYPelsPerMeter", wintypes.LONG),
                ("biClrUsed", wintypes.DWORD), ("biClrImportant", wintypes.DWORD)]


class SIZE(ctypes.Structure):
    _fields_ = [("cx", wintypes.LONG), ("cy", wintypes.LONG)]


def create_canvas(w, h):
    dc = g.CreateCompatibleDC(None)
    bi = BMIH()
    bi.biSize = ctypes.sizeof(BMIH)
    bi.biWidth = w
    bi.biHeight = -h  # top-down
    bi.biPlanes = 1
    bi.biBitCount = 32
    bits = ctypes.c_void_p()
    bmp = g.CreateDIBSection(dc, ctypes.byref(bi), 0, ctypes.byref(bits), None, 0)
    g.SelectObject(dc, bmp)
    buf = (ctypes.c_ubyte * (w * h * 4)).from_address(bits.value)
    return dc, bmp, buf, w, h


def blit_icon(buf, cw, ch, icon, iw, ih, ox, oy):
    for y in range(ih):
        if oy + y < 0 or oy + y >= ch:
            continue
        for x in range(iw):
            if ox + x < 0 or ox + x >= cw:
                continue
            si = (y * iw + x) * 4
            a = icon[si + 3] / 255.0
            if a <= 0:
                continue
            di = ((oy + y) * cw + (ox + x)) * 4
            for c in range(3):
                buf[di + c] = int(buf[di + c] * (1 - a) + icon[si + c] * a + 0.5)


def draw_text(dc, x, y, text, px, color, bold=False, face="Segoe UI", width=2000, align=0):
    # px 为最终像素高度；负值表示字符高度
    weight = 600 if bold else 400
    font = g.CreateFontW(-px, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, face)
    old = g.SelectObject(dc, font)
    g.SetBkMode(dc, 1)  # TRANSPARENT
    g.SetTextColor(dc, wintypes.DWORD((color[0]) | (color[1] << 8) | (color[2] << 16)))
    rc = wintypes.RECT(x, y, x + width, y + px * 2)
    flags = 0x00000000 | align | 0x00000020  # DT_LEFT|align, DT_SINGLELINE
    u.DrawTextW(dc, text, len(text), ctypes.byref(rc), flags)
    g.SelectObject(dc, old)
    g.DeleteObject(font)


def save_bmp24(path, buf, w, h):
    row_bytes = (w * 3 + 3) // 4 * 4
    pad = row_bytes - w * 3
    px = bytearray()
    for y in range(h - 1, -1, -1):  # BMP 自下而上存储
        base = y * w * 4
        for x in range(w):
            p = base + x * 4
            px += bytes((buf[p], buf[p + 1], buf[p + 2]))
        px += b"\x00" * pad
    hdr = struct.pack("<2sIHHI", b"BM", 14 + 40 + len(px), 0, 0, 54)
    info = struct.pack("<IiiHHIIiiII", 40, w, h, 1, 24, 0, len(px), 2835, 2835, 0, 0)
    with open(path, "wb") as f:
        f.write(hdr + info + bytes(px))


def make_sidebar(master):
    W, H = 164 * SCALE, 314 * SCALE
    dc, bmp, buf, w, h = create_canvas(W, H)
    top, bot = (37, 44, 60), (17, 20, 28)
    # 背景：垂直渐变 + 左上方柔和光晕
    for y in range(h):
        t = y / (h - 1)
        r = top[0] + (bot[0] - top[0]) * t
        gg = top[1] + (bot[1] - top[1]) * t
        b = top[2] + (bot[2] - top[2]) * t
        for x in range(w):
            i = (y * w + x) * 4
            buf[i] = int(b)
            buf[i + 1] = int(gg)
            buf[i + 2] = int(r)
    # 光晕
    cx, cy = 82 * SCALE, 88 * SCALE
    rad = 120 * SCALE
    for y in range(max(0, cy - rad), min(h, cy + rad)):
        for x in range(max(0, cx - rad), min(w, cx + rad)):
            d = ((x - cx) ** 2 + (y - cy) ** 2) ** 0.5 / rad
            if d < 1.0:
                a = (1.0 - d) ** 2 * 0.22
                i = (y * w + x) * 4
                buf[i] = min(255, int(buf[i] + 70 * a))
                buf[i + 1] = min(255, int(buf[i + 1] + 95 * a))
                buf[i + 2] = min(255, int(buf[i + 2] + 150 * a))
    # 应用图标
    icon = make_icon.downsample(master, 96 * SCALE)
    blit_icon(buf, w, h, icon, 96 * SCALE, 96 * SCALE, 34 * SCALE, 40 * SCALE)

    S = SCALE
    # 标题与副标题
    draw_text(dc, 34 * S, 158 * S, "NetSpeedMonitor", 13 * S, (245, 247, 250), bold=True, face="Segoe UI")
    draw_text(dc, 34 * S, 179 * S, "任务栏网速监测", 10 * S, (160, 171, 192), face="Microsoft YaHei UI")
    # 装饰色条：橙色 + 蓝色
    for bx, bw, col in ((34 * S, 22 * S, (255, 180, 84)), (59 * S, 12 * S, (92, 200, 255))):
        br = g.CreateSolidBrush(col[0] | (col[1] << 8) | (col[2] << 16))
        rc = wintypes.RECT(bx, 200 * S, bx + bw, 202 * S)
        u.FillRect(dc, ctypes.byref(rc), br)
        g.DeleteObject(br)
    # 底部文字
    draw_text(dc, 34 * S, 268 * S, "Windows 11 · 任务栏实时网速", 8 * S, (128, 139, 158), face="Microsoft YaHei UI")
    draw_text(dc, 34 * S, 284 * S, "版本 1.0.0", 8 * S, (104, 114, 132), face="Microsoft YaHei UI")

    save_bmp24(os.path.join(HERE, "wizard.bmp"), buf, w, h)
    g.DeleteObject(bmp)
    g.DeleteDC(dc)


def make_header(master):
    S = SCALE
    W, H = 150 * S, 57 * S
    dc, bmp, buf, w, h = create_canvas(W, H)
    for i in range(w * h):
        buf[i * 4] = 255
        buf[i * 4 + 1] = 255
        buf[i * 4 + 2] = 255
    icon = make_icon.downsample(master, 32 * S)
    blit_icon(buf, w, h, icon, 32 * S, 32 * S, 110 * S, 12 * S)
    # 文字右对齐到图标左侧
    txt = "NetSpeedMonitor"
    # 用 DrawTextW DT_RIGHT 实现右对齐
    font = g.CreateFontW(-10 * S, 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, "Segoe UI")
    old = g.SelectObject(dc, font)
    g.SetBkMode(dc, 1)
    g.SetTextColor(dc, (55 | (64 << 8) | (82 << 16)))
    rc = wintypes.RECT(12 * S, 20 * S, 103 * S, 37 * S)
    u.DrawTextW(dc, txt, len(txt), ctypes.byref(rc), 0x00000002 | 0x00000020 | 0x00000004)  # RIGHT|VCENTER|SINGLELINE
    g.SelectObject(dc, old)
    g.DeleteObject(font)
    save_bmp24(os.path.join(HERE, "header.bmp"), buf, w, h)
    g.DeleteObject(bmp)
    g.DeleteDC(dc)


def main():
    master = make_icon.render_master()
    make_sidebar(master)
    make_header(master)
    print("branding bitmaps written")


if __name__ == "__main__":
    main()
