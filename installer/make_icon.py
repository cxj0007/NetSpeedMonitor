# -*- coding: utf-8 -*-
"""生成 NetSpeedMonitor 应用/安装包图标 app.ico（纯标准库绘制，无需 Pillow）。"""
import math
import os
import struct
import zlib

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "app.ico")
MASTER = 1024


def lerp(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def in_tri(px, py, ax, ay, bx, by, cx, cy):
    d1 = (px - bx) * (ay - by) - (ax - bx) * (py - by)
    d2 = (px - cx) * (by - cy) - (bx - cx) * (py - cy)
    d3 = (px - ax) * (cy - ay) - (cx - ax) * (py - ay)
    neg = (d1 < 0) or (d2 < 0) or (d3 < 0)
    pos = (d1 > 0) or (d2 > 0) or (d3 > 0)
    return not (neg and pos)


def render_master():
    n = MASTER
    buf = bytearray(n * n * 4)
    bg_top = (44, 51, 66)
    bg_bot = (24, 28, 38)
    up_top, up_bot = (255, 199, 112), (255, 158, 62)
    dn_top, dn_bot = (128, 215, 255), (52, 178, 255)

    def rounded_alpha(x, y, x0, y0, x1, y1, r):
        # 返回圆角矩形内部的 0/1（x,y 为中心归一化坐标）
        cx = min(max(x, x0 + r), x1 - r)
        cy = min(max(y, y0 + r), y1 - r)
        return (x - cx) ** 2 + (y - cy) ** 2 <= r * r and x0 <= x <= x1 and y0 <= y <= y1

    for j in range(n):
        v = (j + 0.5) / n
        for i in range(n):
            u = (i + 0.5) / n
            idx = (j * n + i) * 4
            # 底板：圆角方块（留 4% 边距）
            if not rounded_alpha(u, v, 0.04, 0.04, 0.96, 0.96, 0.215):
                continue
            r, g, b = lerp(bg_top, bg_bot, min(max((v - 0.04) / 0.92, 0.0), 1.0))
            # 内描边高光
            edge = rounded_alpha(u, v, 0.04, 0.04, 0.96, 0.96, 0.215) and not rounded_alpha(u, v, 0.068, 0.068, 0.932, 0.932, 0.19)
            if edge:
                r, g, b = lerp((r, g, b), (86, 98, 122), 0.55)
            # 上传箭头（上，橙色）
            in_up = (
                in_tri(u, v, 0.5, 0.145, 0.275, 0.40, 0.725, 0.40)
                or (0.42 <= u <= 0.58 and 0.33 <= v <= 0.49)
            )
            if in_up:
                r, g, b = lerp(up_top, up_bot, min(max((v - 0.145) / 0.345, 0.0), 1.0))
            # 下载箭头（下，蓝色）：上下镜像
            w = 1.0 - v
            in_dn = (
                in_tri(u, w, 0.5, 0.145, 0.275, 0.40, 0.725, 0.40)
                or (0.42 <= u <= 0.58 and 0.33 <= w <= 0.49)
            )
            if in_dn:
                r, g, b = lerp(dn_top, dn_bot, min(max((w - 0.145) / 0.345, 0.0), 1.0))
            buf[idx] = int(b + 0.5)
            buf[idx + 1] = int(g + 0.5)
            buf[idx + 2] = int(r + 0.5)
            buf[idx + 3] = 255
    return buf


def downsample(master, size):
    """任意尺寸的面积平均缩放（按源像素覆盖权重加权），避免非整除比例时裁切。"""
    n = MASTER
    scale = n / size
    out = bytearray(size * size * 4)
    for y in range(size):
        fy0, fy1 = y * scale, (y + 1) * scale
        iy0, iy1 = int(fy0), min(n, int(math.ceil(fy1)))
        wy = [min(fy1, sy + 1) - max(fy0, sy) for sy in range(iy0, iy1)]
        for x in range(size):
            fx0, fx1 = x * scale, (x + 1) * scale
            ix0, ix1 = int(fx0), min(n, int(math.ceil(fx1)))
            wx = [min(fx1, sx + 1) - max(fx0, sx) for sx in range(ix0, ix1)]
            b = g = r = a = wsum = 0.0
            for sy in range(iy0, iy1):
                w1 = wy[sy - iy0]
                if w1 <= 0:
                    continue
                base = (sy * n + ix0) * 4
                for sx in range(ix0, ix1):
                    w = w1 * wx[sx - ix0]
                    if w <= 0:
                        continue
                    p = base + (sx - ix0) * 4
                    b += master[p] * w
                    g += master[p + 1] * w
                    r += master[p + 2] * w
                    a += master[p + 3] * w
                    wsum += w
            di = (y * size + x) * 4
            if wsum > 0:
                out[di] = int(b / wsum + 0.5)
                out[di + 1] = int(g / wsum + 0.5)
                out[di + 2] = int(r / wsum + 0.5)
                out[di + 3] = int(a / wsum + 0.5)
    return out


def png_bytes(rgba, w, h):
    rows = bytearray()
    for y in range(h):
        rows.append(0)
        row = rgba[y * w * 4:(y + 1) * w * 4]
        rgb = bytearray(w * 3)
        rgb[0::3] = row[2::4]
        rgb[1::3] = row[1::4]
        rgb[2::3] = row[0::4]
        rows += rgb

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
        + chunk(b"IEND", b"")
    )


def ico_dib(rgba, size):
    # BITMAPINFOHEADER + 自下而上 BGRA + AND 掩码
    hdr = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    px = bytearray()
    for y in range(size - 1, -1, -1):
        px += rgba[y * size * 4:(y + 1) * size * 4]
    and_row = ((size + 31) // 32) * 4
    mask = bytes(and_row * size)
    return hdr + bytes(px) + mask


def main():
    master = render_master()
    sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
    images = []
    for s in sizes:
        rgba = downsample(master, s)
        if s <= 64:
            data = ico_dib(rgba, s)
        else:
            data = png_bytes(rgba, s, s)
        images.append((s, data))
    out = bytearray(struct.pack("<HHH", 0, 1, len(images)))
    offset = 6 + 16 * len(images)
    for s, data in images:
        w = 0 if s >= 256 else s
        out += struct.pack("<BBBBHHII", w, w, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    for _, data in images:
        out += data
    with open(OUT, "wb") as f:
        f.write(out)
    # 另存一张 PNG 供预览
    prev = downsample(master, 256)
    with open(os.path.join(os.path.dirname(OUT), "app_icon_preview.png"), "wb") as f:
        f.write(png_bytes(prev, 256, 256))
    print("wrote", OUT, len(out), "bytes")


if __name__ == "__main__":
    main()
