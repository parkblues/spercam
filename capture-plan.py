#!/usr/bin/env python3
"""Print the capture plan for a video frame: crop, mirror, stamp, output.

Standalone: the app never imports or runs this file.
"""

import argparse
from dataclasses import dataclass
from datetime import datetime


@dataclass(frozen=True)
class Crop:
    x: int
    y: int
    width: int
    height: int


def js_round(value):
    return int(value + 0.5)


def center_crop(video_width, video_height):
    width = video_width
    height = js_round(video_width * 9 / 16)

    if height > video_height:
        height = video_height
        width = js_round(video_height * 16 / 9)

    return Crop(
        js_round((video_width - width) / 2),
        js_round((video_height - height) / 2),
        width,
        height,
    )


def main():
    parser = argparse.ArgumentParser(description="Describe one SPERCAM capture.")
    parser.add_argument("--width", type=int, default=1280, help="video width")
    parser.add_argument("--height", type=int, default=720, help="video height")
    parser.add_argument("--pic", default="ADYA", help="PIC label")
    parser.add_argument("--mirror", action="store_true", help="mirror the frozen frame")
    args = parser.parse_args()

    crop = center_crop(args.width, args.height)
    moment = datetime.now()

    print("source {}x{}".format(args.width, args.height))
    print("crop x={} y={} {}x{}".format(crop.x, crop.y, crop.width, crop.height))
    print("mirror {}".format("on" if args.mirror else "off"))
    print("stamp line 1: {}".format(moment.strftime("%H:%M:%S | %d-%m-%Y")))
    print("stamp line 2: {}".format(args.pic))
    print("output 1280x720")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
