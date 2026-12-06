#!/usr/bin/env python3
"""Build SPERCAM capture file names from a PIC label and a moment.

Standalone: the app never imports or runs this file.
"""

import argparse
import re
import sys
from datetime import datetime

PIC_OPTIONS = ("ADYA", "NAB", "HIL", "FAD", "NAM", "SATPAM")
UNSAFE = re.compile(r'[\\/:*?"<>|\s]+')


def safe_pic(name):
    cleaned = UNSAFE.sub("_", name.strip())
    return cleaned or "PIC"


def file_name(moment, pic):
    return "{}_{}_{}.png".format(
        moment.strftime("%H%M%S"),
        moment.strftime("%d%m%Y"),
        safe_pic(pic),
    )


def parse_moment(date_text, time_text):
    return datetime.strptime(
        "{} {}".format(date_text, time_text),
        "%d-%m-%Y %H:%M:%S",
    )


def main(argv=None):
    parser = argparse.ArgumentParser(description="Print one capture file name.")
    parser.add_argument("--pic", default=PIC_OPTIONS[0], help="PIC label")
    parser.add_argument("--date", help="capture date as DD-MM-YYYY")
    parser.add_argument("--time", help="capture time as HH:MM:SS")
    args = parser.parse_args(argv)

    if args.date or args.time:
        if not (args.date and args.time):
            parser.error("--date and --time must be used together")
        moment = parse_moment(args.date, args.time)
    else:
        moment = datetime.now()

    print(file_name(moment, args.pic))
    return 0


if __name__ == "__main__":
    sys.exit(main())
