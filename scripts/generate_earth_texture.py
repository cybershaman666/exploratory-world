#!/usr/bin/env python3
"""Generate the offline stylized Earth texture from bundled Natural Earth data.

This is a development utility, not a runtime dependency. The generated PNG is
committed so the desktop application remains offline and reproducible.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter


def polygons(geometry):
    if geometry["type"] == "Polygon":
        yield geometry["coordinates"]
    elif geometry["type"] == "MultiPolygon":
        yield from geometry["coordinates"]


def project_ring(ring, width, height):
    return [
        ((point[0] + 180.0) / 360.0 * width, (90.0 - point[1]) / 180.0 * height)
        for point in ring
    ]


def land_mask(features, width, height):
    mask = Image.new("L", (width, height), 0)
    draw = ImageDraw.Draw(mask)
    for feature in features:
        geometry = feature.get("geometry")
        if not geometry:
            continue
        for polygon in polygons(geometry):
            for ring_index, ring in enumerate(polygon):
                points = project_ring(ring, width, height)
                if len(points) < 3:
                    continue
                # Exterior rings are land; interior rings are water holes.
                draw.polygon(points, fill=255 if ring_index == 0 else 0)
    return mask.filter(ImageFilter.GaussianBlur(max(0.6, width / 3072.0)))


def smooth_noise(width, height, cells_x, cells_y, seed):
    rng = np.random.default_rng(seed)
    small = rng.random((cells_y, cells_x)).astype(np.float32)
    image = Image.fromarray((small * 255).astype(np.uint8), mode="L")
    image = image.resize((width, height), Image.Resampling.BICUBIC)
    return np.asarray(image, dtype=np.float32) / 255.0


def generate(features, width, height):
    mask = np.asarray(land_mask(features, width, height), dtype=np.float32) / 255.0
    y, x = np.mgrid[0:height, 0:width].astype(np.float32)
    latitude = 90.0 - (y + 0.5) / height * 180.0
    absolute_latitude = np.abs(latitude)

    broad_noise = smooth_noise(width, height, 24, 12, 17)
    detail_noise = smooth_noise(width, height, 96, 48, 29)
    relief = (broad_noise - 0.5) * 0.65 + (detail_noise - 0.5) * 0.35

    ocean = np.empty((height, width, 3), dtype=np.float32)
    ocean[:] = (0.025, 0.075, 0.125)
    ocean += relief[..., None] * np.array((0.012, 0.020, 0.028), dtype=np.float32)

    # Muted, continuous biome colours. There is deliberately no per-country colour.
    stops = np.array((0.0, 23.0, 45.0, 65.0, 90.0), dtype=np.float32)
    colours = np.array(
        (
            (0.31, 0.43, 0.28),
            (0.39, 0.45, 0.29),
            (0.48, 0.47, 0.33),
            (0.57, 0.57, 0.47),
            (0.72, 0.77, 0.78),
        ),
        dtype=np.float32,
    )
    land = np.empty_like(ocean)
    for channel in range(3):
        land[..., channel] = np.interp(absolute_latitude, stops, colours[:, channel])

    desert_band = np.exp(-((absolute_latitude - 27.0) / 17.0) ** 2)
    desert = np.clip((detail_noise - 0.48) * 2.2, 0.0, 1.0) * desert_band * 0.42
    desert_colour = np.array((0.61, 0.52, 0.36), dtype=np.float32)
    land = land * (1.0 - desert[..., None]) + desert_colour * desert[..., None]
    land += relief[..., None] * np.array((0.055, 0.050, 0.035), dtype=np.float32)

    ice = np.clip((absolute_latitude - 66.0) / 14.0, 0.0, 1.0) * 0.82
    ice_colour = np.array((0.76, 0.82, 0.84), dtype=np.float32)
    land = land * (1.0 - ice[..., None]) + ice_colour * ice[..., None]

    pixels = ocean * (1.0 - mask[..., None]) + land * mask[..., None]
    pixels = np.clip(pixels, 0.0, 1.0)
    return Image.fromarray((pixels * 255.0).astype(np.uint8), mode="RGB")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--input", type=Path, default=Path("data/seed/ne_110m_admin_0_countries.geojson"))
    parser.add_argument("--output", type=Path, default=Path("resources/textures/earth.png"))
    parser.add_argument("--width", type=int, default=4096)
    parser.add_argument("--height", type=int, default=2048)
    args = parser.parse_args()

    with args.input.open(encoding="utf-8") as source:
        features = json.load(source)["features"]
    image = generate(features, args.width, args.height)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    image.save(args.output, optimize=True)
    print(f"wrote {args.output} ({image.width}x{image.height})")


if __name__ == "__main__":
    main()
